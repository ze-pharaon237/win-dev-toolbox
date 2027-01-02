//! Un tableau de réglages, dans une carte : le nom des colonnes une seule fois, puis une ligne par élément
//! (RG-746). La première colonne prend la place que les autres laissent.

use eframe::egui::{
    Align, Layout, Rect, Sense, TextWrapMode, Ui, UiBuilder, WidgetText, pos2, vec2,
};

use super::{setting_block, setting_card};

const HEADER_HEIGHT: f32 = 22.0;
const ROW_HEIGHT: f32 = 36.0;
/// La place minimale d'une colonne, et ce qui sépare deux noms.
const LEAST_WIDTH: f32 = 70.0;
const GAP: f32 = 16.0;

pub struct SettingTable {
    widths: Vec<f32>,
}

impl SettingTable {
    /// Écrit le nom des colonnes. Chacune, sauf la première, vient avec la largeur que demande son contenu.
    pub fn start(ui: &mut Ui, first: &str, columns: &[(&str, f32)]) -> Self {
        let width = |ui: &Ui, title: &str| {
            let text = WidgetText::from(setting_block::small_text(title));
            let no_wrap = Some(TextWrapMode::Extend);
            let style = eframe::egui::TextStyle::Body;
            text.into_galley(ui, no_wrap, f32::INFINITY, style).size().x
        };
        let widths = columns.iter().map(|(title, least)| {
            let wanted = width(ui, title).max(*least) + GAP;
            wanted.max(LEAST_WIDTH).ceil()
        });
        let table = Self {
            widths: widths.collect(),
        };
        table.show_cells(
            ui,
            HEADER_HEIGHT,
            |ui| setting_block::small_title(ui, first),
            |ui, column| {
                let Some((title, _)) = columns.get(column) else {
                    return;
                };
                ui.add_space((ui.available_width() - width(ui, title)) / 2.0);
                setting_block::small_title(ui, title);
            },
        );
        table
    }

    /// Une ligne. `cell` reçoit la place de la colonne, comptée à partir de zéro après la première.
    pub fn row(&self, ui: &mut Ui, name: impl FnOnce(&mut Ui), cell: impl FnMut(&mut Ui, usize)) {
        setting_card::separate(ui);
        self.show_cells(ui, ROW_HEIGHT, name, cell);
    }

    fn show_cells(
        &self,
        ui: &mut Ui,
        height: f32,
        first: impl FnOnce(&mut Ui),
        mut cell: impl FnMut(&mut Ui, usize),
    ) {
        let size = vec2(ui.available_width(), height);
        let (area, _) = ui.allocate_exact_size(size, Sense::hover());
        let inside = |place: Rect| {
            let layout = Layout::left_to_right(Align::Center);
            UiBuilder::new().max_rect(place).layout(layout)
        };
        // De gauche à droite : c'est aussi l'ordre de la touche Tab.
        let mut left = area.right() - self.widths.iter().sum::<f32>();
        let place = Rect::from_min_max(area.min, pos2(left - GAP, area.bottom()));
        first(&mut ui.new_child(inside(place)));
        for (column, width) in self.widths.iter().enumerate() {
            let place = Rect::from_min_size(pos2(left, area.top()), vec2(*width, height));
            cell(&mut ui.new_child(inside(place)), column);
            left += width;
        }
    }
}
