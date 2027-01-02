//! Une page dans le panneau : son nom, son algorithme, son état et son épingle (RG-116, RG-117).

use eframe::egui::{Button, Ui};

use super::pages_panel::PageAction;
use crate::ui::components::buttons::text_button;
use crate::{
    tools::jwt::{
        domain::pages::page_list::{Entry, PageId},
        texts::Texts,
    },
    ui::components::{
        list_row::{self, ListRow},
        name_field::{NameEnd, NameField},
    },
};

/// Un nom en cours de saisie.
pub struct Renaming {
    pub id: PageId,
    field: NameField,
}

impl Renaming {
    pub fn new(id: PageId, name: String) -> Self {
        let field = NameField::new(name);
        Self { id, field }
    }
}

pub fn show(
    ui: &mut Ui,
    entry: &Entry,
    is_current: bool,
    can_pin: bool,
    texts: &Texts,
    now: i64,
    actions: &mut Vec<PageAction>,
) {
    let row = ListRow {
        name: &entry.name,
        details: &texts.page_details(&entry.summary, now),
        is_current,
        is_pinned: entry.is_pinned,
        icon: None,
    };
    let response = row.show(ui);
    // RG-169 : le premier clic a déjà ouvert la page.
    if response.double_clicked() {
        actions.push(PageAction::StartRenaming(entry.id));
    } else if response.clicked() && !is_current {
        actions.push(PageAction::Open(entry.id));
    }
    response.context_menu(|ui| {
        let pin = if entry.is_pinned {
            &texts.common().unpin
        } else {
            &texts.common().pin
        };
        for (text, is_enabled, action) in [
            (
                &texts.common().rename,
                true,
                PageAction::StartRenaming(entry.id),
            ),
            (
                &texts.common().duplicate,
                true,
                PageAction::Duplicate(entry.id),
            ),
            (pin, can_pin, PageAction::Pin(entry.id, !entry.is_pinned)),
            (&texts.common().delete, true, PageAction::Delete(entry.id)),
        ] {
            let button = match action {
                PageAction::Delete(_) => text_button::removal(ui, text),
                _ => Button::new(text),
            };
            if ui.add_enabled(is_enabled, button).clicked() {
                actions.push(action);
                ui.close();
            }
        }
    });
}

pub fn show_renaming(
    ui: &mut Ui,
    renaming: &mut Renaming,
    texts: &Texts,
    actions: &mut Vec<PageAction>,
) {
    let field = &mut renaming.field;
    let end = field.show(ui, &texts.common().rename, f32::INFINITY, list_row::PADDING);
    actions.extend(end.map(|end| match end {
        NameEnd::Renamed(name) => PageAction::Rename(renaming.id, name),
        NameEnd::Cancelled => PageAction::CancelRenaming,
    }));
}
