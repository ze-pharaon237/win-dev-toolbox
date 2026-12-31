//! Ce que la notification dit d'une série terminée (RG-279, RG-319) : des nombres, jamais un nom.

use crate::tools::trivy::domain::{
    results::report::Severity,
    scan_list::{EntryId, Problem, ScanList, State},
};

#[cfg(test)]
#[path = "series_summary_test.rs"]
mod series_summary_test;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SeriesSummary {
    pub files: usize,
    pub failures: usize,
    pub critical: usize,
    pub high: usize,
    /// Toutes gravités confondues.
    pub found: usize,
    /// RG-255, RG-283 : tous les fichiers ont été analysés, en entier et sans rien trouver.
    pub is_clean: bool,
}

pub fn sum_up(list: &ScanList, ids: &[EntryId]) -> SeriesSummary {
    let mut summary = SeriesSummary {
        files: ids.len(),
        is_clean: !ids.is_empty(),
        ..SeriesSummary::default()
    };
    for &id in ids {
        let entry = list.get(id);
        summary.is_clean &= entry.is_some_and(|entry| {
            // Un échec garde l'ancien résultat (RG-288), qui ne vient pas de cette série.
            entry.problem.is_none() && entry.state() == State::Clean
        });
        let Some(entry) = entry else { continue };
        if matches!(entry.problem, Some(Problem::Failed(_))) {
            summary.failures += 1;
        } else if let Some(result) = &entry.result {
            summary.critical += result.summary.count(Severity::Critical);
            summary.high += result.summary.count(Severity::High);
            summary.found += result.summary.total();
        }
    }
    summary
}
