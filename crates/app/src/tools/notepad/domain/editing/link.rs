//! Mettre, changer et enlever un lien (RG-348, RG-422, RG-423).

use std::sync::Arc;

use super::{Editing, Selection};
use crate::{
    core::letters,
    tools::notepad::domain::text::{
        line::{Address, Line},
        links::{self, Link},
        note_text::Place,
    },
};

#[cfg(test)]
#[path = "link_test.rs"]
mod link_test;

/// Ce que la bulle du lien montre en s'ouvrant (RG-422).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkHere {
    /// Vide s'il n'y en a pas encore.
    pub address: String,
    /// Il y a un lien à enlever.
    pub is_put: bool,
    /// Rien n'est sélectionné : il faut aussi un texte.
    pub needs_text: bool,
}

impl Editing {
    /// RG-423 : le lien dont le curseur est au milieu, ou dont la sélection ne touche aucun bord.
    pub(super) fn link_around(&self) -> Option<Address> {
        let (start, end) = (self.selection.start(), self.selection.end());
        if start.line != end.line || start.at == 0 {
            return None;
        }
        let (range, address) = self.text.line(start.line).link_at(start.at - 1)?;
        (end.at < range.end).then(|| address.clone())
    }

    /// Le lien que touche le curseur.
    fn link_at_cursor(&self) -> Option<Link> {
        let Place { line, at } = self.selection.cursor;
        let line = self.text.line(line);
        let before = letters::previous(line.text(), at);
        let after = line.any_link_at(at);
        after.or_else(|| (before < at).then(|| line.any_link_at(before)).flatten())
    }

    /// RG-422 : rien dans un bloc de code. Le lien du curseur est d'abord sélectionné en entier : ce que
    /// la bulle va changer se voit.
    pub fn start_link(&mut self) -> Option<LinkHere> {
        if self.is_in_code() {
            return None;
        }
        if self.selection.is_empty()
            && let Some(link) = self.link_at_cursor()
        {
            let line = self.selection.cursor.line;
            self.select(Selection {
                anchor: Place::new(line, link.range.start),
                cursor: Place::new(line, link.range.end),
            });
        }
        let mut address = None;
        let mut is_put = false;
        for (index, range) in self.selected_parts() {
            let line = self.text.line(index);
            if let Some(link) = line.parts_in(range.clone()).find_map(|part| part.link) {
                address = Some(link.to_string());
                is_put = true;
                break;
            }
            let selected = &line.text()[range];
            if links::is_address(selected) {
                address.get_or_insert_with(|| selected.to_owned());
            }
        }
        Some(LinkHere {
            address: address.unwrap_or_default(),
            is_put,
            needs_text: self.selection.is_empty(),
        })
    }

    /// Le curseur se place au bout : ce que je tape ensuite ne remplace pas le lien. `text` ne sert que
    /// sans sélection.
    pub fn put_link(&mut self, text: &str, address: &str) {
        self.history.close_group();
        let link = Address::from(address);
        if self.selection.is_empty() {
            let style = self.style_here();
            let text = if text.is_empty() { address } else { text };
            let line = Line::styled(text, style);
            let line = line.linked(0..text.len(), Some(&link));
            self.replace_selection(vec![Arc::new(line)], None);
            self.typing_style = Some(style);
            return;
        }
        self.change_parts(|line, range| line.linked(range, Some(&link)));
        self.select(Selection::at(self.selection.end()));
    }

    pub fn remove_link(&mut self) {
        self.history.close_group();
        self.change_parts(|line, range| line.linked(range, None));
    }
}
