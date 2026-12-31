//! La page de l'outil : le panneau des pages, la ligne des états, puis les quatre blocs (RG-137,
//! RG-138, RG-165). Elle ne fait que placer les éléments.

use eframe::egui::{Id, Key, Modifiers, Popup, Rect, Ui, UiBuilder};

use super::{actions::Action, pages::pages_panel::PageAction};
use crate::{
    tools::jwt::{JwtTool, domain::settings::Sizes, texts::Texts},
    ui::components::splitter::{Direction, Splitter},
};

/// Le plus étroit : le panneau, puis les deux colonnes de blocs.
const PANEL_MINIMUMS: [f32; 2] = [150.0, 570.0];
/// Le plus bas : l'en-tête, puis la signature sur une ligne.
const HEADER_MINIMUMS: [f32; 2] = [120.0, 130.0];
/// Entre le token et les colonnes : l'épaisseur d'une séparation.
const GAP: f32 = 10.0;
/// RG-502 : le token avant sa première mesure.
const TOKEN_HEIGHT: f32 = 80.0;

/// Les séparations à tirer.
pub struct Splitters {
    panel: Splitter,
    content: Splitter,
    signature: Splitter,
}

impl Splitters {
    pub fn new(sizes: &Sizes) -> Self {
        Self {
            panel: Splitter::new(Direction::Columns, 0.2)
                .with_minimums(PANEL_MINIMUMS)
                .with_size(sizes.panel),
            // RG-503 : le contenu a la plus grande colonne.
            content: Splitter::new(Direction::Columns, 0.6).with_size(sizes.content),
            signature: Splitter::new(Direction::Rows, 0.7)
                .with_minimums(HEADER_MINIMUMS)
                .with_size(sizes.signature),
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
            content: self.splitters.content.size(),
            signature: self.splitters.signature.size(),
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
        // RG-544 : `Échap` ferme d'abord un menu ouvert.
        if self.is_token_enlarged
            && !Popup::is_any_open(ui.ctx())
            && ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape))
        {
            self.is_token_enlarged = false;
        }
        if self.is_token_enlarged {
            self.show_token(ui, area, texts, actions);
            return;
        }
        // RG-502 : les deux colonnes gardent leur hauteur minimale.
        let room = area.height() - GAP - HEADER_MINIMUMS.iter().sum::<f32>() - GAP;
        let height = self.token_height.unwrap_or(TOKEN_HEIGHT).min(room);
        let (token, rest) = area.split_top_bottom_at_y(area.top() + height.round());
        let columns = rest.with_min_y(rest.top() + GAP);
        let id = Id::unique("jwt_columns");
        let [content, right] = self.splitters.content.show(ui, id, columns);
        // RG-166, RG-503
        if let Some(height) = self.signature_height {
            self.splitters.signature.fit_second(height);
        }
        let id = Id::unique("jwt_right");
        let [header, signature] = self.splitters.signature.show(ui, id, right);
        // RG-543 : la touche Tab suit cet ordre.
        self.show_token(ui, token, texts, actions);
        self.show_content(ui, content, texts, now, actions);
        self.show_header(ui, header, texts, actions);
        self.show_signature(ui, signature, texts, actions);
    }
}
