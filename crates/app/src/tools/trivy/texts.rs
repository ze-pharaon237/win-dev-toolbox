//! Les textes de l'outil, dans les deux langues (RG-60).

use std::{sync::LazyLock, time::Duration};

use chrono::{DateTime, Local, Utc};
use serde::Deserialize;

use super::domain::{
    bases::Base,
    progress::Stage,
    report::Severity,
    scan::{Failure, OldBase},
    trivy_output::Received,
};
use crate::core::i18n::Language;

#[cfg(test)]
#[path = "texts_test.rs"]
mod texts_test;

const FRENCH_SOURCE: &str = include_str!("locales/fr.toml");
const ENGLISH_SOURCE: &str = include_str!("locales/en.toml");

static FRENCH: LazyLock<Texts> = LazyLock::new(|| built_in(FRENCH_SOURCE));
static ENGLISH: LazyLock<Texts> = LazyLock::new(|| built_in(ENGLISH_SOURCE));

/// Un texte absent ou en trop dans un fichier est une erreur. `{mot}` est remplacé à l'affichage.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Texts {
    /// Celle du fichier : elle donne aussi les textes communs.
    pub language: Language,
    pub name: String,
    pub description: String,
    pub file: String,
    pub file_filter: String,
    pub empty_page: String,
    pub not_accepted: String,
    pub one_file: String,
    pub busy: String,
    pub copying: String,
    pub downloading_vulnerabilities: String,
    pub downloading_java: String,
    pub installing_vulnerabilities: String,
    pub installing_java: String,
    pub analyzing: String,
    pub received: String,
    pub cancel: String,
    pub messages: String,
    pub closing: String,
    pub clean: String,
    pub one_found: String,
    pub many_found: String,
    pub not_analyzed: String,
    pub not_analyzed_help: String,
    pub one_incomplete: String,
    pub many_incomplete: String,
    pub incomplete_help: String,
    pub update_failed_vulnerabilities: String,
    pub update_failed_java: String,
    pub outdated_vulnerabilities: String,
    pub outdated_java: String,
    pub critical: String,
    pub high: String,
    pub medium: String,
    pub low: String,
    pub unknown: String,
    pub severity: String,
    pub vulnerability: String,
    pub library: String,
    pub versions: String,
    pub title: String,
    pub no_fix: String,
    pub cancelled: String,
    pub crashed: String,
    pub folder_read_only: String,
    pub folder_on_network: String,
    pub trivy_not_started: String,
    pub file_unreadable: String,
    pub not_enough_space: String,
    pub disk_full: String,
    pub copy_failed: String,
    pub no_vulnerabilities_base: String,
    pub no_java_base: String,
    pub vulnerabilities_base_not_installed: String,
    pub java_base_not_installed: String,
    pub scan_failed: String,
    pub date_format: String,
    pub base_date: String,
    pub no_base: String,
    pub space: String,
    pub free_space: String,
    pub vulnerabilities_base: String,
    pub vulnerabilities_base_help: String,
    pub java_base: String,
    pub java_base_help: String,
    pub absent: String,
    pub open_location: String,
    pub clean_up: String,
    pub clean_up_vulnerabilities: String,
    pub clean_up_java: String,
    pub clean_up_help: String,
    pub remove: String,
    pub not_removed: String,
    pub folder_not_opened: String,
    pub download_title: String,
    pub download_sizes: String,
    pub download_help: String,
    pub download: String,
    pub maven_title: String,
    pub maven_text: String,
    pub maven_help: String,
    pub allow: String,
    pub scan_offline: String,
    pub do_not_show: String,
    pub free_space_setting: String,
    pub free_space_setting_help: String,
    pub base_updates: String,
    pub base_updates_help: String,
    pub with_scan: String,
    pub by_hand: String,
    pub maven_access: String,
    pub maven_access_help: String,
    pub ask: String,
    pub never: String,
    pub dev_dependencies: String,
    pub dev_dependencies_help: String,
    pub gradle_test_dependencies: String,
    pub gradle_test_dependencies_help: String,
    pub included: String,
    pub ignored: String,
}

impl Texts {
    pub fn of(language: Language) -> &'static Self {
        match language {
            Language::French => &FRENCH,
            Language::English => &ENGLISH,
        }
    }

    pub fn size(&self, bytes: u64) -> String {
        let bytes = usize::try_from(bytes).unwrap_or(usize::MAX);
        self.language.texts().fields.size(bytes)
    }

    /// Le jour, à l'heure du PC.
    pub fn date(&self, date: DateTime<Utc>) -> String {
        let date = date.with_timezone(&Local);
        date.format(&self.date_format).to_string()
    }

    /// RG-250 : par exemple « 0:14 ».
    pub fn elapsed(elapsed: Duration) -> String {
        let seconds = elapsed.as_secs();
        format!("{}:{:02}", seconds / 60, seconds % 60)
    }

    /// RG-250 : l'étape, en toutes lettres.
    pub fn stage(&self, stage: Stage) -> &str {
        match stage {
            Stage::Copying => &self.copying,
            Stage::Downloading(Base::Vulnerabilities) => &self.downloading_vulnerabilities,
            Stage::Downloading(Base::Java) => &self.downloading_java,
            Stage::Installing(Base::Vulnerabilities) => &self.installing_vulnerabilities,
            Stage::Installing(Base::Java) => &self.installing_java,
            Stage::Analyzing => &self.analyzing,
        }
    }

    /// RG-250
    pub fn received_sizes(&self, received: Received) -> String {
        let Received { bytes, total } = received;
        let percent = (bytes * 100).checked_div(total).unwrap_or_default();
        self.received
            .replace("{received}", &self.size(bytes))
            .replace("{total}", &self.size(total))
            .replace("{percent}", &percent.to_string())
    }

    pub fn severity_name(&self, severity: Severity) -> &str {
        match severity {
            Severity::Critical => &self.critical,
            Severity::High => &self.high,
            Severity::Medium => &self.medium,
            Severity::Low => &self.low,
            Severity::Unknown => &self.unknown,
        }
    }

    pub fn found(&self, count: usize) -> String {
        counted(count, &self.one_found, &self.many_found)
    }

    /// RG-283
    pub fn incomplete(&self, count: usize) -> String {
        counted(count, &self.one_incomplete, &self.many_incomplete)
    }

    /// Le nom d'une base, et à quoi elle sert (RG-286).
    pub fn base(&self, base: Base) -> (&str, &str) {
        match base {
            Base::Vulnerabilities => (&self.vulnerabilities_base, &self.vulnerabilities_base_help),
            Base::Java => (&self.java_base, &self.java_base_help),
        }
    }

    /// RG-253 : les trois tailles.
    pub fn base_sizes(&self, base: Base) -> String {
        let sizes = base.sizes();
        self.download_sizes
            .replace("{download}", &self.size(sizes.download))
            .replace("{installed}", &self.size(sizes.installed))
            .replace("{peak}", &self.size(sizes.peak))
    }

    /// RG-254
    pub fn old_base(&self, old: OldBase) -> String {
        let text = match (old.has_failed, old.base) {
            (true, Base::Vulnerabilities) => &self.update_failed_vulnerabilities,
            (true, Base::Java) => &self.update_failed_java,
            (false, Base::Vulnerabilities) => &self.outdated_vulnerabilities,
            (false, Base::Java) => &self.outdated_java,
        };
        text.replace("{date}", &self.date(old.updated_at))
    }

    /// Ce qui s'est passé et quoi faire (RG-16). `preserved` : l'espace à préserver (RG-292).
    pub fn failure(&self, failure: Failure, name: &str, preserved: u64) -> String {
        let text = match failure {
            Failure::TrivyNotStarted => &self.trivy_not_started,
            Failure::FileUnreadable => &self.file_unreadable,
            Failure::NotEnoughSpace(shortage) => {
                return self
                    .not_enough_space
                    .replace("{name}", name)
                    .replace("{needed}", &self.size(shortage.needed))
                    .replace("{preserved}", &self.size(preserved))
                    .replace("{free}", &self.size(shortage.free));
            }
            Failure::DiskFull => &self.disk_full,
            Failure::CopyFailed => &self.copy_failed,
            Failure::NoBase(Base::Vulnerabilities) => &self.no_vulnerabilities_base,
            Failure::NoBase(Base::Java) => &self.no_java_base,
            Failure::BaseNotInstalled(Base::Vulnerabilities) => {
                &self.vulnerabilities_base_not_installed
            }
            Failure::BaseNotInstalled(Base::Java) => &self.java_base_not_installed,
            Failure::ScanFailed => &self.scan_failed,
        };
        text.replace("{name}", name)
    }
}

fn counted(count: usize, one: &str, many: &str) -> String {
    if count == 1 {
        one.to_owned()
    } else {
        many.replace("{count}", &count.to_string())
    }
}

fn parse(source: &str) -> Result<Texts, toml::de::Error> {
    toml::from_str(source)
}

/// Le fichier fait partie de l'exe et les tests le vérifient : une erreur ici est un bug.
fn built_in(source: &str) -> Texts {
    parse(source).expect("built-in locale file is valid")
}
