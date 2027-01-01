//! La corbeille, à la place de la note (F-72, RG-362, RG-414).

use eframe::egui::{
    Align, Button, Key, Label, Layout, Modifiers, RichText, ScrollArea, Ui, WidgetInfo,
    accesskit::Role, vec2,
};

use super::{confirmation::Confirmation, note_actions::NoteAction};
use crate::{
    tools::notepad::{NotepadTool, domain::notes::trash, texts::Texts, ui::actions::Action},
    ui::style,
};

const ROW: f32 = 48.0;
const LINE_GAP: f32 = 2.0;

impl NotepadTool {
    pub(in crate::tools::notepad::ui) fn show_trash(
        &self,
        ui: &mut Ui,
        texts: &Texts,
        actions: &mut Vec<Action>,
    ) {
        let Some(list) = &self.list else { return };
        let is_escaped = self.confirmation.is_none()
            && self.panel.renaming.is_none()
            && ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape));
        if is_escaped {
            actions.push(Action::Notes(NoteAction::HideTrash));
        }
        let removed = list.trash();
        ui.horizontal(|ui| {
            ui.label(RichText::new(&texts.trash).size(style::SECTION_TITLE_SIZE));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button(&texts.back_to_note).clicked() {
                    actions.push(Action::Notes(NoteAction::HideTrash));
                }
                let button = Button::new(&texts.empty_trash);
                if ui.add_enabled(!removed.is_empty(), button).clicked() {
                    let action = NoteAction::Ask(Confirmation::EmptyTrash);
                    actions.push(Action::Notes(action));
                }
            });
        });
        if removed.is_empty() {
            ui.weak(&texts.no_removed_note);
            return;
        }
        let today = (self.today)();
        // Seules les lignes visibles sont dessinées.
        let rows = ScrollArea::vertical().auto_shrink(false);
        rows.show_rows(ui, ROW, removed.len(), |ui, range| {
            for removed in &removed[range] {
                let entry = &removed.entry;
                let size = vec2(ui.available_width(), ROW);
                ui.allocate_ui_with_layout(size, Layout::right_to_left(Align::Center), |ui| {
                    for (text, action) in [
                        (&texts.erase, NoteAction::Ask(Confirmation::Erase(entry.id))),
                        (&texts.restore, NoteAction::Restore(entry.id)),
                    ] {
                        let response = ui.button(text);
                        // Plusieurs lignes ont les mêmes boutons.
                        let name = format!("{text} : {}", entry.name);
                        response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &name));
                        if response.clicked() {
                            actions.push(Action::Notes(action));
                        }
                    }
                    ui.with_layout(Layout::top_down(Align::Min), |ui| {
                        ui.spacing_mut().item_spacing.y = LINE_GAP;
                        ui.add(Label::new(&entry.name).truncate());
                        let kept = self.settings.trash_kept;
                        let left = trash::days_left(removed.removed_on, today, kept);
                        ui.add(Label::new(RichText::new(texts.days_left(left)).weak()).truncate());
                    });
                });
            }
        });
    }
}
