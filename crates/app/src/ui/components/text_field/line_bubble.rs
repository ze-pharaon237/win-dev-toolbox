//! Ce qui s'ajoute à une ligne : un texte au bout, et l'icône d'un problème devant elle (RG-73,
//! RG-128).

use eframe::egui::{Align2, Margin, Pos2, Rect, Sense, TextStyle, Ui, pos2, vec2};
use egui_phosphor::regular as icons;

use super::RADIUS;

const BUBBLE_GAP: f32 = 12.0;
const BUBBLE_PADDING: f32 = 6.0;
/// Entre les bulles de deux lignes qui se suivent (fix-0002).
const BUBBLE_SPACE: f32 = 1.0;
/// RG-128 : la place de l'icône devant une ligne, dans un champ qui en a.
pub const ICON_WIDTH: f32 = 18.0;

/// RG-73, RG-128 : une ligne qui a quelque chose à dire. C'est dessiné par-dessus, jamais dans le
/// texte.
pub struct Bubble {
    /// Au bout de la ligne.
    pub text: Option<String>,
    /// Ce qui ne va pas, au survol d'une icône devant la ligne.
    pub problem: Option<String>,
    /// Début et fin de sa ligne, en octets.
    pub line_start: usize,
    pub line_end: usize,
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
        let mut font = TextStyle::Small.resolve(ui.style());
        // fix-0002 : plus haute que sa ligne, la bulle passerait sur celle du dessus.
        let height = ui.fonts_mut(|fonts| fonts.row_height(&font));
        font.size *= (end.height() / height).min(1.0);
        let painter = ui.painter().with_clip_rect(visible);
        let galley = painter.layout_no_wrap(text.clone(), font.clone(), color);
        let left = end.right() + BUBBLE_GAP;
        let width = galley.size().x + 2.0 * BUBBLE_PADDING;
        let size = vec2(width, end.height() - BUBBLE_SPACE);
        if left + size.x <= visible.right() {
            let place = Rect::from_min_size(pos2(left, end.center().y - size.y / 2.0), size);
            painter.rect_filled(place, RADIUS, visuals.faint_bg_color);
            let at: Pos2 = place.left_center() + vec2(BUBBLE_PADDING, 0.0);
            painter.text(at, Align2::LEFT_CENTER, text, font, color);
            return;
        }
        // La place manque.
        self.show_on_hover(ui, visible, end, "text", text);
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
