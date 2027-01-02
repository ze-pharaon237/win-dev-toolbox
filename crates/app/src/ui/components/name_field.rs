//! Le champ qui remplace un nom pendant qu'on le change (RG-169, RG-352).

use crate::ui::components::line_field;
use eframe::egui::{Key, TextEdit, Ui, Vec2, WidgetInfo, accesskit::Role};

const MAX_NAME: usize = 60;

/// Un nom en cours de saisie.
pub struct NameField {
    name: String,
    /// Le champ a reçu le clavier.
    has_started: bool,
}

/// Comment la saisie s'est terminée.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NameEnd {
    Renamed(String),
    /// Échap, ou un nom vide.
    Cancelled,
}

impl NameField {
    pub fn new(name: String) -> Self {
        Self {
            name,
            has_started: false,
        }
    }

    /// Entrée ou un clic ailleurs valide, Échap abandonne. Un nom vide ne change rien.
    pub fn show(&mut self, ui: &mut Ui, label: &str, width: f32, padding: Vec2) -> Option<NameEnd> {
        let field = TextEdit::singleline(&mut self.name)
            .char_limit(MAX_NAME)
            .desired_width(width)
            .margin(padding);
        let response = line_field::add(ui, field);
        response.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, label));
        if !self.has_started {
            self.has_started = true;
            response.request_focus();
            return None;
        }
        response.lost_focus().then(|| {
            let name = self.name.trim();
            let is_abandoned = ui.input(|input| input.key_pressed(Key::Escape));
            if is_abandoned || name.is_empty() {
                NameEnd::Cancelled
            } else {
                NameEnd::Renamed(name.to_owned())
            }
        })
    }
}
