//! Les textes des notifications (RG-318, RG-319). Ni chemin, ni nom de fichier ou de projet.

use super::{Texts, counted};
use crate::{
    core::notifications::NewsText,
    tools::trivy::domain::{bases::Base, scan::series_summary::SeriesSummary},
};

impl Texts {
    pub fn series_news(&self, summary: &SeriesSummary) -> NewsText {
        let title = if summary.failures == 0 {
            self.news_scan_done.clone()
        } else if summary.failures == summary.files {
            self.news_scan_failed.clone()
        } else {
            counted(
                summary.failures,
                &self.news_one_failure,
                &self.news_many_failures,
            )
        };
        let files = counted(summary.files, &self.one_scanned, &self.many_scanned);
        let detail = match self.findings(summary) {
            Some(findings) => format!("{files} · {findings}"),
            None => files,
        };
        NewsText { title, detail }
    }

    /// Vide si rien n'a été trouvé, sans que ce soit une preuve (RG-255, RG-283).
    fn findings(&self, summary: &SeriesSummary) -> Option<String> {
        if summary.is_clean {
            return Some(self.clean.clone());
        }
        if summary.found == 0 {
            return None;
        }
        if summary.critical + summary.high == 0 {
            let found = self.found(summary.found);
            return Some(self.none_serious.replace("{found}", &found));
        }
        let critical = (summary.critical, &self.one_critical, &self.many_critical);
        let high = (summary.high, &self.one_high, &self.many_high);
        let parts = [critical, high].into_iter().filter(|part| part.0 > 0);
        let parts = parts.map(|(count, one, many)| counted(count, one, many));
        Some(parts.collect::<Vec<_>>().join(", "))
    }

    pub fn crash_news(&self) -> NewsText {
        NewsText {
            title: self.news_scan_crashed.clone(),
            detail: String::new(),
        }
    }

    pub fn base_news(&self, base: Base, is_done: bool) -> NewsText {
        let title = if is_done {
            &self.news_base_done
        } else {
            &self.news_base_failed
        };
        NewsText {
            title: title.clone(),
            detail: self.base(base).0.to_owned(),
        }
    }
}
