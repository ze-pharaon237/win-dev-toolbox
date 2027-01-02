//! Les textes de la sauvegarde et de la restauration (F-101, F-102).

use chrono::NaiveDateTime;
use serde::Deserialize;
use update_protocol::Version;

use super::CommonTexts;
use crate::core::backup_file::{About, Failure};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DataTexts {
    /// Le nom de la rubrique (RG-766).
    pub section: String,
    pub backup_block: String,
    pub backup: String,
    pub backup_help: String,
    pub backup_button: String,
    pub restore: String,
    pub restore_help: String,
    pub restore_button: String,

    pub backup_title: String,
    /// Le nom du fichier proposé. `{date}` est remplacé par la date (RG-772).
    pub file_name: String,
    pub file_type: String,
    pub protect: String,
    pub unprotected: String,
    /// RG-770 : `{count}` est remplacé par un nombre.
    pub one_sealed: String,
    pub many_sealed: String,
    pub after_restoring: String,
    pub keep_encryption: String,
    pub keep_encryption_help: String,
    pub decrypt: String,
    pub decrypt_help: String,
    pub password: String,
    pub repeat_password: String,
    pub forgotten: String,
    pub password_needed: String,
    pub passwords_differ: String,
    /// RG-771 : affiché par Windows.
    pub identity_message: String,

    pub password_title: String,
    pub proceed: String,

    pub confirm_title: String,
    /// `{date}`, `{version}` et `{notes}` sont remplacés.
    pub confirm_about: String,
    pub no_note: String,
    pub one_note: String,
    pub many_notes: String,
    pub confirm_replaced: String,
    pub confirm_restart: String,
    pub restore_action: String,
    pub backup_first: String,

    pub preparing: String,
    pub backing_up: String,
    pub checking: String,
    pub restoring: String,

    pub backup_done: String,
    /// `{path}` est remplacé par l'emplacement choisi.
    pub backup_place: String,
    pub backup_failed: String,
    pub restore_failed: String,
    pub nothing_changed: String,
    pub not_identified: String,
    pub not_saved: String,
    pub failures: BackupFailureTexts,
}

/// RG-773 : la raison d'un refus.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BackupFailureTexts {
    not_a_backup: String,
    newer: String,
    wrong_password: String,
    damaged: String,
    outside: String,
    disk_full: String,
    not_encrypted: String,
    needs_password: String,
    other: String,
}

impl BackupFailureTexts {
    pub fn of(&self, failure: Failure) -> &str {
        match failure {
            Failure::NotABackup => &self.not_a_backup,
            Failure::Newer => &self.newer,
            Failure::WrongPassword => &self.wrong_password,
            Failure::Damaged => &self.damaged,
            Failure::Outside => &self.outside,
            Failure::DiskFull => &self.disk_full,
            Failure::NotEncrypted => &self.not_encrypted,
            Failure::NeedsPassword => &self.needs_password,
            Failure::Other => &self.other,
        }
    }
}

impl DataTexts {
    /// RG-772
    pub fn proposed_name(&self, date: NaiveDateTime) -> String {
        let date = date.format("%Y-%m-%d").to_string();
        self.file_name.replace("{date}", &date)
    }

    /// RG-770
    pub fn sealed(&self, count: usize) -> String {
        match count {
            1 => self.one_sealed.clone(),
            _ => self.many_sealed.replace("{count}", &count.to_string()),
        }
    }

    /// RG-774
    pub fn about(&self, about: About, notes: u32, common: &CommonTexts) -> String {
        let notes = match notes {
            0 => self.no_note.clone(),
            1 => self.one_note.clone(),
            _ => self.many_notes.replace("{count}", &notes.to_string()),
        };
        let About { app, date } = about;
        let app: Version = app;
        self.confirm_about
            .replace("{date}", &date.format(&common.date_format).to_string())
            .replace("{version}", &app.to_string())
            .replace("{notes}", &notes)
    }
}
