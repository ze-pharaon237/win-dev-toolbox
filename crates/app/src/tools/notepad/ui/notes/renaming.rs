//! Un nom de note en cours de saisie, dans l'un des deux groupes de la liste (RG-352).

use eframe::egui::{Ui, Vec2};

use super::note_actions::NoteAction;
use crate::{
    tools::notepad::{
        domain::notes::{note_index::NoteId, note_list::Group},
        texts::Texts,
        ui::actions::Action,
    },
    ui::components::name_field::{NameEnd, NameField},
};

pub struct Renaming {
    id: NoteId,
    group: Group,
    field: NameField,
}

impl Renaming {
    pub fn new(id: NoteId, group: Group, name: String) -> Self {
        let field = NameField::new(name);
        Self { id, group, field }
    }

    /// Le champ remplace-t-il ce nom-là ?
    pub fn is_at(&self, id: NoteId, group: Group) -> bool {
        self.id == id && self.group == group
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
