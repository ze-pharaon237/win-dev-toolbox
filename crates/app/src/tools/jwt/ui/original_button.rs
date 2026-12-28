//! La ligne au-dessus du token : le bouton « Original » (RG-104, RG-157). La liste des anciens tokens
//! s'y ajoutera à la livraison 3.

use eframe::egui::{Button, Ui};
use egui_phosphor::regular as icons;

use crate::tools::jwt::{JwtTool, texts::Texts};

impl JwtTool {
    pub(super) fn show_original_button(&self, ui: &mut Ui, texts: &Texts, is_clicked: &mut bool) {
        ui.horizontal(|ui| {
            let text = format!("{} {}", icons::ARROW_COUNTER_CLOCKWISE, texts.original);
            let button = Button::new(text).small();
            let response = ui.add_enabled(self.can_restore_original(), button);
            *is_clicked = response.on_hover_text(&texts.original_help).clicked();
        });
    }
}
