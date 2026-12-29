//! Les textes d'une base téléchargée à ma demande (RG-280, RG-316 à RG-318).

use chrono::{DateTime, Utc};

use super::Texts;
use crate::tools::trivy::domain::{
    bases::{Base, Installed},
    scan::Failure,
};

impl Texts {
    /// RG-280 : sa date, et si elle est encore valable.
    pub fn base_status(&self, installed: Option<Installed>, now: DateTime<Utc>) -> String {
        let Some(installed) = installed else {
            return self.absent.clone();
        };
        let text = if installed.is_outdated(now) {
            &self.base_outdated
        } else {
            &self.base_valid
        };
        text.replace("{date}", &self.date(installed.updated_at))
            .replace("{until}", &self.date(installed.next_update))
    }

    /// RG-316 : la question pour une base encore valable.
    pub fn still_valid(&self, base: Base, installed: Installed) -> String {
        self.still_valid
            .replace("{until}", &self.date(installed.next_update))
            .replace("{size}", &self.size(base.sizes().download))
    }

    /// RG-16. `has_old` : l'ancienne base est toujours là. `preserved` : l'espace à préserver.
    pub fn base_failure(
        &self,
        base: Base,
        failure: Failure,
        has_old: bool,
        preserved: u64,
    ) -> String {
        let (name, _) = self.base(base);
        let text = match failure {
            Failure::TrivyNotStarted => &self.trivy_not_started,
            Failure::NotEnoughSpace(shortage) => {
                return self
                    .base_no_space
                    .replace("{name}", name)
                    .replace("{needed}", &self.size(shortage.needed))
                    .replace("{preserved}", &self.size(preserved))
                    .replace("{free}", &self.size(shortage.free));
            }
            Failure::DiskFull => &self.base_disk_full,
            Failure::CopyFailed => &self.base_folder_failed,
            Failure::BaseNotInstalled(_) => &self.base_not_installed,
            // Les autres ne concernent qu'un fichier.
            _ => &self.base_not_downloaded,
        };
        let mut text = text.replace("{name}", name);
        if has_old {
            text.push(' ');
            text += &self.old_base_stays;
        }
        text
    }
}
