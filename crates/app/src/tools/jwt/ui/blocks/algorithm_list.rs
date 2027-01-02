//! La liste des algorithmes (RG-80, RG-90, RG-170).

use eframe::egui::{ComboBox, Grid, Ui, WidgetInfo, accesskit::Role};

use crate::ui::components::dropdown;
use crate::{
    tools::jwt::{
        domain::signing::algorithm::{Algorithm, Named},
        texts::Texts,
    },
    ui::components::first_letter,
};

/// La place du plus long nom, pour que rien ne bouge.
const WIDTH: f32 = 84.0;
/// RG-170 : une famille par ligne. Les quatorze choix se voient sans défiler, même à la taille minimale.
const COLUMNS: usize = 3;

/// Rend l'algorithme choisi, s'il change.
pub fn show(ui: &mut Ui, texts: &Texts, current: Named, is_enabled: bool) -> Option<Algorithm> {
    let mut chosen = None;
    let text = match current {
        Named::Known(algorithm) => algorithm.name(),
        Named::Unsupported | Named::Missing => &texts.other_algorithm,
    };
    ui.add_enabled_ui(is_enabled, |ui| {
        let list = ComboBox::from_id_salt("algorithm")
            .selected_text(text)
            .width(WIDTH);
        let response = dropdown::show(ui, list, |ui| {
            let mut shown = Vec::new();
            Grid::new("algorithms").show(ui, |ui| {
                for family in Algorithm::ALL.chunks(COLUMNS) {
                    for algorithm in family {
                        let is_current = current == Named::Known(*algorithm);
                        let choice = ui.selectable_label(is_current, algorithm.name());
                        if choice.clicked() && !is_current {
                            chosen = Some(*algorithm);
                            ui.close();
                        }
                        shown.push((choice, algorithm.name()));
                    }
                    ui.end_row();
                }
            });
            first_letter::follow(ui, &shown);
        });
        let response = response.response;
        response.widget_info(|| WidgetInfo::labeled(Role::ComboBox, is_enabled, &texts.algorithm));
        response.on_hover_text(&texts.algorithm);
    });
    chosen
}
