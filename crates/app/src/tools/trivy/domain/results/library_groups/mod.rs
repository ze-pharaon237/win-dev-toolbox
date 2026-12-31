//! Les vulnérabilités d'un résultat, regroupées par bibliothèque et filtrées par gravité (RG-270 à RG-272,
//! RG-309, RG-310).

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::{
    report::{Severity, Vulnerability},
    version::{self, Ecosystem},
};

#[cfg(test)]
#[path = "library_groups_test.rs"]
mod library_groups_test;

/// RG-309 : ce que corrige la version proposée pour une bibliothèque.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FixScope {
    /// Les vulnérabilités affichées.
    #[default]
    Visible,
    /// Toutes, même masquées par le filtre.
    All,
}

/// RG-272 : les gravités masquées. Aucune au départ.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SeverityFilter {
    hidden: [bool; Severity::FROM_WORST.len()],
}

impl SeverityFilter {
    pub fn shows(&self, severity: Severity) -> bool {
        !self.hidden[severity as usize]
    }

    pub fn toggle(&mut self, severity: Severity) {
        let hidden = &mut self.hidden[severity as usize];
        *hidden = !*hidden;
    }
}

/// RG-310 : une bibliothèque dans une version précise.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibraryGroup {
    pub library: String,
    pub installed: String,
    pub worst: Severity,
    /// Ses vulnérabilités affichées, de la plus grave à la moins grave : leur place dans le résultat.
    pub shown: Vec<usize>,
    /// RG-271 : la version à installer.
    pub proposed: Option<String>,
    /// Parmi celles qui sont affichées.
    pub without_fix: usize,
}

/// RG-553 : ne garde que les vulnérabilités cherchées. La version à installer ne change pas : elle
/// corrige toujours ce que le filtre affiche.
pub fn keep(
    groups: &mut Vec<LibraryGroup>,
    found: &[Vulnerability],
    ecosystem: Ecosystem,
    is_kept: impl Fn(&Vulnerability) -> bool,
) {
    for group in &mut *groups {
        group.shown.retain(|&place| is_kept(&found[place]));
        let shown = group.shown.iter().map(|&place| &found[place]);
        let without_fix = shown.filter(|one| one.proposed(ecosystem).is_none());
        group.without_fix = without_fix.count();
        if let Some(&first) = group.shown.first() {
            group.worst = found[first].severity;
        }
    }
    groups.retain(|group| !group.shown.is_empty());
    // La pire reste en premier (RG-270).
    groups.sort_by_key(|group| group.shown[0]);
}

/// `found` est déjà trié de la plus grave à la moins grave : le premier groupe rencontré est le pire.
pub fn group(
    found: &[Vulnerability],
    ecosystem: Ecosystem,
    filter: &SeverityFilter,
    scope: FixScope,
) -> Vec<LibraryGroup> {
    let mut groups: Vec<LibraryGroup> = Vec::new();
    let mut places: HashMap<(&str, &str), usize> = HashMap::new();
    // Ce que doit corriger la version proposée, dans l'ordre des groupes.
    let mut fixes: Vec<Vec<&str>> = Vec::new();
    let shown = (found.iter().enumerate()).filter(|(_, one)| filter.shows(one.severity));
    for (index, one) in shown {
        let place = *places
            .entry((&one.library, &one.installed))
            .or_insert_with(|| {
                groups.push(LibraryGroup {
                    library: one.library.clone(),
                    installed: one.installed.clone(),
                    worst: one.severity,
                    shown: Vec::new(),
                    proposed: None,
                    without_fix: 0,
                });
                fixes.push(Vec::new());
                groups.len() - 1
            });
        let group = &mut groups[place];
        group.shown.push(index);
        group.without_fix += usize::from(one.proposed(ecosystem).is_none());
        fixes[place].push(&one.fixed);
    }
    if scope == FixScope::All {
        for one in found.iter().filter(|one| !filter.shows(one.severity)) {
            if let Some(&place) = places.get(&(&*one.library, &*one.installed)) {
                fixes[place].push(&one.fixed);
            }
        }
    }
    for (group, fixes) in groups.iter_mut().zip(fixes) {
        group.proposed = version::proposed_for_all(ecosystem, &group.installed, &fixes);
    }
    groups
}
