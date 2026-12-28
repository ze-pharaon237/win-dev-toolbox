//! La page de l'outil : le token et sa signature à gauche, son JSON à droite. Elle ne fait que placer les blocs.

use eframe::egui::{Id, Ui, UiBuilder};

use super::actions::Action;
use crate::tools::jwt::{JwtTool, texts::Texts};

impl JwtTool {
    pub(in crate::tools::jwt) fn show(
        &mut self,
        ui: &mut Ui,
        texts: &Texts,
        now: i64,
        actions: &mut Vec<Action>,
    ) {
        let area = ui.available_rect_before_wrap();
        ui.advance_cursor_after_rect(area);
        let [left, right] = self.columns.show(ui, Id::unique("jwt_columns"), area);
        let [top, bottom] = self.right_rows.show(ui, Id::unique("jwt_rows"), right);

        ui.scope_builder(UiBuilder::new().max_rect(left).id_salt("left"), |ui| {
            self.show_status_bar(ui, texts, now, actions);
            let rest = ui.available_rect_before_wrap();
            let id = Id::unique("jwt_left_rows");
            let [token, signature] = self.left_rows.show(ui, id, rest);
            self.show_token(ui, token, texts, actions);
            self.show_signature(ui, signature, texts, actions);
        });
        self.show_header(ui, top, texts, actions);
        self.show_content(ui, bottom, texts, now, actions);
    }
}
