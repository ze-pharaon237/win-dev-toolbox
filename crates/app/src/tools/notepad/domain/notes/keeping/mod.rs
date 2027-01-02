//! Quand enregistrer la note, et ce qu'en dit la barre du bas (RG-356, RG-357, RG-450 à RG-458).
//! Sans egui (RG-19).
//! L'heure vient de l'appelant, en secondes.

use crate::system::windows_identity::Method;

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
    /// RG-525 : Windows a refusé de chiffrer. Rien n'a été écrit.
    NotEncrypted,
    /// RG-527 : Windows doit d'abord me reconnaître, avec cette méthode.
    Locked(Method),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveState {
    /// Rien n'a encore été écrit : il n'y a rien à garder (RG-354).
    Untouched,
    Saved,
    Saving,
    /// RG-450 : sans enregistrement automatique, elle attend que je le demande.
    Waiting {
        /// RG-458
        has_failed_backup: bool,
    },
    NotSaved(Failure),
}

#[derive(Default)]
pub struct Keeping {
    /// RG-450 : sans enregistrement automatique.
    is_manual: bool,
    /// RG-451, RG-456 : j'ai demandé d'enregistrer.
    is_asked: bool,
    /// L'heure du premier changement pas encore enregistré.
    changed_at: Option<f64>,
    is_saving: bool,
    failure: Option<Failure>,
    has_file: bool,
    /// RG-452 : en secondes depuis 1970.
    saved_at: Option<i64>,
    backup: Backup,
}

/// RG-458 : la copie de secours d'une note qui attend.
#[derive(Default)]
struct Backup {
    /// L'heure du premier changement qui n'y est pas encore.
    changed_at: Option<f64>,
    is_writing: bool,
    exists: bool,
    has_failed: bool,
}

impl Keeping {
    pub fn new(has_file: bool) -> Self {
        Self {
            has_file,
            ..Self::default()
        }
    }

    /// Une note lue sur le disque. `saved_at` est vide si elle n'a jamais été enregistrée. RG-458 :
    /// `is_backup` si son texte vient de sa copie de secours.
    pub fn loaded(saved_at: Option<i64>, is_backup: bool) -> Self {
        Self {
            has_file: saved_at.is_some(),
            saved_at,
            changed_at: is_backup.then_some(0.0),
            backup: Backup {
                exists: is_backup,
                ..Backup::default()
            },
            ..Self::default()
        }
    }

    /// RG-450 : le réglage peut changer pendant que la note est ouverte.
    pub fn set_manual(&mut self, is_manual: bool) {
        self.is_manual = is_manual;
    }

    pub fn is_manual(&self) -> bool {
        self.is_manual
    }

    /// RG-357 : un changement relance aussi un enregistrement qui a échoué.
    pub fn changed(&mut self, now: f64) {
        self.changed_at.get_or_insert(now);
        self.backup.changed_at.get_or_insert(now);
    }

    /// RG-451, RG-456 : enregistrer dès que possible, sans attendre le délai.
    pub fn ask(&mut self) {
        self.is_asked = self.can_be_asked();
    }

    /// Il y a quelque chose à enregistrer, et rien ne l'empêche.
    pub fn can_be_asked(&self) -> bool {
        self.is_unsaved() && !self.is_blocked()
    }

    /// L'heure du prochain enregistrement. Rien tant qu'un autre est en cours, que je dois choisir entre
    /// deux versions, ou que je ne l'ai pas demandé (RG-450).
    pub fn due(&self, bytes: usize) -> Option<f64> {
        if self.is_saving || self.is_blocked() {
            return None;
        }
        if self.is_asked {
            return Some(0.0);
        }
        let changed_at = self.changed_at.filter(|_| !self.is_manual);
        changed_at.map(|changed_at| changed_at + delay(bytes))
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
        self.is_asked = false;
        self.changed_at = None;
        self.backup.changed_at = None;
    }

    pub fn finished(&mut self, result: Result<(), Failure>) {
        self.is_saving = false;
        self.failure = result.err();
        self.has_file |= result.is_ok();
        // Demandé pendant l'enregistrement : seulement si quelque chose a changé depuis.
        self.is_asked &= result.is_ok() && self.changed_at.is_some();
        if result.is_ok() {
            self.backup.exists = false;
            self.backup.has_failed = false;
        } else {
            // RG-458 : ce qui n'a pas pu être enregistré va dans la copie de secours.
            self.backup.changed_at.get_or_insert(0.0);
        }
    }

    /// RG-452
    pub fn saved_on(&mut self, at: i64) {
        self.saved_at = Some(at);
    }

    pub fn saved_at(&self) -> Option<i64> {
        self.saved_at
    }

    // --- La copie de secours (RG-458) ---

    /// L'heure où l'écrire. Rien avec l'enregistrement automatique.
    pub fn backup_due(&self, bytes: usize) -> Option<f64> {
        let is_possible = self.is_manual
            && !self.is_saving
            && !self.backup.is_writing
            && self.failure != Some(Failure::ReadOnlyFolder);
        let changed_at = self.backup.changed_at.filter(|_| is_possible);
        changed_at.map(|changed_at| changed_at + delay(bytes))
    }

    pub fn backup_started(&mut self) {
        self.backup.is_writing = true;
        self.backup.changed_at = None;
    }

    /// Après un échec, le changement suivant relance l'essai.
    pub fn backup_finished(&mut self, is_written: bool) {
        self.backup.is_writing = false;
        self.backup.exists |= is_written;
        self.backup.has_failed = !is_written;
    }

    /// RG-461 : la copie contient tout. La note peut quitter la mémoire sans rien perdre.
    pub fn is_backed_up(&self) -> bool {
        let backup = &self.backup;
        backup.exists
            && backup.changed_at.is_none()
            && !backup.is_writing
            && !backup.has_failed
            && !self.is_saving
    }

    pub fn has_failed_backup(&self) -> bool {
        self.backup.has_failed
    }

    // --- Où elle en est ---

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

    /// RG-457 : rien ne l'enregistrera si je ne le demande pas.
    pub fn is_waiting_for_me(&self) -> bool {
        let is_left = self.changed_at.is_some() || (self.failure.is_some() && !self.is_saving);
        self.is_manual && is_left && !self.is_asked && !self.is_blocked()
    }

    pub fn state(&self) -> SaveState {
        match self.failure {
            Some(failure) => SaveState::NotSaved(failure),
            None if self.is_saving => SaveState::Saving,
            None if self.is_waiting_for_me() => SaveState::Waiting {
                has_failed_backup: self.backup.has_failed,
            },
            None if self.changed_at.is_some() => SaveState::Saving,
            None if self.has_file => SaveState::Saved,
            None => SaveState::Untouched,
        }
    }
}

fn delay(bytes: usize) -> f64 {
    if bytes > LARGE { LONG_DELAY } else { DELAY }
}
