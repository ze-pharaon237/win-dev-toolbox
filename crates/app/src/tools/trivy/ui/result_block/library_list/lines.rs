//! Les lignes du détail, mises en page une par une, puis assemblées en un seul texte. C'est ce qui permet
//! d'aligner des colonnes et de sélectionner d'une ligne à l'autre (RG-312, RG-512).

use std::sync::Arc;

use eframe::egui::{
    Galley, Rangef, Rect, Ui,
    emath::GuiRounding as _,
    pos2,
    text::{LayoutJob, TextFormat, TextWrapping},
    vec2,
};

/// Un morceau de ligne, et où il commence.
pub struct Piece {
    pub text: String,
    pub format: TextFormat,
    pub left: f32,
}

/// Une ligne à l'écran.
#[derive(Default)]
pub struct Line {
    pub pieces: Vec<Piece>,
    /// Faux si le texte continue sur la ligne suivante, faute de place.
    pub ends: bool,
    /// Entre elle et la ligne du dessus.
    pub gap: f32,
    /// Sa marge : elle fait partie de la ligne, et se clique avec elle.
    pub above: f32,
    pub below: f32,
}

impl Line {
    /// `left` : 0 pour suivre le morceau d'avant.
    pub fn add(&mut self, text: &str, format: TextFormat, left: f32) {
        self.pieces.push(Piece {
            text: text.to_owned(),
            format,
            left,
        });
    }

    pub fn text(&self) -> String {
        let pieces = self.pieces.iter().map(|piece| &*piece.text);
        pieces.chain(self.ends.then_some("\n")).collect()
    }
}

/// egui retient ses mises en page d'une image à l'autre.
fn lay_out(ui: &Ui, job: LayoutJob) -> Arc<Galley> {
    ui.fonts_mut(|fonts| fonts.layout_job(job))
}

pub fn width(ui: &Ui, text: &str, format: &TextFormat) -> f32 {
    let job = LayoutJob::single_section(text.to_owned(), format.clone());
    lay_out(ui, job).size().x
}

/// Le texte de chaque ligne une fois coupé à cette largeur, et s'il finit par un retour à la ligne.
pub fn wrapped(ui: &Ui, text: &str, format: &TextFormat, width: f32) -> Vec<(String, bool)> {
    let job = LayoutJob {
        wrap: TextWrapping::wrap_at_width(width),
        ..LayoutJob::single_section(text.to_owned(), format.clone())
    };
    let galley = lay_out(ui, job);
    let mut letters = text.chars();
    let lines = galley.rows.iter().map(|row| {
        let count = row.char_count_excluding_newline().0;
        let line = letters.by_ref().take(count).collect();
        if row.ends_with_newline {
            letters.next();
        }
        (line, row.ends_with_newline)
    });
    lines.collect()
}

/// Un seul texte, et la hauteur de chaque ligne depuis son début.
pub fn assemble(ui: &Ui, lines: &[Line]) -> (String, Arc<Galley>, Vec<Rangef>) {
    let scale = ui.ctx().pixels_per_point();
    let alone: Vec<_> = lines.iter().map(|line| lay_out_line(ui, line)).collect();
    let text: String = lines.iter().map(Line::text).collect();
    let whole = LayoutJob::single_section(text.clone(), TextFormat::default());
    let mut galley = Galley::concat(Arc::new(whole), &alone, scale);
    let mut heights = Vec::with_capacity(lines.len());
    let mut top = 0.0;
    let mut size = vec2(0.0, 0.0);
    let mut bounds = Rect::NOTHING;
    for (placed, line) in galley.rows.iter_mut().zip(lines) {
        // Sur un pixel entier : sinon, le texte serait flou.
        let above = line.above.round_to_pixels(scale);
        let row = Arc::make_mut(&mut placed.row);
        row.size.y += above + line.below;
        for glyph in &mut row.glyphs {
            glyph.pos.y += above;
        }
        for vertex in &mut row.visuals.mesh.vertices {
            vertex.pos.y += above;
        }
        row.visuals.mesh_bounds = row.visuals.mesh_bounds.translate(vec2(0.0, above));
        placed.pos = pos2(0.0, (top + line.gap).round_to_pixels(scale));
        placed.ends_with_newline = line.ends;
        let area = placed.rect();
        bounds |= placed.visuals.mesh_bounds.translate(placed.pos.to_vec2());
        size = size.max(area.max.to_vec2());
        heights.push(area.y_range());
        top = area.bottom();
    }
    galley.rect = Rect::from_min_size(pos2(0.0, 0.0), size);
    galley.mesh_bounds = bounds;
    (text, Arc::new(galley), heights)
}

fn lay_out_line(ui: &Ui, line: &Line) -> Arc<Galley> {
    let mut job = LayoutJob::default();
    let mut right = 0.0_f32;
    for piece in &line.pieces {
        let space = (piece.left - right).max(0.0);
        job.append(&piece.text, space, piece.format.clone());
        right += space + width(ui, &piece.text, &piece.format);
    }
    lay_out(ui, job)
}
