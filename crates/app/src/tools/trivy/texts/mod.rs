//! Les textes de l'outil, dans les deux langues (RG-60).

use std::{sync::LazyLock, time::Duration};

use chrono::{DateTime, Local, NaiveDate, Utc};

use super::domain::{
    bases::Base,
    files::skipped_part::SkipReason,
    results::{csv_export::Column, report::Severity},
    scan::{Failure, OldBase, progress::Stage, trivy_output::Received},
};
use crate::core::i18n::{ColorTexts, CommonTexts, FieldTexts, Language};

mod base_texts;
mod news_texts;

#[cfg(test)]
#[path = "texts_test.rs"]
mod texts_test;

const FRENCH_SOURCE: &str = include_str!("../locales/fr.toml");
const ENGLISH_SOURCE: &str = include_str!("../locales/en.toml");

static FRENCH: LazyLock<Texts> = LazyLock::new(|| built_in(FRENCH_SOURCE));
static ENGLISH: LazyLock<Texts> = LazyLock::new(|| built_in(ENGLISH_SOURCE));

crate::locale_texts! {
/// Un texte absent ou en trop dans un fichier est une erreur. `{mot}` est remplacé à l'affichage.
pub struct Texts {
    /// Celle du fichier : elle donne aussi les textes communs.
    pub language: Language,
    pub name: String,
    pub description: String,
    pub file: String,
    pub file_filter: String,
    pub empty_page: String,
    pub not_accepted: String,
    pub accepted_files: String,
    pub one_file: String,
    pub busy: String,
    pub copying: String,
    pub downloading_vulnerabilities: String,
    pub downloading_java: String,
    pub installing_vulnerabilities: String,
    pub installing_java: String,
    pub analyzing: String,
    pub received: String,
    pub messages: String,
    pub closing: String,
    pub clean: String,
    pub one_found: String,
    pub many_found: String,
    pub not_analyzed: String,
    pub not_analyzed_help: String,
    pub one_incomplete: String,
    pub many_incomplete: String,
    pub one_library: String,
    pub many_libraries: String,
    pub incomplete_help: String,
    pub inexact_versions: String,
    pub old_go_mod: String,
    pub old_pnpm_lock: String,
    pub pipfile_develop: String,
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
    pub title: String,
    pub no_fix: String,
    pub cancelled: String,
    pub crashed: String,
    pub folder_read_only: String,
    pub folder_on_network: String,
    pub trivy_not_started: String,
    pub file_unreadable: String,
    pub copy_unreadable: String,
    pub not_enough_space: String,
    pub disk_full: String,
    pub copy_failed: String,
    pub no_vulnerabilities_base: String,
    pub no_java_base: String,
    pub vulnerabilities_base_not_installed: String,
    pub java_base_not_installed: String,
    pub scan_failed: String,
    pub date_format: String,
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
    pub not_removed: String,
    pub folder_not_opened: String,
    pub open_folder: String,
    pub folder_missing: String,
    pub list_search_help: String,
    pub no_file_matches: String,
    pub remove_group: String,
    pub remove_shown: String,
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
    /// RG-705 : les onglets des réglages, puis les titres de leurs blocs.
    pub scan_tab: String,
    pub base_tab: String,
    pub scan_block: String,
    pub result_block: String,
    pub base_block: String,
    pub space_block: String,
    pub free_space_setting: String,
    pub free_space_setting_help: String,
    pub base_updates: String,
    pub base_updates_help: String,
    pub with_scan: String,
    pub by_hand: String,
    pub maven_access: String,
    pub maven_access_help: String,
    pub dev_dependencies: String,
    pub dev_dependencies_help: String,
    pub gradle_test_dependencies: String,
    pub gradle_test_dependencies_help: String,
    pub own_file: String,
    pub original_not_found: String,
    pub folder: String,
    pub tag: String,
    pub tag_help: String,
    pub wrong_tag: String,
    pub nothing_found: String,
    pub unreachable: String,
    pub searching: String,
    pub scan_one: String,
    pub scan_many: String,
    pub one_unreadable: String,
    pub many_unreadable: String,
    pub file_column: String,
    pub critical_column: String,
    pub high_column: String,
    pub medium_column: String,
    pub low_column: String,
    pub unknown_column: String,
    pub fixable_column: String,
    pub fixable_help: String,
    pub date_column: String,
    pub rescan: String,
    pub update: String,
    pub rescan_all: String,
    pub update_all: String,
    pub remove_all: String,
    pub waiting: String,
    pub running: String,
    pub incomplete_state: String,
    pub to_rescan: String,
    pub cancelled_state: String,
    pub not_found: String,
    pub failed: String,
    pub no_copy: String,
    pub back: String,
    pub rescan_short: String,
    pub search: String,
    pub no_match: String,
    pub reading: String,
    pub remove_project: String,
    pub remove_everything: String,
    pub remove_help: String,
    pub list_set_aside: String,
    pub list_not_saved: String,
    pub copies: String,
    pub copies_help: String,
    pub results: String,
    pub results_help: String,
    pub clean_up_copies: String,
    pub clean_up_copies_help: String,
    pub clean_up_results: String,
    pub clean_up_results_help: String,
    pub rank: String,
    pub many_failures: String,
    pub without_one_fix: String,
    pub without_many_fixes: String,
    pub fixed_versions: String,
    pub source: String,
    pub published: String,
    pub modified: String,
    pub link_copied: String,
    pub cves: String,
    pub one_fixable: String,
    pub many_fixable: String,
    pub shown_of: String,
    pub scanned: String,
    pub fold_all: String,
    pub unfold_all: String,
    pub all_hidden: String,
    pub fixes_visible_help: String,
    pub fixes_all_help: String,
    pub proposed_version: String,
    pub proposed_version_help: String,
    pub fixes_visible: String,
    pub export_title: String,
    pub one_exported: String,
    pub many_exported: String,
    pub export: String,
    pub exported: String,
    pub export_failed: String,
    pub csv_filter: String,
    pub separator: String,
    pub separator_help: String,
    pub semicolon: String,
    pub comma: String,
    pub no_column: String,
    pub installed_column: String,
    pub proposed_column: String,
    pub link_column: String,
    pub fixed_versions_column: String,
    pub status_column: String,
    pub description_column: String,
    pub cvss_score_column: String,
    pub cvss_vector_column: String,
    pub severity_source_column: String,
    pub cwe_column: String,
    pub published_column: String,
    pub modified_column: String,
    pub path_column: String,
    pub references_column: String,
    pub closing_base: String,
    pub busy_base: String,
    pub base_valid: String,
    pub base_outdated: String,
    pub still_valid_title: String,
    pub still_valid: String,
    pub base_download_help: String,
    pub base_updated: String,
    pub base_cancelled: String,
    pub base_crashed: String,
    pub base_not_downloaded: String,
    pub base_not_installed: String,
    pub base_folder_failed: String,
    pub base_no_space: String,
    pub base_disk_full: String,
    pub old_base_stays: String,
    pub notifications: String,
    pub notifications_help: String,
    pub trivy_version: String,
    pub trivy_version_help: String,
    pub news_scan_done: String,
    pub news_scan_failed: String,
    pub news_scan_crashed: String,
    pub news_one_failure: String,
    pub news_many_failures: String,
    pub news_base_done: String,
    pub news_base_failed: String,
    pub one_scanned: String,
    pub many_scanned: String,
    pub one_critical: String,
    pub many_critical: String,
    pub one_high: String,
    pub many_high: String,
    pub none_serious: String,
    /// RG-741 : les titres des groupes de couleurs.
    pub severity_colors: String,
    pub mark_colors: String,
    /// RG-603
    pub theme_colors: ColorTexts,
}
}

impl Texts {
    pub fn of(language: Language) -> &'static Self {
        match language {
            Language::French => &FRENCH,
            Language::English => &ENGLISH,
        }
    }

    /// Les textes qui ont le même sens dans toute l'appli.
    pub fn common(&self) -> &'static CommonTexts {
        &self.language.texts().common
    }

    pub fn fields(&self) -> &'static FieldTexts {
        &self.language.texts().fields
    }

    pub fn size(&self, bytes: u64) -> String {
        let bytes = usize::try_from(bytes).unwrap_or(usize::MAX);
        self.fields().size(bytes)
    }

    /// Le jour, à l'heure du PC.
    pub fn date(&self, date: DateTime<Utc>) -> String {
        let date = date.with_timezone(&Local);
        date.format(&self.date_format).to_string()
    }

    /// Le jour d'une date écrite par Trivy, comme « 2020-07-15T17:15:11.797Z ». Vide s'il est illisible.
    pub fn day(&self, date: &str) -> String {
        let day = date.split('T').next().and_then(|day| day.parse().ok());
        day.map_or(String::new(), |day: NaiveDate| {
            day.format(&self.date_format).to_string()
        })
    }

    /// RG-306 : l'âge d'un scan, ou sa date et son heure au bout d'un jour.
    pub fn age(&self, date: DateTime<Utc>, now: DateTime<Utc>) -> String {
        let gaps = &self.language.texts().gaps;
        gaps.age(date.timestamp(), now.timestamp())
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

    /// Le début de son nom, pour une colonne étroite (RG-263).
    pub fn severity_column(&self, severity: Severity) -> &str {
        match severity {
            Severity::Critical => &self.critical_column,
            Severity::High => &self.high_column,
            Severity::Medium => &self.medium_column,
            Severity::Low => &self.low_column,
            Severity::Unknown => &self.unknown_column,
        }
    }

    /// RG-636 : `text` est un message de refus. La liste n'est écrite qu'une fois.
    pub fn with_files(&self, text: &str) -> String {
        text.replace("{files}", &self.accepted_files)
    }

    /// RG-246
    pub fn scan(&self, count: usize) -> String {
        counted(count, &self.scan_one, &self.scan_many)
    }

    /// RG-244
    pub fn unreadable_folders(&self, count: usize) -> String {
        counted(count, &self.one_unreadable, &self.many_unreadable)
    }

    pub fn failures(&self, count: usize) -> String {
        self.many_failures.replace("{count}", &count.to_string())
    }

    /// RG-249 : « 3 sur 12 », rien pour un fichier seul.
    pub fn rank(&self, rank: usize, count: usize) -> String {
        if count < 2 {
            return String::new();
        }
        self.rank
            .replace("{rank}", &rank.to_string())
            .replace("{count}", &count.to_string())
    }

    pub fn found(&self, count: usize) -> String {
        counted(count, &self.one_found, &self.many_found)
    }

    /// RG-514
    pub fn cves(&self, count: usize) -> String {
        self.cves.replace("{count}", &count.to_string())
    }

    /// RG-555 : « 8 affichées sur 11 · 10 corrigeables · scan il y a 9 h ».
    pub fn result_summary(&self, shown: usize, count: usize, fixable: usize, age: &str) -> String {
        let found = if shown < count {
            self.shown_of
                .replace("{shown}", &shown.to_string())
                .replace("{count}", &count.to_string())
        } else {
            self.found(count)
        };
        let fixable = counted(fixable, &self.one_fixable, &self.many_fixable);
        let scanned = self.scanned.replace("{age}", age);
        format!("{found} · {fixable} · {scanned}")
    }

    pub fn files(&self, count: usize) -> String {
        counted(count, &self.one_scanned, &self.many_scanned)
    }

    /// RG-271
    pub fn without_fix(&self, count: usize) -> String {
        counted(count, &self.without_one_fix, &self.without_many_fixes)
    }

    /// RG-274
    pub fn exported_count(&self, count: usize) -> String {
        counted(count, &self.one_exported, &self.many_exported)
    }

    /// Le titre d'une colonne de l'export.
    pub fn column(&self, column: Column) -> &str {
        match column {
            Column::Id => &self.vulnerability,
            Column::Severity => &self.severity,
            Column::Library => &self.library,
            Column::Installed => &self.installed_column,
            Column::Proposed => &self.proposed_column,
            Column::Title => &self.title,
            Column::Link => &self.link_column,
            Column::FixedVersions => &self.fixed_versions_column,
            Column::Status => &self.status_column,
            Column::Description => &self.description_column,
            Column::CvssScore => &self.cvss_score_column,
            Column::CvssVector => &self.cvss_vector_column,
            Column::SeveritySource => &self.severity_source_column,
            Column::Cwe => &self.cwe_column,
            Column::Published => &self.published_column,
            Column::Modified => &self.modified_column,
            Column::Path => &self.path_column,
            Column::References => &self.references_column,
        }
    }

    /// RG-283. 0 : il en manque, sans savoir combien (RG-640).
    pub fn incomplete(&self, count: usize) -> String {
        match count {
            0 => self.incomplete_state.clone(),
            count => counted(count, &self.one_incomplete, &self.many_incomplete),
        }
    }

    pub fn libraries(&self, count: usize) -> String {
        counted(count, &self.one_library, &self.many_libraries)
    }

    /// RG-639, RG-640, RG-648
    pub fn skipped(&self, reason: SkipReason) -> &str {
        match reason {
            SkipReason::InexactVersions => &self.inexact_versions,
            SkipReason::OldGoMod => &self.old_go_mod,
            SkipReason::OldPnpmLock => &self.old_pnpm_lock,
            SkipReason::PipfileDevelop => &self.pipfile_develop,
        }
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
            Failure::CopyUnreadable => &self.copy_unreadable,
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

    /// La même raison sur la ligne du fichier, sans répéter son nom.
    pub fn reason(&self, failure: Failure, preserved: u64) -> String {
        // RG-267
        if failure == Failure::FileUnreadable {
            return self.original_not_found.clone();
        }
        const NAME: &str = "{name}";
        let text = self.failure(failure, NAME, preserved);
        let reason = text.strip_prefix(NAME).unwrap_or(&text);
        reason.trim_start_matches([' ', ':']).to_owned()
    }
}

fn counted(count: usize, one: &str, many: &str) -> String {
    if count == 1 {
        one.to_owned()
    } else {
        many.replace("{count}", &count.to_string())
    }
}

/// Le fichier fait partie de l'exe et les tests le vérifient : une erreur ici est un bug.
fn built_in(source: &str) -> Texts {
    parse(source).expect("built-in locale file is valid")
}
