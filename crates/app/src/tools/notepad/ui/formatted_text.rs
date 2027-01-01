//! La mise en forme de la note, traduite pour egui (RG-329, RG-331). L'aide et les boutons s'en servent
//! aussi.

use eframe::egui::{CornerRadius, FontFamily, FontId, Margin, Stroke, TextFormat, Visuals};

use crate::{
    core::code_colors::CodeToken,
    tools::notepad::{
        domain::text::{
            line_kind::LineKind,
            style::{Highlight, Size, Style, TextColor},
        },
        themes,
    },
    ui::{
        style,
        theme::{self, Color, tool_color},
    },
};

/// La police à largeur fixe paraît plus grande que l'autre, à taille égale.
const CODE_SCALE: f32 = 0.93;
/// Dans un bloc de code.
const CODE_POINTS: f32 = 14.0;
const LINE_WIDTH: f32 = 1.0;

pub fn format(visuals: &Visuals, wanted: Style) -> TextFormat {
    let points = match wanted.size {
        Size::H1 => 24.0,
        Size::H2 => 21.0,
        Size::H3 => 19.0,
        Size::H4 => 17.0,
        Size::Normal => 15.0,
        Size::H5 => 14.0,
        Size::H6 => 13.0,
        Size::Small => 12.0,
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
        format.background = tool_color(visuals, themes::CODE_FILL);
        format.background_stroke = Stroke::new(1.0, tool_color(visuals, themes::CODE_EDGE));
        format.background_corner_radius = CornerRadius::same(4);
        format.background_margin = Margin::symmetric(2, 1);
    }
    if let Some(color) = wanted.highlight {
        format.background = highlight(visuals, color);
    }
    format
}

/// Celle d'une ligne de la note, selon son type.
pub fn line_format(visuals: &Visuals, kind: &LineKind, mut wanted: Style) -> TextFormat {
    if kind.is_code() {
        return code_format(visuals, CodeToken::Plain);
    }
    // RG-589 : seulement à l'écran.
    let is_day = matches!(kind, LineKind::Accordion(accordion) if accordion.date.is_some());
    if is_day && wanted.size == Size::Normal {
        wanted.size = Size::H3;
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
        format.color = tool_color(visuals, themes::BLUE);
    }
    format.underline = Stroke::new(LINE_WIDTH, format.color);
    format
}

/// RG-343
pub fn code_format(visuals: &Visuals, token: CodeToken) -> TextFormat {
    let color = theme::syntax_color(visuals, token);
    let font = FontId::new(CODE_POINTS, FontFamily::Monospace);
    TextFormat::simple(font, color)
}

pub fn text_color(visuals: &Visuals, color: TextColor) -> Color {
    let role = match color {
        TextColor::Red => themes::RED,
        TextColor::Orange => themes::ORANGE,
        TextColor::Green => themes::GREEN,
        TextColor::Blue => themes::BLUE,
        TextColor::Gray => themes::GRAY,
    };
    tool_color(visuals, role)
}

pub fn highlight(visuals: &Visuals, highlight: Highlight) -> Color {
    let role = match highlight {
        Highlight::Yellow => themes::YELLOW_MARK,
        Highlight::Green => themes::GREEN_MARK,
        Highlight::Blue => themes::BLUE_MARK,
        Highlight::Red => themes::RED_MARK,
    };
    tool_color(visuals, role)
}
