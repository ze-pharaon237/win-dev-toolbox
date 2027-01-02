//! F-89 : chercher dans la liste, sur ce qui est affiché.

use std::ops::Range;

use super::{Entry, Project};
use crate::tools::trivy::domain::text_search::TextSearch;

#[cfg(test)]
#[path = "list_search_test.rs"]
mod list_search_test;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListSearch(TextSearch);

impl ListSearch {
    /// Rien si le texte est vide.
    pub fn new(text: &str) -> Option<Self> {
        TextSearch::new(&with_slashes(text)).map(Self)
    }

    /// RG-659
    pub(super) fn keeps(&self, project: &Project<'_>, entry: &Entry) -> bool {
        let twin_path = project.twin_path.map(|path| path.display().to_string());
        self.0.is_in(&project.shown_path(Some(entry)))
            || self.0.is_in(&entry.tag)
            || twin_path.is_some_and(|path| !self.found_in(&path).is_empty())
    }

    /// Où est ce qui est cherché, en nombre de caractères. Un chemin de Windows convient aussi.
    pub fn found_in(&self, text: &str) -> Vec<Range<usize>> {
        self.0.found_in(&text.replace('\\', "/"))
    }
}

/// « dossier / module » et « dossier\module » s'écrivent « dossier/module ».
fn with_slashes(text: &str) -> String {
    let parts = text.split(['/', '\\']).map(str::trim);
    parts.collect::<Vec<_>>().join("/")
}
