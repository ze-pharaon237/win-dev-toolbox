//! Ce qui est dessiné autour du texte du détail : les cartes, les pastilles, les points et les triangles
//! (RG-512 à RG-514). Rien de tout cela n'est copié avec lui.

use eframe::egui::{
    Align2, CornerRadius, FontId, Rangef, Rect, Shape, Stroke, StrokeKind, TextStyle, Ui, Vec2,
    epaint::RectShape, pos2,
};
use egui_phosphor::regular as icons;

use super::content::{Content, Kind, PILL_LEFT, PILL_WIDTH};
use crate::{
    tools::trivy::{themes, ui::severity_color},
    ui::{style, theme},
};

const CARET_LEFT: f32 = 12.0;
const DOT_CENTER: f32 = 38.0;
const DOT_RADIUS: f32 = 4.0;
const PILL_HEIGHT: f32 = 22.0;
const PILL_RADIUS: u8 = 5;

/// Derrière le texte. `hovered` : la partie sous la souris, si elle se clique.
pub fn behind(
    ui: &Ui,
    content: &Content,
    origin: Vec2,
    width: f32,
    hovered: Option<usize>,
) -> Shape {
    let visuals = ui.visuals();
    let visible = ui.clip_rect().y_range();
    let area = |height: Rangef| {
        let area = Rect::from_x_y_ranges(0.0..=width, height).translate(origin);
        area.y_range().intersects(visible).then_some(area)
    };
    let mut shapes = Vec::new();
    let mut card = |first: usize, last: usize| {
        let Some(whole) = area(content.span(first, last)) else {
            return;
        };
        let radius = CornerRadius::same(style::CARD_RADIUS);
        let fill = visuals.window_fill;
        shapes.push(Shape::rect_filled(whole, radius, fill));
        for index in first..=last {
            let Some(line) = area(content.span(index, index)) else {
                continue;
            };
            if hovered == Some(index) {
                let mut radius = radius;
                if index != first {
                    (radius.nw, radius.ne) = (0, 0);
                }
                if index != last {
                    (radius.sw, radius.se) = (0, 0);
                }
                let color = visuals.faint_bg_color;
                shapes.push(Shape::rect_filled(line, radius, color));
            }
            if matches!(content.blocks[index].kind, Kind::Vulnerability { .. }) {
                let ends = [line.left_top(), line.right_top()];
                shapes.push(Shape::line_segment(ends, visuals.window_stroke));
            }
        }
        shapes.push(Shape::Rect(RectShape::stroke(
            whole,
            radius,
            visuals.window_stroke,
            StrokeKind::Inside,
        )));
    };
    let mut first = 0;
    for (index, block) in content.blocks.iter().enumerate().skip(1) {
        if matches!(block.kind, Kind::Library { .. }) {
            card(first, index - 1);
            first = index;
        }
    }
    if !content.blocks.is_empty() {
        card(first, content.blocks.len() - 1);
    }

    let pill = |line: Rangef, x: Rangef| {
        let middle = area(line)?.center().y;
        let half = PILL_HEIGHT / 2.0;
        let x = Rangef::new(x.min + origin.x, x.max + origin.x);
        Some(Rect::from_x_y_ranges(x, middle - half..=middle + half))
    };
    for (index, block) in content.blocks.iter().enumerate() {
        let Kind::Library { worst, .. } = block.kind else {
            continue;
        };
        let x = Rangef::new(PILL_LEFT, PILL_LEFT + PILL_WIDTH);
        if let Some(pill) = pill(content.first_line(index), x) {
            let stroke = Stroke::new(1.0, severity_color::mark(ui, worst));
            let pill = RectShape::stroke(pill, PILL_RADIUS, stroke, StrokeKind::Inside);
            shapes.push(Shape::Rect(pill));
        }
        // Un nom sur plusieurs lignes : la version est sur la dernière.
        let badge = block.badge;
        if let Some(badge) = badge.and_then(|x| pill(content.last_line(index), x)) {
            let fill = theme::tool_color(visuals, themes::FIXED_FILL);
            shapes.push(Shape::rect_filled(badge, PILL_RADIUS, fill));
        }
    }
    Shape::Vec(shapes)
}

/// Les triangles (RG-314) et les points (RG-513).
pub fn show_marks(ui: &Ui, content: &Content, origin: Vec2) {
    let visible = ui.clip_rect().y_range();
    let font = FontId::proportional(ui.text_style_height(&TextStyle::Small));
    let painter = ui.painter();
    for (index, block) in content.blocks.iter().enumerate() {
        let line = content.first_line(index);
        let line = Rangef::new(line.min + origin.y, line.max + origin.y);
        if !line.intersects(visible) {
            continue;
        }
        let is_open = match block.kind {
            Kind::Library { is_folded, .. } => !is_folded,
            Kind::Vulnerability {
                severity,
                is_opened,
                ..
            } => {
                let dot = pos2(origin.x + DOT_CENTER, line.center());
                let color = severity_color::mark(ui, severity);
                painter.circle_filled(dot, DOT_RADIUS, color);
                is_opened
            }
            Kind::Details => continue,
        };
        let icon = if is_open {
            icons::CARET_DOWN
        } else {
            icons::CARET_RIGHT
        };
        let place = pos2(origin.x + CARET_LEFT, line.center());
        let color = ui.visuals().weak_text_color();
        painter.text(place, Align2::LEFT_CENTER, icon, font.clone(), color);
    }
}
