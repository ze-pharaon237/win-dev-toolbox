//! Un texte de la liste, où ce qui est cherché est surligné (RG-659).

use std::ops::Range;

use eframe::egui::{
    FontId, Ui,
    text::{LayoutJob, TextFormat},
};

use crate::{
    tools::trivy::{domain::text_search, themes},
    ui::theme::{self, Color},
};

/// Ajoute un morceau. `start` : sa place dans le texte entier, où `found` a été cherché.
pub fn append(
    ui: &Ui,
    job: &mut LayoutJob,
    text: &str,
    (font, color): (FontId, Color),
    (start, found): (usize, &[Range<usize>]),
) {
    for (piece, is_found) in text_search::cut(text, start, found) {
        let mut format = TextFormat::simple(font.clone(), color);
        if is_found {
            format.background = theme::tool_color(ui.visuals(), themes::FOUND);
        }
        job.append(&piece, 0.0, format);
    }
}

/// Un texte d'une seule couleur, coupé par son élément s'il dépasse.
pub fn job(ui: &Ui, text: &str, font: FontId, color: Color, found: &[Range<usize>]) -> LayoutJob {
    let mut job = LayoutJob::default();
    append(ui, &mut job, text, (font, color), (0, found));
    job
}
