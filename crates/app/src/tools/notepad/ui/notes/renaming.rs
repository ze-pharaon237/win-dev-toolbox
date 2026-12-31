//! Un nom de note en cours de saisie, dans la liste ou dans l'onglet (RG-352).

use eframe::egui::{Ui, Vec2};

use super::note_actions::NoteAction;
use crate::{
    tools::notepad::{domain::notes::note_index::NoteId, texts::Texts, ui::actions::Action},
    ui::components::name_field::{NameEnd, NameField},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NamePlace {
    List,
    Tab,
}

pub struct Renaming {
    id: NoteId,
    place: NamePlace,
    field: NameField,
}

impl Renaming {
    pub fn new(id: NoteId, place: NamePlace, name: String) -> Self {
        let field = NameField::new(name);
        Self { id, place, field }
    }

    /// Le champ remplace-t-il ce nom-là ?
    pub fn is_at(&self, id: NoteId, place: NamePlace) -> bool {
        self.id == id && self.place == place
    }

    pub fn show(
        &mut self,
        ui: &mut Ui,
        texts: &Texts,
        width: f32,
        padding: Vec2,
        actions: &mut Vec<Action>,
    ) {
        let end = self.field.show(ui, &texts.common().rename, width, padding);
        actions.extend(end.map(|end| {
            Action::Notes(match end {
                NameEnd::Renamed(name) => NoteAction::Rename(self.id, name),
                NameEnd::Cancelled => NoteAction::CancelRenaming,
            })
        }));
    }
}
