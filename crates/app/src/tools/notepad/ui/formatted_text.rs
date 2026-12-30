//! La mise en forme de la note, traduite pour egui (RG-329, RG-331). L'aide et les boutons s'en servent
//! aussi.

use eframe::egui::{CornerRadius, FontFamily, FontId, Margin, Stroke, TextFormat, Visuals};

use crate::{
    tools::notepad::domain::{
        code_colors::CodeToken,
        line_kind::LineKind,
        style::{Highlight, Size, Style, TextColor},
    },
    ui::{
        style,
        theme::{self, Color},
    },
};

/// La police à largeur fixe paraît plus grande que l'autre, à taille égale.
const CODE_SCALE: f32 = 0.93;
/// Dans un bloc de code.
const CODE_POINTS: f32 = 14.0;
const LINE_WIDTH: f32 = 1.0;

pub fn format(visuals: &Visuals, wanted: Style) -> TextFormat {
    let points = match wanted.size {
        Size::Small => 12.0,
        Size::Normal => 15.0,
        Size::Large => 18.0,
        Size::Title => 22.0,
    };
    // Du code en gras reste dans sa police : egui n'en a pas de version grasse.
    let font = if wanted.code {
        FontId::new(points * CODE_SCALE, FontFamily::Monospace)
    } else if wanted.bold {
        FontId::new(points, style::bold())
    } else {
        FontId::new(points, FontFamily::Proportional)
    };
    let color = wanted
        .color
        .map_or(visuals.text_color(), |color| text_color(visuals, color));
    let line = |is_drawn: bool| match is_drawn {
        true => Stroke::new(LINE_WIDTH, color),
        false => Stroke::NONE,
    };
    let mut format = TextFormat::simple(font, color);
    format.italics = wanted.italic;
    format.underline = line(wanted.underline);
    format.strikethrough = line(wanted.strike);
    if wanted.code {
        // Un cadre, comme une étiquette : la police seule ne se remarque pas assez.
        let code = theme::code(visuals);
        format.background = code.fill;
        format.background_stroke = Stroke::new(1.0, code.edge);
        format.background_corner_radius = CornerRadius::same(4);
        format.background_margin = Margin::symmetric(2, 1);
    }
    if let Some(color) = wanted.highlight {
        format.background = highlight(visuals, color);
    }
    format
}

/// Celle d'une ligne de la note, selon son type.
pub fn line_format(visuals: &Visuals, kind: &LineKind, wanted: Style) -> TextFormat {
    if kind.is_code() {
        return code_format(visuals, CodeToken::Plain);
    }
    let mut format = format(visuals, wanted);
    if *kind == LineKind::Quote && wanted.color.is_none() {
        format.color = visuals.weak_text_color();
    }
    // RG-339 : seulement à l'écran, pour retrouver la mise en forme en décochant.
    if *kind == (LineKind::Task { is_done: true }) {
        format.color = visuals.weak_text_color();
        format.strikethrough = Stroke::new(LINE_WIDTH, format.color);
    }
    format
}

/// RG-348 : bleu et souligné. Une couleur choisie par moi, ou une tâche faite, garde la sienne.
pub fn link_format(visuals: &Visuals, kind: &LineKind, wanted: Style) -> TextFormat {
    let mut format = line_format(visuals, kind, wanted);
    if wanted.color.is_none() && *kind != (LineKind::Task { is_done: true }) {
        format.color = theme::text_colors(visuals).blue;
    }
    format.underline = Stroke::new(LINE_WIDTH, format.color);
    format
}

/// RG-343
pub fn code_format(visuals: &Visuals, token: CodeToken) -> TextFormat {
    let colors = theme::syntax(visuals);
    let color = match token {
        CodeToken::Plain => visuals.text_color(),
        CodeToken::Keyword => colors.keyword,
        CodeToken::Text => colors.text,
        CodeToken::Number => colors.number,
        CodeToken::Comment => colors.comment,
        CodeToken::Key => colors.key,
        CodeToken::Function => colors.function,
        CodeToken::Type => colors.kind,
    };
    let font = FontId::new(CODE_POINTS, FontFamily::Monospace);
    TextFormat::simple(font, color)
}

pub fn text_color(visuals: &Visuals, color: TextColor) -> Color {
    let colors = theme::text_colors(visuals);
    match color {
        TextColor::Red => colors.red,
        TextColor::Orange => colors.orange,
        TextColor::Green => colors.green,
        TextColor::Blue => colors.blue,
        TextColor::Gray => colors.gray,
    }
}

pub fn highlight(visuals: &Visuals, highlight: Highlight) -> Color {
    let colors = theme::highlights(visuals);
    match highlight {
        Highlight::Yellow => colors.yellow,
        Highlight::Green => colors.green,
        Highlight::Blue => colors.blue,
        Highlight::Red => colors.red,
    }
}
