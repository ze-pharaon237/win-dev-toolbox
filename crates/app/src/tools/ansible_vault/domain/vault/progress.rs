//! L'avancement d'un long calcul, lu par l'interface pendant qu'il tourne (RG-205). Sans egui (RG-19).

use std::sync::atomic::{AtomicUsize, Ordering};

/// Un compteur « atomique » se partage entre deux threads sans verrou.
#[derive(Default)]
pub struct Progress {
    done: AtomicUsize,
    total: AtomicUsize,
}

impl Progress {
    pub fn start(&self, total: usize) {
        self.done.store(0, Ordering::Relaxed);
        self.total.store(total, Ordering::Relaxed);
    }

    pub fn step(&self) {
        self.done.fetch_add(1, Ordering::Relaxed);
    }

    /// Ce qui est fait, et le total. `None` s'il n'y a rien à compter.
    pub fn get(&self) -> Option<(usize, usize)> {
        let total = self.total.load(Ordering::Relaxed);
        (total > 0).then(|| (self.done.load(Ordering::Relaxed).min(total), total))
    }
}
