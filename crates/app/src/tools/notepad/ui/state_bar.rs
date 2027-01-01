//! La barre du bas : l'enregistrement et la taille de la note (RG-356, RG-452), et l'aide des raccourcis.

use eframe::egui::{Align, Button, CursorIcon, Label, Layout, RichText, Ui};
use egui_phosphor::regular as icons;

use crate::{
    core::zoom,
    tools::notepad::{
        domain::notes::keeping::{Keeping, SaveState},
        texts::Texts,
    },
    ui::theme,
};

pub const HEIGHT: f32 = 20.0;
const GAP: f32 = 12.0;

/// `help` : pendant que les lettres des raccourcis sont affichées (RG-371). `characters` : leur nombre, avec
/// celui de la sélection (RG-586). Rend vrai si je reviens au zoom de 100 % (RG-688).
pub fn show(
    ui: &mut Ui,
    texts: &Texts,
    keeping: &Keeping,
    name: Option<&str>,
    help: Option<String>,
    characters: String,
    zoom: u16,
) -> bool {
    let mut is_zoom_clicked = false;
    // Sinon, la ligne prend la hauteur d'un bouton, dépasse de la page, et toute la page défile.
    ui.spacing_mut().interact_size.y = HEIGHT;
    ui.horizontal(|ui| {
        match keeping.state() {
            SaveState::Untouched => {}
            SaveState::Saved => {
                let color = theme::success(ui.visuals());
                let text = format!("{} {}", icons::CHECK, texts.saved);
                ui.label(RichText::new(text).color(color));
            }
            SaveState::Saving => {
                ui.weak(&texts.saving);
            }
            SaveState::Waiting { has_failed_backup } => {
                let color = ui.visuals().warn_fg_color;
                let text = if has_failed_backup {
                    &texts.no_backup
                } else {
                    &texts.waiting
                };
                let text = format!("{} {text}", icons::WARNING);
                ui.label(RichText::new(text).color(color));
            }
            SaveState::NotSaved(failure) => {
                let color = ui.visuals().error_fg_color;
                let text = format!("{} {}", icons::X_CIRCLE, texts.not_saved(failure));
                ui.label(RichText::new(text).color(color));
            }
        }
        // RG-587 : liste masquée, le nom de la note ne se lit qu'ici.
        if let Some(name) = name {
            ui.add(Label::new(RichText::new(name).weak().small()).truncate());
        }
        if let Some(help) = help {
            ui.weak(help);
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add(Label::new(RichText::new(characters).weak().small()).selectable(false));
            // RG-688
            if zoom != zoom::PLAIN {
                ui.add_space(GAP);
                let text = RichText::new(format!("{zoom} %")).small();
                let button = ui.add(Button::new(text).frame(false));
                let button = button.on_hover_cursor(CursorIcon::PointingHand);
                is_zoom_clicked = button.on_hover_text(&texts.plain_zoom).clicked();
            }
            // RG-452 : coupé s'il manque de la place, et entier au survol.
            if let Some(saved_at) = keeping.saved_at() {
                ui.add_space(GAP);
                let text = RichText::new(texts.last_saved(saved_at)).weak().small();
                ui.add(Label::new(text).selectable(false).truncate());
            }
        });
    });
    is_zoom_clicked
}
