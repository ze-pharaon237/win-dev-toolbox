//! La page « Mettre en forme pendant la saisie » de l'aide : toutes les syntaxes comprises (F-83, RG-401).

use eframe::egui::{Grid, Label, RichText, Ui, text::LayoutJob};
use egui_phosphor::regular as icons;

use crate::tools::notepad::{
    domain::{
        markdown::{self, ESCAPE, LINE_KINDS, LINE_STARTS, LINK, MARKS, UNDERLINE},
        text::{
            line_kind::LineKind,
            style::{Formatting, Style},
        },
    },
    texts::Texts,
    ui::{formatted_text, formatting_bar::formatted},
};

pub const ROW_HEIGHT: f32 = 20.0;
pub const COLUMN_SPACING: f32 = 28.0;

pub fn show(ui: &mut Ui, texts: &Texts) {
    let word = &texts.sample;
    Grid::new("syntaxes")
        .num_columns(3)
        .striped(true)
        // Sinon, chaque ligne a la hauteur d'un bouton, et la bulle dépasse d'une petite fenêtre.
        .min_row_height(ROW_HEIGHT)
        .spacing([COLUMN_SPACING, 2.0])
        .show(ui, |ui| {
            ui.weak(&texts.typed);
            ui.weak(&texts.obtained);
            ui.end_row();
            for (mark, formattings) in MARKS {
                row(ui, texts, &format!("{mark}{word}{mark}"), formattings);
            }
            let [open, close] = UNDERLINE;
            let typed = format!("{open}{word}{close}");
            row(ui, texts, &typed, &[Formatting::Underline]);
            for (mark, formatting) in LINE_STARTS {
                row(ui, texts, &format!("{mark}{word}"), &[formatting]);
            }
            // RG-336
            for (mark, kind) in &LINE_KINDS {
                let is_block = kind.is_code();
                ui.monospace(if is_block {
                    (*mark).to_owned()
                } else {
                    format!("{mark}{word}")
                });
                ui.label(format!("{} {word}", icon(kind)));
                ui.label(texts.kind_name(kind));
                ui.end_row();
            }
            // RG-390
            let link = LINK
                .replace("{text}", word)
                .replace("{address}", "https://…");
            ui.monospace(link);
            let look = formatted_text::link_format(ui.visuals(), &LineKind::Text, Style::default());
            ui.label(LayoutJob::single_section(word.clone(), look));
            ui.label(&texts.link);
            ui.end_row();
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

/// Ce que la ligne montrera devant son texte.
fn icon(kind: &LineKind) -> &'static str {
    match kind {
        LineKind::Task { .. } => icons::SQUARE,
        LineKind::Bullet => icons::DOT_OUTLINE,
        LineKind::Quote => icons::QUOTES,
        LineKind::Accordion(_) => icons::CARET_DOWN,
        LineKind::Text | LineKind::Code(_) => icons::BRACKETS_CURLY,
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
