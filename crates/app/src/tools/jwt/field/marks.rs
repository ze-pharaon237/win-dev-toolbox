//! Ce qui est dessiné autour du texte sans en faire partie : numéros de ligne (RG-155), dates (RG-73)
//! et icônes d'erreur (RG-128).

use eframe::egui::{Align2, Margin, Pos2, Rect, Sense, TextStyle, Ui, pos2, vec2};
use egui_phosphor::regular as icons;

use super::{Options, RADIUS, TextField};
use crate::tools::jwt::dates::DateValue;

const BUBBLE_GAP: f32 = 12.0;
const BUBBLE_PADDING: f32 = 6.0;
/// RG-128 : la place de l'icône devant une ligne, dans un champ qui a des dates.
const ICON_WIDTH: f32 = 18.0;
/// RG-155 : entre un numéro de ligne et le texte.
const NUMBER_GAP: f32 = 10.0;
/// La place de deux chiffres au moins : le texte ne se décale pas à la dixième ligne.
const MIN_DIGITS: usize = 2;

impl TextField {
    /// La place à gauche du texte : l'icône, puis le numéro de ligne.
    pub(super) fn gutter(&self, ui: &Ui, options: &Options<'_>) -> Margin {
        let mut width = 0.0;
        if options.has_icons {
            width += ICON_WIDTH;
        }
        if options.has_numbers {
            let digits = (self.line_breaks + 1).to_string().len().max(MIN_DIGITS);
            let font = TextStyle::Monospace.resolve(ui.style());
            let digit = ui.fonts_mut(|fonts| fonts.glyph_width(&font, '0'));
            width += digits as f32 * digit + NUMBER_GAP;
        }
        Margin {
            left: width.ceil() as i8,
            ..Margin::ZERO
        }
    }
}

pub fn count_breaks(text: &str) -> usize {
    text.bytes().filter(|byte| *byte == b'\n').count()
}

/// RG-155 : `row` est la première rangée de la ligne. Une ligne trop longue, coupée à l'écran, n'a
/// qu'un numéro.
pub fn show_number(ui: &Ui, visible: Rect, row: Rect, number: usize) {
    let font = TextStyle::Monospace.resolve(ui.style());
    let at = pos2(row.left() - NUMBER_GAP, row.center().y);
    let color = ui.visuals().weak_text_color();
    let painter = ui.painter().with_clip_rect(visible);
    painter.text(at, Align2::RIGHT_CENTER, number, font, color);
}

/// RG-73, RG-128 : ce qui s'ajoute à une ligne qui a une date. C'est dessiné par-dessus, jamais dans
/// le texte.
pub struct Bubble {
    /// La date lisible, au bout de la ligne.
    pub text: Option<String>,
    /// Ce qui ne va pas, au survol d'une icône devant la ligne.
    pub problem: Option<String>,
    /// Début et fin de sa ligne, en octets.
    pub line_start: usize,
    pub line_end: usize,
}

/// Une bulle par ligne qui a une date. Pendant la frappe, une date qui n'est plus sur sa ligne n'en a
/// pas, jusqu'à la lecture suivante.
pub fn bubbles<'a>(text: &'a str, options: &'a Options<'_>) -> impl Iterator<Item = Bubble> + 'a {
    let dates = options.dates;
    let last = dates.iter().map(|mark| mark.line).max().unwrap_or(0);
    let mut start = 0;
    text.split('\n')
        .take(last)
        .enumerate()
        .filter_map(move |(index, line)| {
            let line_start = start;
            let line_end = start + line.trim_end_matches('\r').len();
            start += line.len() + 1;
            let here: Vec<_> = dates
                .iter()
                .filter(|mark| mark.line == index + 1 && line.contains(&mark.written))
                .collect();
            let describe = |are_valid: bool| {
                let texts: Vec<_> = here
                    .iter()
                    .filter(|mark| matches!(mark.value, DateValue::At(_)) == are_valid)
                    .map(|mark| {
                        let date = (options.describe_date)(mark.value);
                        // Sur une même ligne, le nom dit de quelle date il s'agit.
                        if here.len() > 1 {
                            format!("{} : {date}", mark.name)
                        } else {
                            date
                        }
                    })
                    .collect();
                (!texts.is_empty()).then(|| texts.join(" · "))
            };
            (!here.is_empty()).then(|| Bubble {
                text: describe(true),
                problem: describe(false),
                line_start,
                line_end,
            })
        })
}

impl Bubble {
    /// RG-128 : `start` est le début de la ligne à l'écran, après la place `gutter`.
    pub fn show_problem(&self, ui: &Ui, visible: Rect, start: Rect, gutter: Margin) {
        let Some(problem) = &self.problem else {
            return;
        };
        let at = pos2(start.left() - gutter.leftf(), start.center().y);
        let font = TextStyle::Body.resolve(ui.style());
        let color = ui.visuals().error_fg_color;
        let painter = ui.painter().with_clip_rect(visible);
        painter.text(at, Align2::LEFT_CENTER, icons::X_CIRCLE, font, color);
        self.show_on_hover(ui, visible, start, "problem", problem);
    }

    /// RG-73 : `end` est la fin de la ligne à l'écran.
    pub fn show(&self, ui: &Ui, visible: Rect, end: Rect) {
        let Some(text) = &self.text else {
            return;
        };
        let visuals = ui.visuals();
        let color = visuals.weak_text_color();
        let font = TextStyle::Small.resolve(ui.style());
        let painter = ui.painter().with_clip_rect(visible);
        let galley = painter.layout_no_wrap(text.clone(), font.clone(), color);
        let left = end.right() + BUBBLE_GAP;
        let size = galley.size() + vec2(2.0 * BUBBLE_PADDING, 2.0);
        if left + size.x <= visible.right() {
            let place = Rect::from_min_size(pos2(left, end.center().y - size.y / 2.0), size);
            painter.rect_filled(place, RADIUS, visuals.faint_bg_color);
            let at: Pos2 = place.left_center() + vec2(BUBBLE_PADDING, 0.0);
            painter.text(at, Align2::LEFT_CENTER, text, font, color);
            return;
        }
        // La place manque.
        self.show_on_hover(ui, visible, end, "date", text);
    }

    /// `text` s'affiche quand la souris est sur la ligne, à la hauteur de `place`.
    fn show_on_hover(&self, ui: &Ui, visible: Rect, place: Rect, salt: &str, text: &str) {
        let line = Rect::from_x_y_ranges(visible.x_range(), place.y_range()).intersect(visible);
        if line.is_positive() && ui.rect_contains_pointer(line) {
            let id = ui.scope_id().with((salt, self.line_end));
            ui.interact(line, id, Sense::hover())
                .show_tooltip_text(text);
        }
    }
}
