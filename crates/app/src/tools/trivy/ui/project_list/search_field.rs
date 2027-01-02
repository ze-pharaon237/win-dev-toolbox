//! Le champ « Rechercher » de la liste (RG-658), et ce qui est replié pendant une recherche (RG-660).

use std::collections::BTreeSet;

use eframe::egui::{Id, Key, Modifiers, Popup, TextEdit, Ui, WidgetInfo, accesskit::Role};

use crate::tools::trivy::{
    domain::scan_list::{Fold, ScanList, list_search::ListSearch},
    texts::Texts,
};
use crate::ui::components::line_field;

const MAX_SEARCH: usize = 200;

#[derive(Default)]
pub struct SearchField {
    /// Tel qu'il est saisi.
    text: String,
    /// Replié à la main depuis le dernier changement du texte.
    folded: BTreeSet<Fold>,
}

impl SearchField {
    /// Rien si le champ est vide.
    pub fn search(&self) -> Option<ListSearch> {
        ListSearch::new(&self.text)
    }

    /// Rend faux s'il n'y avait rien à effacer.
    pub fn clear(&mut self) -> bool {
        self.folded.clear();
        // Des espaces seuls s'effacent aussi.
        !std::mem::take(&mut self.text).is_empty()
    }

    pub fn is_open(&self, list: &ScanList, fold: &Fold) -> bool {
        match self.search() {
            Some(_) => !self.folded.contains(fold),
            None => !list.is_collapsed(fold),
        }
    }

    /// Rend faux si rien n'est cherché : c'est alors la liste qui retient ce qui est replié.
    pub fn toggle(&mut self, fold: &Fold) -> bool {
        if self.search().is_none() {
            return false;
        }
        if !self.folded.remove(fold) {
            self.folded.insert(fold.clone());
        }
        true
    }

    pub fn show(&mut self, ui: &mut Ui, texts: &Texts, width: f32) {
        let id = Id::unique("trivy_list_search");
        // Avant l'affichage : une lettre de plus ne doit pas arriver dans le champ.
        let is_wanted = ui.is_enabled()
            && !Popup::is_any_open(ui.ctx())
            && ui.input_mut(|input| input.consume_key(Modifiers::COMMAND, Key::F));
        if is_wanted {
            ui.memory_mut(|memory| memory.request_focus(id));
        }
        let field = TextEdit::singleline(&mut self.text)
            .id(id)
            .hint_text(&texts.search)
            .char_limit(MAX_SEARCH)
            .desired_width(width);
        let field = line_field::add(ui, field).on_hover_text(&texts.list_search_help);
        field.widget_info(|| WidgetInfo::labeled(Role::SearchInput, true, &texts.search));
        if field.changed() {
            self.folded.clear();
        }
    }
}
