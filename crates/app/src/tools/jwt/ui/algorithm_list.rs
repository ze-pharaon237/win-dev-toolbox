//! La liste des algorithmes (RG-80, RG-90).

use eframe::egui::{ComboBox, Ui, WidgetInfo, accesskit::Role};

use crate::tools::jwt::{
    domain::algorithm::{Algorithm, Named},
    texts::Texts,
};

/// La place du plus long nom, pour que rien ne bouge.
const WIDTH: f32 = 84.0;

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
        let response = list.show_ui(ui, |ui| {
            for algorithm in Algorithm::ALL {
                let is_current = current == Named::Known(algorithm);
                if ui.selectable_label(is_current, algorithm.name()).clicked() && !is_current {
                    chosen = Some(algorithm);
                }
            }
        });
        let response = response.response;
        response.widget_info(|| WidgetInfo::labeled(Role::ComboBox, is_enabled, &texts.algorithm));
        response.on_hover_text(&texts.algorithm);
    });
    chosen
}
