//! Le bouton « ? » et sa bulle : toutes les syntaxes comprises pendant la frappe (F-83, RG-401).

use eframe::egui::{
    Button, Grid, Label, Popup, PopupCloseBehavior, RichText, Ui, WidgetInfo, accesskit::Role,
};
use egui_phosphor::regular as icons;

use super::formatting_bar::{LEAST_BUTTON, formatted};
use crate::{
    tools::notepad::{
        domain::{
            markdown::{self, ESCAPE, LINE_STARTS, MARKS},
            style::{Formatting, Style},
        },
        texts::Texts,
    },
    ui::style,
};

const WIDTH: f32 = 430.0;
const ROW_HEIGHT: f32 = 22.0;
const COLUMN_SPACING: f32 = 28.0;

pub fn show(ui: &mut Ui, texts: &Texts) {
    let response = ui.add(Button::new(icons::QUESTION).min_size(LEAST_BUTTON));
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &texts.syntax_help));
    let response = response.on_hover_text(&texts.syntax_help);
    Popup::from_toggle_button_response(&response)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .width(WIDTH)
        .show(|ui| show_syntaxes(ui, texts));
}

fn show_syntaxes(ui: &mut Ui, texts: &Texts) {
    ui.label(RichText::new(&texts.syntax_help).size(style::SECTION_TITLE_SIZE));
    let word = &texts.sample;
    Grid::new("syntaxes")
        .num_columns(3)
        .striped(true)
        // Sinon, chaque ligne a la hauteur d'un bouton, et la bulle dépasse d'une petite fenêtre.
        .min_row_height(ROW_HEIGHT)
        .spacing([COLUMN_SPACING, 6.0])
        .show(ui, |ui| {
            ui.weak(&texts.typed);
            ui.weak(&texts.obtained);
            ui.end_row();
            for (mark, formattings) in MARKS {
                row(ui, texts, &format!("{mark}{word}{mark}"), formattings);
            }
            for (mark, formatting) in LINE_STARTS {
                row(ui, texts, &format!("{mark}{word}"), &[formatting]);
            }
            // RG-394
            let (mark, _) = MARKS[0];
            ui.monospace(format!("{ESCAPE}{mark}{word}{mark}"));
            ui.label(format!("{mark}{word}{mark}"));
            ui.label(&texts.unchanged);
            ui.end_row();
        });
    for text in [&texts.line_start_help, &texts.mark_help, &texts.undo_help] {
        ui.add(Label::new(RichText::new(text).weak()).wrap());
    }
}

fn row(ui: &mut Ui, texts: &Texts, typed: &str, formattings: &[Formatting]) {
    ui.monospace(typed);
    let look = markdown::put_all(formattings, Style::default());
    ui.label(formatted(ui, &texts.sample, look));
    let names = formattings.iter().map(|each| texts.formatting_name(*each));
    ui.label(names.collect::<Vec<_>>().join(" + "));
    ui.end_row();
}
