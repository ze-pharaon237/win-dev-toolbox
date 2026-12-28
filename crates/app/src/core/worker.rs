//! Un thread de calcul pour un outil (F-03, RG-144). Sans egui (RG-19).
//! Jamais deux calculs en même temps, et au plus une demande en attente.

use std::{
    panic::{self, AssertUnwindSafe},
    sync::{
        Arc, Condvar, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

#[cfg(test)]
#[path = "worker_test.rs"]
mod worker_test;

/// Le calcul s'est arrêté parce qu'on le lui a demandé.
#[derive(Debug, PartialEq, Eq)]
pub struct Cancelled;

/// RG-145 : un calcul la consulte régulièrement, et s'arrête de lui-même.
#[derive(Clone, Default)]
pub struct Cancel(Arc<AtomicBool>);

impl Cancel {
    /// À appeler dans chaque boucle, avec `?`.
    pub fn check(&self) -> Result<(), Cancelled> {
        if self.is_cancelled() {
            Err(Cancelled)
        } else {
            Ok(())
        }
    }

    fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }

    fn cancel(&self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

/// Pour les tests : un calcul déjà annulé.
#[cfg(test)]
pub fn cancelled() -> Cancel {
    let cancel = Cancel::default();
    cancel.cancel();
    cancel
}

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome<O> {
    Done(O),
    /// RG-148 : le calcul a planté. L'appli reste ouverte.
    Crashed,
}

type Run<I, O> = dyn Fn(I, &Cancel) -> Result<O, Cancelled> + Send + Sync;
type Wake = Box<dyn FnOnce() + Send>;

struct Pending<I> {
    input: I,
    cancel: Cancel,
    wake: Wake,
}

struct State<I, O> {
    pending: Option<Pending<I>>,
    running: Option<Cancel>,
    outcome: Option<Outcome<O>>,
    closed: bool,
}

struct Shared<I, O> {
    state: Mutex<State<I, O>>,
    changed: Condvar,
}

impl<I, O> Shared<I, O> {
    /// Un plantage ne laisse jamais cet état à moitié modifié : le calcul tourne hors du verrou.
    fn lock(&self) -> MutexGuard<'_, State<I, O>> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

pub struct Worker<I, O> {
    shared: Arc<Shared<I, O>>,
    run: Arc<Run<I, O>>,
    /// Le thread n'est créé qu'à la première demande.
    has_thread: bool,
    /// Heure de la dernière demande sans résultat.
    asked_at: Option<Instant>,
}

impl<I: Send + 'static, O: Send + 'static> Worker<I, O> {
    pub fn new(run: impl Fn(I, &Cancel) -> Result<O, Cancelled> + Send + Sync + 'static) -> Self {
        Self {
            shared: Arc::new(Shared {
                state: Mutex::new(State {
                    pending: None,
                    running: None,
                    outcome: None,
                    closed: false,
                }),
                changed: Condvar::new(),
            }),
            run: Arc::new(run),
            has_thread: false,
            asked_at: None,
        }
    }

    /// Demande un calcul. Il remplace celui qui attendait, et arrête celui qui tourne.
    /// `wake` est appelé quand le résultat est prêt.
    pub fn submit(&mut self, input: I, wake: impl FnOnce() + Send + 'static) {
        self.cancel();
        self.shared.lock().pending = Some(Pending {
            input,
            cancel: Cancel::default(),
            wake: Box::new(wake),
        });
        self.asked_at = Some(Instant::now());
        self.shared.changed.notify_one();
        if !self.has_thread {
            self.has_thread = true;
            let shared = Arc::clone(&self.shared);
            let run = Arc::clone(&self.run);
            thread::spawn(move || work(&shared, &*run));
        }
    }

    /// RG-10 : le résultat d'un calcul annulé n'est jamais rendu, même s'il arrive en retard.
    pub fn cancel(&mut self) {
        let mut state = self.shared.lock();
        if let Some(running) = &state.running {
            running.cancel();
        }
        state.pending = None;
        state.outcome = None;
        self.asked_at = None;
    }

    /// Le résultat s'il est arrivé, et le temps qu'il a pris.
    pub fn poll(&mut self) -> Option<(Outcome<O>, Duration)> {
        let outcome = self.shared.lock().outcome.take()?;
        let elapsed = self.asked_at.take().map(|start| start.elapsed());
        Some((outcome, elapsed.unwrap_or_default()))
    }

    /// Depuis combien de temps un résultat est attendu. `None` si rien n'est demandé.
    pub fn waiting_for(&self) -> Option<Duration> {
        self.asked_at.map(|start| start.elapsed())
    }
}

/// L'outil disparaît : le calcul s'arrête et le thread se termine.
impl<I, O> Drop for Worker<I, O> {
    fn drop(&mut self) {
        let mut state = self.shared.lock();
        state.closed = true;
        state.pending = None;
        if let Some(running) = &state.running {
            running.cancel();
        }
        self.shared.changed.notify_one();
    }
}

/// La boucle du thread. Il dort tant qu'il n'y a rien à faire.
fn work<I, O>(shared: &Shared<I, O>, run: &Run<I, O>) {
    loop {
        let mut state = shared.lock();
        let Pending {
            input,
            cancel,
            wake,
        } = loop {
            if state.closed {
                return;
            }
            if let Some(pending) = state.pending.take() {
                break pending;
            }
            state = shared
                .changed
                .wait(state)
                .unwrap_or_else(PoisonError::into_inner);
        };
        state.running = Some(cancel.clone());
        drop(state);

        let result = panic::catch_unwind(AssertUnwindSafe(|| run(input, &cancel)));

        let mut state = shared.lock();
        state.running = None;
        // Annulé pendant sa dernière étape : le résultat est jeté quand même.
        if cancel.is_cancelled() {
            continue;
        }
        state.outcome = match result {
            Ok(Ok(output)) => Some(Outcome::Done(output)),
            Ok(Err(Cancelled)) => continue,
            Err(_) => Some(Outcome::Crashed),
        };
        drop(state);
        wake();
    }
}
