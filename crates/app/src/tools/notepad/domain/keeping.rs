//! Quand enregistrer la note, et ce qu'en dit la barre du bas (RG-356, RG-357). Sans egui (RG-19).
//! L'heure vient de l'appelant, en secondes.

#[cfg(test)]
#[path = "keeping_test.rs"]
mod keeping_test;

/// RG-356 : le délai après un changement, puis celui d'une grosse note.
pub const DELAY: f64 = 2.0;
pub const LONG_DELAY: f64 = 30.0;
pub const LARGE: usize = 5 * 1024 * 1024;

/// Pourquoi la note n'est pas enregistrée.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    /// RG-41 : le dossier de l'appli n'est pas modifiable.
    ReadOnlyFolder,
    DiskFull,
    Other,
    /// RG-358 : le fichier a changé hors de l'appli.
    ChangedOutside,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveState {
    /// Rien n'a encore été écrit : il n'y a rien à garder (RG-354).
    Untouched,
    Saved,
    Saving,
    NotSaved(Failure),
}

pub struct Keeping {
    /// L'heure du premier changement pas encore enregistré.
    changed_at: Option<f64>,
    is_saving: bool,
    failure: Option<Failure>,
    has_file: bool,
}

impl Keeping {
    pub fn new(has_file: bool) -> Self {
        Self {
            changed_at: None,
            is_saving: false,
            failure: None,
            has_file,
        }
    }

    /// RG-357 : un changement relance aussi un enregistrement qui a échoué.
    pub fn changed(&mut self, now: f64) {
        self.changed_at.get_or_insert(now);
    }

    /// L'heure du prochain enregistrement. Rien tant qu'un autre est en cours, ou que je dois choisir
    /// entre deux versions.
    pub fn due(&self, bytes: usize) -> Option<f64> {
        if self.is_saving || self.is_blocked() {
            return None;
        }
        let delay = if bytes > LARGE { LONG_DELAY } else { DELAY };
        self.changed_at.map(|changed_at| changed_at + delay)
    }

    /// Ces deux raisons ne s'en vont pas d'elles-mêmes.
    pub fn is_blocked(&self) -> bool {
        matches!(
            self.failure,
            Some(Failure::ChangedOutside | Failure::ReadOnlyFolder)
        )
    }

    pub fn started(&mut self) {
        self.is_saving = true;
        self.changed_at = None;
    }

    pub fn finished(&mut self, result: Result<(), Failure>) {
        self.is_saving = false;
        self.failure = result.err();
        self.has_file |= result.is_ok();
    }

    pub fn failure(&self) -> Option<Failure> {
        self.failure
    }

    pub fn is_saving(&self) -> bool {
        self.is_saving
    }

    pub fn has_file(&self) -> bool {
        self.has_file
    }

    /// Il reste quelque chose à écrire.
    pub fn is_unsaved(&self) -> bool {
        self.changed_at.is_some() || self.is_saving || self.failure.is_some()
    }

    pub fn state(&self) -> SaveState {
        match self.failure {
            Some(failure) => SaveState::NotSaved(failure),
            None if self.changed_at.is_some() || self.is_saving => SaveState::Saving,
            None if self.has_file => SaveState::Saved,
            None => SaveState::Untouched,
        }
    }
}
