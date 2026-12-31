//! La bande qui conseille de fermer des notes, au-dessus de la note (RG-459, RG-460).

use eframe::egui::{Align, Frame, Label, Layout, Margin, RichText, Ui};
use egui_phosphor::regular as icons;

use crate::{
    tools::notepad::{NotepadTool, OpenNote, texts::Texts},
    ui::{components::buttons::icon_button, style},
};

const PADDING: Margin = Margin::symmetric(10, 6);

impl NotepadTool {
    /// RG-353, RG-459 : en octets. Rien si la mémoire n'est pas limitée.
    pub(in crate::tools::notepad::ui) fn memory_limit(&self) -> Option<usize> {
        self.memory.or(self.settings.memory_limit.bytes())
    }

    /// Le texte de toutes les notes ouvertes, en mémoire ou non.
    fn tabs_bytes(&self) -> usize {
        let Some(list) = &self.list else { return 0 };
        let tabs = list.tabs().iter().map(|tab| {
            let note = self.loaded().find(|note| note.id == tab.id);
            let on_disk = || list.get(tab.id).map_or(0, |entry| entry.bytes);
            note.map_or_else(on_disk, OpenNote::bytes)
        });
        tabs.sum()
    }

    pub(in crate::tools::notepad::ui) fn show_memory_band(&mut self, ui: &mut Ui, texts: &Texts) {
        let tabs = self.list.as_ref().map_or(0, |list| list.tabs().len());
        let bytes = self.tabs_bytes();
        let limit = self
            .memory_limit()
            .filter(|limit| tabs > 1 && bytes > *limit);
        let Some(limit) = limit else {
            // Elle reviendra au prochain dépassement.
            self.is_band_closed = false;
            return;
        };
        if self.is_band_closed {
            return;
        }
        let frame = Frame::new()
            .fill(ui.visuals().faint_bg_color)
            .stroke(ui.visuals().window_stroke)
            .corner_radius(style::CARD_RADIUS)
            .inner_margin(PADDING);
        let color = ui.visuals().warn_fg_color;
        frame.show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(icons::WARNING).color(color));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if icon_button::discreet(ui, icons::X, &texts.common().hide_message) {
                        self.is_band_closed = true;
                        // La frappe continue dans la note.
                        if let Some(note) = &mut self.note {
                            note.take_focus();
                        }
                    }
                    ui.with_layout(Layout::top_down(Align::Min), |ui| {
                        let text = RichText::new(texts.heavy_tabs(bytes, limit)).color(color);
                        ui.add(Label::new(text).wrap());
                    });
                });
            });
        });
    }
}
