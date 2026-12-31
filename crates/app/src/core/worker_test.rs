use std::{
    sync::{atomic::AtomicUsize, mpsc},
    time::Duration,
};

use super::*;

/// Attend le résultat, sans rester bloqué si le calcul est perdu.
fn wait<I: Send + 'static, O: Send + 'static>(worker: &mut Worker<I, O>) -> Outcome<O> {
    for _ in 0..2000 {
        if let Some((outcome, _)) = worker.poll() {
            return outcome;
        }
        thread::sleep(Duration::from_millis(1));
    }
    panic!("no outcome");
}

// F-03, RG-144 : le résultat arrive, avec le réveil de la fenêtre.
#[test]
fn a_computation_gives_its_result_and_wakes_the_window() {
    let mut worker = Worker::new(|input: u32, _: &Cancel| Ok(input * 2));
    assert_eq!(worker.waiting_for(), None);
    let (sender, receiver) = mpsc::channel();
    worker.submit(21, move || sender.send(()).expect("test is waiting"));
    receiver
        .recv_timeout(Duration::from_secs(2))
        .expect("window woken");
    assert!(worker.waiting_for().is_some());
    assert_eq!(wait(&mut worker), Outcome::Done(42));
    assert_eq!(worker.waiting_for(), None);
}

// RG-144, RG-145 : vingt demandes rapides. Jamais deux calculs ensemble, et seule la dernière compte.
#[test]
fn requests_never_run_together_and_the_last_one_wins() {
    let running = Arc::new(AtomicUsize::new(0));
    let most = Arc::new(AtomicUsize::new(0));
    let started = Arc::new(AtomicUsize::new(0));
    let counters = (
        Arc::clone(&running),
        Arc::clone(&most),
        Arc::clone(&started),
    );
    let mut worker = Worker::new(move |input: u32, cancel: &Cancel| {
        let (running, most, started) = &counters;
        started.fetch_add(1, Ordering::SeqCst);
        most.fetch_max(running.fetch_add(1, Ordering::SeqCst) + 1, Ordering::SeqCst);
        let mut result = Ok(input);
        for _ in 0..20 {
            thread::sleep(Duration::from_millis(1));
            if let Err(cancelled) = cancel.check() {
                result = Err(cancelled);
                break;
            }
        }
        running.fetch_sub(1, Ordering::SeqCst);
        result
    });
    for input in 0..20 {
        worker.submit(input, || {});
        assert!(worker.shared.lock().pending.iter().count() <= 1);
        thread::sleep(Duration::from_millis(u64::from(input % 3)));
    }
    assert_eq!(wait(&mut worker), Outcome::Done(19));
    assert_eq!(most.load(Ordering::SeqCst), 1);
    assert_eq!(running.load(Ordering::SeqCst), 0);
    assert!(started.load(Ordering::SeqCst) <= 20);
}

// RG-10 : un calcul qui n'écoute pas l'annulation finit en retard. Son résultat est jeté.
#[test]
fn a_late_result_is_dropped_after_a_cancel() {
    let (started, has_started) = mpsc::channel();
    let (release, released) = mpsc::channel::<()>();
    let released = Mutex::new(released);
    let done = Arc::new(AtomicBool::new(false));
    let is_done = Arc::clone(&done);
    let mut worker = Worker::new(move |(): (), _: &Cancel| {
        started.send(()).expect("test is waiting");
        let released = released.lock().expect("only one computation");
        released.recv().expect("test releases");
        is_done.store(true, Ordering::SeqCst);
        Ok(())
    });
    worker.submit((), || panic!("the window must not be woken"));
    has_started.recv().expect("computation started");
    worker.cancel();
    assert_eq!(worker.waiting_for(), None);
    release.send(()).expect("computation is waiting");
    while !done.load(Ordering::SeqCst) || worker.shared.lock().running.is_some() {
        thread::sleep(Duration::from_millis(1));
    }
    assert!(worker.poll().is_none());
}

// RG-148 : un plantage est signalé, et le calcul suivant réussit.
#[test]
fn a_crash_is_reported_and_the_next_computation_works() {
    let mut worker = Worker::new(|input: u32, _: &Cancel| {
        assert_ne!(input, 0, "crash on purpose");
        Ok(input)
    });
    worker.submit(0, || {});
    assert_eq!(wait(&mut worker), Outcome::Crashed);
    worker.submit(7, || {});
    assert_eq!(wait(&mut worker), Outcome::Done(7));
}

// RG-145 : un outil supprimé ne laisse pas de thread derrière lui.
#[test]
fn dropping_the_worker_ends_its_thread() {
    let mut worker = Worker::new(|(): (), cancel: &Cancel| {
        loop {
            cancel.check()?;
            thread::sleep(Duration::from_millis(1));
        }
        #[allow(unreachable_code)]
        Ok(())
    });
    worker.submit((), || {});
    let shared = Arc::downgrade(&worker.shared);
    drop(worker);
    for _ in 0..2000 {
        if shared.strong_count() == 0 {
            return;
        }
        thread::sleep(Duration::from_millis(1));
    }
    panic!("the thread is still running");
}

// RG-142 : les tâches passent dans l'ordre, avant le calcul qui attend, et aucune n'est remplacée.
#[test]
fn tasks_run_in_order_and_are_never_replaced() {
    let (sender, receiver) = mpsc::channel();
    let computed = Mutex::new(sender.clone());
    let mut worker = Worker::new(move |input: u32, _: &Cancel| {
        let computed = computed.lock().expect("one computation at a time");
        computed.send(input).expect("test is waiting");
        Ok(input)
    });
    // La première occupe le thread le temps de tout demander.
    let first = sender.clone();
    worker.queue(move || {
        thread::sleep(Duration::from_millis(30));
        first.send(1).expect("test is waiting");
    });
    worker.submit(99, || {});
    worker.queue(|| panic!("crash on purpose"));
    for number in 2..=3 {
        let sender = sender.clone();
        worker.queue(move || sender.send(number).expect("test is waiting"));
    }
    assert_eq!(wait(&mut worker), Outcome::Done(99));
    let order: Vec<u32> = receiver.try_iter().collect();
    assert_eq!(order, [1, 2, 3, 99]);
}

// RG-142 : « finish » attend les tâches, même demandées pendant un calcul, et abandonne ce calcul.
#[test]
fn finishing_waits_for_the_tasks_and_drops_the_computation() {
    let (started, has_started) = mpsc::channel();
    let mut worker = Worker::new(move |(): (), cancel: &Cancel| -> Result<(), Cancelled> {
        started.send(()).expect("test is waiting");
        loop {
            cancel.check()?;
            thread::sleep(Duration::from_millis(1));
        }
    });
    worker.submit((), || panic!("the window must not be woken"));
    has_started.recv().expect("computation started");
    let done = Arc::new(AtomicUsize::new(0));
    for _ in 0..3 {
        let done = Arc::clone(&done);
        worker.queue(move || {
            thread::sleep(Duration::from_millis(5));
            done.fetch_add(1, Ordering::SeqCst);
        });
    }
    worker.finish();
    assert_eq!(done.load(Ordering::SeqCst), 3);
    assert!(worker.poll().is_none());
    // Rien à attendre : le retour est immédiat, thread créé ou non.
    worker.finish();
    Worker::<(), ()>::new(|(), _| Ok(())).finish();
}

// RG-635 : une seule fois après un travail, puis le thread dort. Pas entre deux travaux qui se suivent.
#[test]
fn the_thread_rests_once_after_its_work() {
    static RESTS: AtomicUsize = AtomicUsize::new(0);
    let mut worker = Worker::<(), ()>::new(|(), _| Ok(()));
    worker.rest = || {
        RESTS.fetch_add(1, Ordering::Relaxed);
    };
    for expected in [1, 2] {
        for _ in 0..5 {
            worker.queue(|| {});
        }
        worker.finish();
        thread::sleep(PAUSE * 6);
        assert_eq!(RESTS.load(Ordering::Relaxed), expected);
    }
}
