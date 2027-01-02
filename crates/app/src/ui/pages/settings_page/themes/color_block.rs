//! Un bloc de couleurs à choisir, dans Apparence ou dans la rubrique d'un outil (RG-602 à RG-607).

use eframe::egui::{CursorIcon, TextEdit, Ui, WidgetInfo, accesskit::Role as WidgetRole};

use super::{ThemeEditing, color_history};
use crate::ui::components::line_field;
use crate::{
    core::{
        i18n::{ColorText, ColorTexts, Language},
        theme_contrast,
        themes::{self, Rgb, Role, Rubric},
    },
    ui::components::{
        messages::message,
        settings::{setting_block, setting_row::row},
    },
};

const CODE_WIDTH: f32 = 76.0;

pub struct ColorBlock<'a> {
    /// Le thème à changer.
    pub id: &'a str,
    pub title: &'a str,
    /// Les couleurs à montrer, dans l'ordre du thème.
    pub texts: &'a ColorTexts,
    /// Une seule partie du thème.
    pub section: Option<&'a str>,
    /// Toutes les couleurs, pour citer un fond par son nom (RG-607).
    pub rubrics: &'a [Rubric<'a>],
    pub language: Language,
}

impl ColorBlock<'_> {
    pub fn show(&self, ui: &mut Ui, editing: &mut ThemeEditing) {
        let Some(theme) = editing.themes.get(self.id) else {
            return;
        };
        let colors = theme.colors.clone();
        setting_block::show(ui, self.title, |ui| {
            for (role, rgb) in &colors {
                if self.section.is_some_and(|section| section != role.section) {
                    continue;
                }
                let Some(text) = self.texts.of(*role) else {
                    continue;
                };
                row(ui, &text.name, &text.help, |ui| {
                    ui.push_id((role.section, role.key), |ui| {
                        self.show_color(ui, editing, text, *role, *rgb);
                    });
                });
                self.show_warning(ui, &colors, *role);
            }
        });
        // RG-605 : une couleur est choisie quand la souris est relâchée.
        if !ui.input(|input| input.pointer.any_down()) {
            editing.keep();
        }
    }

    /// RG-607 : sous la ligne, sans rien empêcher.
    fn show_warning(&self, ui: &mut Ui, colors: &[(Role, Rgb)], role: Role) {
        let backgrounds = theme_contrast::hard_to_read_on(colors, role);
        let names = backgrounds.iter().filter_map(|background| {
            let mut found = self
                .rubrics
                .iter()
                .filter_map(|it| it.colors.of(*background));
            found.next().map(|text| &*text.name)
        });
        let names: Vec<&str> = names.collect();
        if !names.is_empty() {
            let text = &self.language.texts().themes.hard_to_read;
            message::warning(ui, &text.replace("{backgrounds}", &names.join(", ")));
        }
    }

    /// De droite à gauche : l'historique, le carré, puis le code.
    fn show_color(
        &self,
        ui: &mut Ui,
        editing: &mut ThemeEditing,
        text: &ColorText,
        role: Role,
        rgb: Rgb,
    ) {
        let texts = &self.language.texts().themes;
        let history = editing.themes.history(self.id, role);
        if let Some(old) = color_history::show(ui, history, rgb, &text.name, texts) {
            editing.preview(self.id, role, old);
        }
        let mut picked = rgb;
        let sample = ui.color_edit_button_srgb(&mut picked);
        let sample = sample.on_hover_cursor(CursorIcon::PointingHand);
        if sample.changed() && picked != rgb {
            editing.preview(self.id, role, picked);
        }

        let typed = editing.typed.take_if(|(typed, _)| *typed == role);
        let is_typing = typed.is_some();
        let mut code = typed.map_or_else(|| themes::to_hex(rgb), |(_, code)| code);
        let field = TextEdit::singleline(&mut code)
            .char_limit(7)
            .desired_width(CODE_WIDTH);
        let response = line_field::add(ui, field);
        response.widget_info(|| WidgetInfo::labeled(WidgetRole::TextInput, true, &text.name));
        if response.has_focus() {
            editing.typed = Some((role, code));
        } else if response.lost_focus()
            && is_typing
            && let Some(typed) = themes::from_hex(code.trim())
            && typed != rgb
        {
            editing.preview(self.id, role, typed);
        }
    }
}
