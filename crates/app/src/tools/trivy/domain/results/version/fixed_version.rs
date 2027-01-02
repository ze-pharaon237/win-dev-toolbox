//! Lire les versions corrigées, telles que Trivy les écrit (RG-271).

use std::cmp::Ordering;

use super::Ecosystem;

/// La plus petite version corrigée d'une branche.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct FixedVersion<'a> {
    pub version: &'a str,
    /// « >1.10.8 » : corrigée dans la version suivante, que Trivy ne nomme pas.
    is_after: bool,
}

impl<'a> FixedVersion<'a> {
    /// Trivy donne presque toujours une version seule. D'anciennes fiches de npm ont une condition :
    /// « >=4.17.19 », « ~0.2.2 », « >=3.11 <4 », ou « <0.0.0 » quand rien n'est corrigé.
    fn read(condition: &'a str) -> Option<Self> {
        let is_operator = |letter: char| "<>=~^ ".contains(letter);
        let condition = condition.trim();
        let start = condition.find(|letter| !is_operator(letter))?;
        let (operator, rest) = condition.split_at(start);
        let operator = operator.trim_end();
        // Une limite haute ne dit pas quelle version installer.
        if operator.starts_with('<') {
            return None;
        }
        Some(Self {
            version: rest.split(is_operator).next()?,
            is_after: operator == ">",
        })
    }

    /// Sa place par rapport à une version installée.
    pub fn against(self, ecosystem: Ecosystem, installed: &str) -> Ordering {
        let order = ecosystem.compare(self.version, installed);
        order.then(self.is_after.cmp(&false))
    }

    pub fn compare(self, ecosystem: Ecosystem, other: Self) -> Ordering {
        let order = ecosystem.compare(self.version, other.version);
        order.then(self.is_after.cmp(&other.is_after))
    }

    /// Ce que l'appli affiche : la version seule, sauf quand elle n'est pas connue.
    pub fn text(self) -> String {
        let before = if self.is_after { "> " } else { "" };
        format!("{before}{}", self.version)
    }
}

/// « 2.12.2, 2.15.0 » : une par branche.
pub(super) fn listed(fixed: &str) -> impl Iterator<Item = FixedVersion<'_>> {
    fixed.split(',').filter_map(FixedVersion::read)
}

/// RG-263 : faux aussi pour « <0.0.0 ».
pub fn is_fixable(fixed: &str) -> bool {
    listed(fixed).next().is_some()
}
