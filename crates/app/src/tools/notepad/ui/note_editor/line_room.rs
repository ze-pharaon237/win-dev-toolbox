//! La place de chaque ligne dans la note : son retrait, et ce qui l'entoure (cadre d'un accordéon, case
//! d'une tâche, en-tête d'un bloc de code).

use std::{ops::Range, sync::Arc};

use crate::tools::notepad::domain::text::{line::Line, line_kind::LineKind, outline};

/// Entre un cadre et ce qui l'entoure.
pub const CARD_GAP: f32 = 4.0;
/// Sous la dernière ligne d'un cadre, espace extérieur compris.
pub const CARD_END: f32 = CARD_GAP + 2.0;
/// Entre le bord d'un accordéon et son texte. RG-392 : sa flèche en prend 30.
pub const TITLE_MARGIN: f32 = 36.0;
/// RG-392 : la zone d'une case.
pub const TASK_MARGIN: f32 = 28.0;
pub const BULLET_MARGIN: f32 = 20.0;
pub const QUOTE_MARGIN: f32 = 16.0;
/// Au-dessus et au-dessous du texte d'un titre ou d'une tâche, pour une zone de 28 pixels de haut.
pub const ROW_PADDING: f32 = 4.0;
/// À droite d'un titre : le nombre de lignes et les trois boutons (RG-337, RG-384).
pub const TITLE_BUTTONS: f32 = 3.0 * 28.0;
pub const TITLE_RIGHT: f32 = TITLE_BUTTONS + 90.0;
const CARD_RIGHT: f32 = 12.0;
pub const CODE_MARGIN: f32 = 12.0;
/// L'en-tête d'un bloc de code, et sa dernière rangée s'il est long (RG-671).
pub const CODE_HEADER: f32 = 30.0;
pub const CODE_FOOTER: f32 = 28.0;
/// RG-583 : un chiffre, puis l'écart avec le code.
const CODE_DIGIT: f32 = 7.0;
const CODE_NUMBER_GAP: f32 = 16.0;
/// RG-690 : sous un titre, pour sa barre.
pub const TITLE_BAR_SPACE: f32 = 6.0;

/// RG-686 : la part du zoom que suivent les largeurs autour du texte.
const ACROSS_SHARE: f32 = 0.3;

/// Le zoom des retraits, des marges et des boutons, en largeur. Agrandis autant que le texte, ils ne lui
/// laisseraient plus de place.
pub fn across(zoom: f32) -> f32 {
    if zoom > 1.0 {
        1.0 + (zoom - 1.0) * ACROSS_SHARE
    } else {
        zoom
    }
}

/// En points. `left` et `right` partent des bords de la note.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Room {
    pub left: f32,
    pub right: f32,
    pub above: f32,
    pub below: f32,
    /// RG-583 : celle des numéros d'un bloc de code, déjà comptée dans `left`.
    pub numbers: f32,
    pub is_hidden: bool,
}

impl Room {
    /// RG-686 : `zoom` vaut 1 à 100 %. L'écart entre un numéro et le code ne change pas.
    pub fn zoomed(self, zoom: f32) -> Self {
        let numbers = if self.numbers > 0.0 {
            (self.numbers - CODE_NUMBER_GAP) * zoom + CODE_NUMBER_GAP
        } else {
            0.0
        };
        let across = across(zoom);
        Self {
            left: (self.left - self.numbers) * across + numbers,
            right: self.right * across,
            above: self.above * zoom,
            below: self.below * zoom,
            numbers,
            is_hidden: self.is_hidden,
        }
    }
}

/// Une ligne qui en contient d'autres, tant qu'on n'en est pas sorti.
struct Container {
    level: u8,
    is_card: bool,
    left: f32,
    right: f32,
}

/// Le bord gauche et le bord droit du contenu, à cet endroit.
fn edges(open: &[Container]) -> (f32, f32) {
    open.last()
        .map_or((0.0, 0.0), |container| (container.left, container.right))
}

/// Avec les blocs de code qui ne sont pas dans un accordéon replié. En un seul passage : une note peut
/// avoir un million de lignes.
pub fn rooms(lines: &[Arc<Line>]) -> (Vec<Room>, Vec<Range<usize>>) {
    let mut code_blocks = Vec::new();
    let mut rooms = vec![Room::default(); lines.len()];
    let mut open: Vec<Container> = Vec::new();
    // La dernière ligne visible : un cadre se ferme dessous.
    let mut last = 0;
    let mut at = 0;
    while at < lines.len() {
        let line = &lines[at];
        while let Some(container) = open.pop_if(|above| above.level >= line.level()) {
            rooms[last].below += if container.is_card { CARD_END } else { 0.0 };
        }
        let (left, right) = edges(&open);
        if line.kind().is_code() {
            let end = outline::block_end(lines, at);
            let digits = (end - at).to_string().len();
            let numbers = digits as f32 * CODE_DIGIT + CODE_NUMBER_GAP;
            for room in &mut rooms[at..end] {
                room.left = left + CODE_MARGIN + numbers;
                room.numbers = numbers;
                room.right = right + CODE_MARGIN;
            }
            rooms[at].above = CARD_GAP + CODE_HEADER + ROW_PADDING;
            last = end - 1;
            rooms[last].below = CARD_END;
            code_blocks.push(at..end);
            at = end;
            continue;
        }

        let room = &mut rooms[at];
        (room.left, room.right) = (left, right);
        let mut container = Container {
            level: line.level(),
            is_card: false,
            left,
            right,
        };
        match line.kind() {
            LineKind::Accordion(_) => {
                container.is_card = true;
                container.left += TITLE_MARGIN;
                container.right += CARD_RIGHT;
                room.right += TITLE_RIGHT;
                room.above = CARD_GAP + ROW_PADDING;
            }
            LineKind::Task { .. } => {
                container.left += TASK_MARGIN;
                room.above = ROW_PADDING;
            }
            LineKind::Bullet => container.left += BULLET_MARGIN,
            LineKind::Quote => room.left += QUOTE_MARGIN,
            LineKind::Text | LineKind::Code(_) => {}
        }
        last = at;
        at += 1;
        if line.kind().is_container() {
            room.left = container.left;
            open.push(container);
        }
        if line.kind().is_closed() {
            let end = outline::element(lines, last).end;
            for room in &mut rooms[at..end] {
                room.is_hidden = true;
            }
            at = end;
        }
    }
    let cards = open.iter().filter(|container| container.is_card);
    if let Some(room) = rooms.get_mut(last) {
        room.below += CARD_END * cards.count() as f32;
    }
    (rooms, code_blocks)
}
