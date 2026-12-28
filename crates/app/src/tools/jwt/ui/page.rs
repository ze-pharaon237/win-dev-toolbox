//! La page de l'outil : le panneau des pages, la ligne des états, puis les quatre blocs (RG-137,
//! RG-138, RG-165). Elle ne fait que placer les éléments.

use eframe::egui::{Id, Rect, Ui, UiBuilder};

use super::{actions::Action, pages_panel::PageAction};
use crate::{
    tools::jwt::{JwtTool, domain::settings::Sizes, texts::Texts},
    ui::components::splitter::{Direction, Splitter},
};

/// Le plus étroit : le panneau, puis les deux colonnes de blocs.
const PANEL_MINIMUMS: [f32; 2] = [150.0, 570.0];
/// Le plus bas : le token, puis sa signature sur une ligne.
const TOKEN_MINIMUMS: [f32; 2] = [120.0, 100.0];

/// Les séparations à tirer.
pub struct Splitters {
    panel: Splitter,
    columns: Splitter,
    token: Splitter,
    header: Splitter,
}

impl Splitters {
    pub fn new(sizes: &Sizes) -> Self {
        Self {
            panel: Splitter::new(Direction::Columns, 0.2)
                .with_minimums(PANEL_MINIMUMS)
                .with_size(sizes.panel),
            columns: Splitter::new(Direction::Columns, 0.45).with_size(sizes.columns),
            token: Splitter::new(Direction::Rows, 0.7)
                .with_minimums(TOKEN_MINIMUMS)
                .with_size(sizes.token),
            header: Splitter::new(Direction::Rows, 0.32).with_size(sizes.header),
        }
    }
}

impl JwtTool {
    /// RG-138 : les tailles sont retenues une fois la souris relâchée.
    pub(in crate::tools::jwt) fn keep_sizes(&mut self, ui: &Ui) {
        if ui.input(|input| input.pointer.any_down()) {
            return;
        }
        self.settings.sizes = Sizes {
            panel: self.splitters.panel.size(),
            columns: self.splitters.columns.size(),
            token: self.splitters.token.size(),
            header: self.splitters.header.size(),
        };
    }

    pub(in crate::tools::jwt) fn show(
        &mut self,
        ui: &mut Ui,
        texts: &Texts,
        now: i64,
        is_ready: bool,
        actions: &mut Vec<Action>,
        page_actions: &mut Vec<PageAction>,
    ) {
        self.show_news(ui, texts);
        let mut area = ui.available_rect_before_wrap();
        ui.advance_cursor_after_rect(area);
        // RG-120 : sans historique, pas de panneau. RG-137 : masqué, il se rouvre depuis les états.
        if self.settings.has_history && self.settings.is_panel_open {
            let [panel, rest] = self.splitters.panel.show(ui, Id::unique("jwt_panel"), area);
            self.show_pages_panel(ui, panel, texts, now, page_actions);
            area = rest;
        }
        // RG-165 : au-dessus des deux colonnes, sur toute leur largeur.
        let blocks = ui.scope_builder(UiBuilder::new().max_rect(area).id_salt("status"), |ui| {
            self.show_status_bar(ui, texts, now, is_ready, actions, page_actions);
            ui.available_rect_before_wrap()
        });
        if is_ready {
            self.show_blocks(ui, blocks.inner, texts, now, actions);
        }
    }

    fn show_blocks(
        &mut self,
        ui: &mut Ui,
        area: Rect,
        texts: &Texts,
        now: i64,
        actions: &mut Vec<Action>,
    ) {
        let id = Id::unique("jwt_columns");
        let [left, right] = self.splitters.columns.show(ui, id, area);
        // RG-166
        if let Some(height) = self.signature_height {
            self.splitters.token.fit_second(height);
        }
        let id = Id::unique("jwt_left");
        let [token, signature] = self.splitters.token.show(ui, id, left);
        let id = Id::unique("jwt_right");
        let [header, content] = self.splitters.header.show(ui, id, right);
        self.show_token(ui, token, texts, actions);
        self.show_signature(ui, signature, texts, actions);
        self.show_header(ui, header, texts, actions);
        self.show_content(ui, content, texts, now, actions);
    }
}
