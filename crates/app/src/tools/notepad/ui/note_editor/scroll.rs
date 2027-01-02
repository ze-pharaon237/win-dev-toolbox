//! La position de défilement de la note : un morceau de texte, et non une hauteur. Ce qui est affiché
//! ne bouge donc pas quand la hauteur estimée d'une ligne plus haut se précise.

use std::sync::Arc;

use eframe::egui::{Galley, Rect, Ui, Vec2, vec2};

use super::line_layout::{LineLayout, Piece};

/// Sous la dernière ligne, une fois tout en bas.
/// RG-383, RG-392 : assez haut pour y cliquer.
const BOTTOM: f32 = 36.0;
/// Entre le curseur et le bord, quand il faut défiler pour le montrer.
const MARGIN: f32 = 6.0;

/// Un morceau affiché. `top` part du haut de la zone.
pub struct Shown {
    pub piece: Piece,
    pub top: f32,
    pub bottom: f32,
    /// Celle du texte, depuis le coin de la zone.
    pub text: Vec2,
    pub galley: Arc<Galley>,
    /// Dans un bloc qui défile : où commence et finit ce qu'on en voit, depuis le haut de la zone.
    pub part: Option<(f32, f32)>,
}

impl Shown {
    /// Ce qui dépasse de la fenêtre de son bloc n'est pas dessiné (RG-669).
    pub fn clip(&self, visible: Rect, zone_top: f32) -> Rect {
        let Some((top, bottom)) = self.part else {
            return visible;
        };
        let part = visible
            .with_min_y(zone_top + top)
            .with_max_y(zone_top + bottom);
        part.intersect(visible)
    }
}

#[derive(Clone, Copy, Default)]
pub struct Scroll {
    piece: Piece,
    /// Ce qui dépasse au-dessus de la zone.
    hidden: f32,
}

impl Scroll {
    pub fn at_line(line: usize) -> Self {
        Self {
            piece: Piece { line, slice: 0 },
            hidden: 0.0,
        }
    }

    pub fn line(self) -> usize {
        self.piece.line
    }

    /// À appeler dès que la note ou sa largeur a changé : le morceau du haut a pu disparaître.
    pub fn stay_inside(&mut self, layout: &LineLayout) {
        if !layout.contains(self.piece) {
            self.piece = layout.nearest(self.piece.line);
            self.hidden = 0.0;
        }
    }

    /// Vers le bas si c'est positif.
    pub fn move_by(&mut self, points: f32) {
        self.hidden += points;
    }

    /// Fait défiler le bloc de cette ligne. La note ne bouge pas, même si son haut est dans ce bloc.
    pub fn scroll_block(
        &mut self,
        ui: &Ui,
        layout: &mut LineLayout,
        line: usize,
        change: impl FnOnce(&mut LineLayout),
    ) {
        layout.settle_window(ui, line);
        let is_inside = layout
            .scrolled_block(line)
            .is_some_and(|block| block.contains(&self.piece.line));
        let offset = layout.offset_in_window(self.piece).filter(|_| is_inside);
        change(layout);
        if let (Some(offset), Some(first)) = (offset, layout.first_part(line)) {
            self.piece = first;
            self.hidden += offset;
        }
    }

    /// RG-689 : ce morceau sera à cette hauteur de la zone.
    pub fn hold(&mut self, piece: Piece, top: f32) {
        self.piece = piece;
        self.hidden = -top;
    }

    pub fn height(self, layout: &mut LineLayout) -> f64 {
        layout.top(self.piece) + f64::from(self.hidden)
    }

    pub fn jump_to(&mut self, layout: &mut LineLayout, height: f64) {
        (self.piece, self.hidden) = layout.at_height(height);
    }

    /// Défile juste assez pour montrer `caret`, dont la place part du haut de `piece`. `covered` : ce qui
    /// est caché en haut de la zone.
    pub fn reveal(
        &mut self,
        ui: &Ui,
        layout: &mut LineLayout,
        piece: Piece,
        caret: Rect,
        covered: f32,
        view: f32,
    ) {
        self.settle(ui, layout, view);
        let mut top = -self.hidden;
        let mut current = self.piece;
        while current < piece && top < view {
            top += layout.height(current);
            match layout.next(current) {
                Some(next) => current = next,
                None => break,
            }
        }
        if current == piece && top + caret.top() >= covered && top + caret.bottom() <= view {
            return;
        }
        let is_above = piece < self.piece || (current == piece && top + caret.top() < covered);
        self.piece = piece;
        self.hidden = if is_above {
            caret.top() - MARGIN - covered
        } else if layout.next(piece).is_none() {
            // Tout en bas : de quoi cliquer sous la note (RG-383).
            caret.bottom() + BOTTOM - view
        } else {
            caret.bottom() + MARGIN - view
        };
    }

    /// Met en page ce qui est affiché, sans dépasser ni le début ni la fin de la note.
    pub fn settle(&mut self, ui: &Ui, layout: &mut LineLayout, view: f32) -> Vec<Shown> {
        loop {
            self.normalize(ui, layout);
            let mut shown = Vec::new();
            let mut top = -self.hidden;
            let mut next = Some(self.piece);
            while let Some(piece) = next.filter(|_| top < view) {
                let galley = layout.galley(ui, piece);
                let bottom = top + layout.height(piece);
                shown.push(Shown {
                    piece,
                    top,
                    bottom,
                    text: layout.text_place(piece) + vec2(0.0, top),
                    galley,
                    part: layout
                        .visible_part(piece)
                        .map(|(start, end)| (top + start, top + end)),
                });
                top = bottom;
                let below = layout.next(piece);
                next = below.map(|below| layout.entered(ui, below, true));
            }
            // La fin est affichée avec du vide dessous : tout descend.
            let empty = view - BOTTOM - top;
            // Un bloc qui a défilé peut commencer la note : son premier morceau n'est alors pas affiché.
            let is_at_start = self.hidden <= 0.0 && layout.previous(self.piece).is_none();
            if next.is_some() || empty < 0.5 || is_at_start {
                return shown;
            }
            self.hidden -= empty;
        }
    }

    /// Ramène `hidden` dans la hauteur de son morceau.
    fn normalize(&mut self, ui: &Ui, layout: &mut LineLayout) {
        // Ses lignes peuvent changer en étant mises en page.
        let line = self.piece.line;
        if layout.scrolled_block(line).is_some() {
            let offset = layout.offset_in_window(self.piece).unwrap_or_default();
            layout.settle_window(ui, line);
            if let Some(first) = layout.first_part(line) {
                self.piece = first;
                self.hidden += offset;
            }
        }
        while self.hidden < 0.0 {
            let Some(previous) = layout.previous(self.piece) else {
                self.hidden = 0.0;
                break;
            };
            let previous = layout.entered(ui, previous, false);
            layout.galley(ui, previous);
            self.piece = previous;
            self.hidden += layout.height(previous);
        }
        loop {
            layout.galley(ui, self.piece);
            let height = layout.height(self.piece);
            if self.hidden < height {
                break;
            }
            let Some(next) = layout.next(self.piece) else {
                break;
            };
            self.hidden -= height;
            self.piece = layout.entered(ui, next, true);
        }
    }
}
