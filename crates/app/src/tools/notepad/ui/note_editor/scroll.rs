//! La position de défilement de la note : un morceau de texte, et non une hauteur. Ce qui est affiché
//! ne bouge donc pas quand la hauteur estimée d'une ligne plus haut se précise.

use std::sync::Arc;

use eframe::egui::{Galley, Rect, Ui};

use super::line_layout::{LineLayout, Piece};

/// Sous la dernière ligne, une fois tout en bas.
const BOTTOM: f32 = 12.0;
/// Entre le curseur et le bord, quand il faut défiler pour le montrer.
const MARGIN: f32 = 6.0;

/// Un morceau affiché. `top` part du haut de la zone.
pub struct Shown {
    pub piece: Piece,
    pub top: f32,
    pub galley: Arc<Galley>,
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
            self.piece = layout.last();
            self.hidden = 0.0;
        }
    }

    /// Vers le bas si c'est positif.
    pub fn move_by(&mut self, points: f32) {
        self.hidden += points;
    }

    pub fn height(self, layout: &mut LineLayout) -> f64 {
        layout.top(self.piece) + f64::from(self.hidden)
    }

    pub fn jump_to(&mut self, layout: &mut LineLayout, height: f64) {
        (self.piece, self.hidden) = layout.at_height(height);
    }

    /// Défile juste assez pour montrer `caret`, dont la place part du haut de `piece`.
    pub fn reveal(
        &mut self,
        ui: &Ui,
        layout: &mut LineLayout,
        piece: Piece,
        caret: Rect,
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
        if current == piece && top + caret.top() >= 0.0 && top + caret.bottom() <= view {
            return;
        }
        let is_above = piece < self.piece || (current == piece && top + caret.top() < 0.0);
        self.piece = piece;
        self.hidden = if is_above {
            caret.top() - MARGIN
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
                shown.push(Shown { piece, top, galley });
                top += layout.height(piece);
                next = layout.next(piece);
            }
            // La fin est affichée avec du vide dessous : tout descend.
            let empty = view - BOTTOM - top;
            let is_at_start = self.piece == Piece::default() && self.hidden <= 0.0;
            if next.is_some() || empty < 0.5 || is_at_start {
                return shown;
            }
            self.hidden -= empty;
        }
    }

    /// Ramène `hidden` dans la hauteur de son morceau.
    fn normalize(&mut self, ui: &Ui, layout: &mut LineLayout) {
        while self.hidden < 0.0 {
            let Some(previous) = layout.previous(self.piece) else {
                self.hidden = 0.0;
                break;
            };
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
            self.piece = next;
        }
    }
}
