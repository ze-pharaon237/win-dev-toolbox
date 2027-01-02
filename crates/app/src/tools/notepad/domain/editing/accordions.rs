//! Replier, créer, déplacer et supprimer (RG-337, RG-382 à RG-386).

use std::{ops::Range, sync::Arc};

use super::{Editing, Selection, history::Splice};
use crate::tools::notepad::domain::{
    search::Found,
    text::{
        block_height::BlockHeight,
        line::Line,
        line_kind::{Accordion, CodeLine, LineKind},
        note_text::{Lines, Place},
        outline, visible_lines,
    },
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Direction {
    Up,
    Down,
}

impl Editing {
    // --- Replier et ouvrir : hors de l'historique (RG-412) ---

    /// Change une ligne sans que `Ctrl` + `Z` le défasse.
    fn set_shown_kind(&mut self, line: usize, kind: LineKind) {
        let old = self.text.line(line);
        let new = Line::clone(old).with(kind, old.level());
        self.text.splice(line, 1, vec![Arc::new(new)]);
        self.changed(Splice {
            start: line,
            removed: 1,
            added: 1,
        });
    }

    pub fn toggle_fold(&mut self, line: usize) {
        if let LineKind::Accordion(accordion) = *self.text.line(line).kind() {
            let is_open = !accordion.is_open;
            let accordion = Accordion {
                is_open,
                ..accordion
            };
            self.set_shown_kind(line, LineKind::Accordion(accordion));
            // Le curseur ne reste pas sur une ligne cachée.
            self.keep_visible(self.selection);
        }
    }

    /// RG-671 : tout le bloc, ou sa hauteur choisie.
    pub fn toggle_expanded(&mut self, line: usize) {
        self.change_shown_block(line, |code| code.is_expanded = !code.is_expanded);
    }

    /// RG-671
    pub fn set_block_height(&mut self, line: usize, height: BlockHeight) {
        self.change_shown_block(line, |code| code.height = Some(height));
    }

    /// RG-676
    pub fn set_reducing(&mut self, line: usize, reduces: bool) {
        self.change_shown_block(line, |code| code.reduces = reduces);
    }

    fn change_shown_block(&mut self, line: usize, change: impl Fn(&mut CodeLine)) {
        let start = outline::block(self.text.lines(), line).start;
        if let LineKind::Code(code) = self.text.line(start).kind() {
            let mut code = code.clone();
            change(&mut code);
            self.set_shown_kind(start, LineKind::Code(code));
        }
    }

    /// RG-676 : réduit les blocs affichés en entier où le curseur n'est pas, si leur case est cochée. Rend
    /// vrai s'il y en avait.
    pub fn reduce_left_blocks(&mut self) -> bool {
        let lines = self.text.lines();
        let cursor = self.selection.cursor.line;
        let starts = (0..lines.len()).filter(|line| {
            outline::starts_block(lines, *line)
                && visible_lines::is_expanded(lines, *line)
                && visible_lines::reduces(lines, *line)
                && !(*line..outline::block_end(lines, *line)).contains(&cursor)
        });
        let starts: Vec<usize> = starts.collect();
        for start in &starts {
            self.toggle_expanded(*start);
        }
        !starts.is_empty()
    }

    /// RG-434
    pub fn set_short_block(&mut self, height: BlockHeight) {
        self.text.set_short_block(height);
    }

    /// Ouvre ce qui cache le curseur.
    pub(super) fn show_cursor(&mut self) {
        // De l'extérieur vers l'intérieur : chaque tour ouvre une ligne.
        while let Some(line) = self.shown_instead(self.selection.cursor.line) {
            let selection = self.selection;
            self.toggle_fold(line);
            // Ouvrir ne déplace pas la sélection.
            self.selection = selection;
        }
    }

    /// RG-375 : place le curseur à la fin d'une ligne, même cachée.
    pub fn go_to(&mut self, line: usize) {
        let at = self.text.line(line).text().len();
        self.selection = Selection::at(Place::new(line, at));
        self.is_cursor_placed = true;
        self.typing_style = None;
        self.history.close_group();
        self.show_cursor();
    }

    /// RG-364 : sélectionne un résultat, et ouvre ce qui le cache. RG-344 : un long bloc de code aussi.
    pub fn go_to_found(&mut self, found: Found) {
        self.selection = Selection {
            anchor: self.text.nearest(found.start()),
            cursor: self.text.nearest(found.end()),
        };
        self.is_cursor_placed = true;
        self.typing_style = None;
        self.history.close_group();
        self.show_cursor();
    }

    // --- Créer ---

    /// Où mettre un nouvel élément demandé depuis le curseur (RG-382) : les lignes qu'il remplace, et
    /// son niveau.
    pub(super) fn place_for_new(&self) -> (Range<usize>, u8) {
        let lines = self.text.lines();
        let line = self.selection.cursor.line;
        let here = &lines[line];
        if self.is_empty_line(line) {
            return (line..line + 1, here.level());
        }
        let end = outline::element(lines, line).end;
        (end..end, here.level())
    }

    /// Un nouvel élément peut prendre sa place.
    pub(super) fn is_empty_line(&self, line: usize) -> bool {
        let lines = self.text.lines();
        let here = &lines[line];
        let is_title = matches!(here.kind(), LineKind::Accordion(_));
        here.text().is_empty()
            && !outline::has_content(lines, line)
            && !is_title
            && !here.kind().is_code()
    }

    /// RG-382 : le bouton « Accordéon ».
    pub fn add_accordion(&mut self) {
        let (range, level) = self.place_for_new();
        let title = Arc::new(Line::empty(LineKind::ACCORDION, level));
        let after = Selection::at(Place::new(range.start, 0));
        self.replace_lines(range.start, range.len(), vec![title], None, after);
    }

    /// RG-383 : un clic sous la note.
    pub fn write_below(&mut self) {
        let end = self.text.lines().len();
        let last = self.text.line(end - 1);
        let is_ready =
            *last.kind() == LineKind::Text && last.level() == 0 && last.text().is_empty();
        if is_ready {
            return self.move_to(Place::new(end - 1, 0), false);
        }
        let after = Selection::at(Place::new(end, 0));
        self.replace_lines(end, 0, vec![Arc::default()], None, after);
    }

    // --- Déplacer et supprimer ---

    /// RG-385 : l'élément voisin, s'il y en a un de ce côté.
    fn neighbor(&self, element: &Range<usize>, direction: Direction) -> Option<Range<usize>> {
        let lines = self.text.lines();
        match direction {
            Direction::Up => outline::previous_sibling(lines, element),
            Direction::Down => outline::next_sibling(lines, element),
        }
    }

    pub fn can_move(&self, line: usize, direction: Direction) -> bool {
        let element = outline::element(self.text.lines(), line);
        self.neighbor(&element, direction).is_some()
    }

    /// RG-385 : échange l'élément de cette ligne avec son voisin. Rend la nouvelle place de la ligne.
    /// RG-396 : le curseur le suit, ou se place dans son titre s'il était ailleurs.
    pub fn move_element(&mut self, line: usize, direction: Direction) -> Option<usize> {
        let lines = self.text.lines();
        let element = outline::element(lines, line);
        let other = self.neighbor(&element, direction)?;
        let part = |range: &Range<usize>| -> Lines {
            let mut part = lines[range.clone()].to_vec();
            // Deux blocs de code qui se touchent restent deux blocs.
            if let LineKind::Code(code) = part[0].kind().clone() {
                let mut code = code;
                code.starts_block = true;
                let level = part[0].level();
                part[0] = Arc::new(Line::clone(&part[0]).with(LineKind::Code(code), level));
            }
            part
        };
        let (mine, its) = (part(&element), part(&other));
        let (start, new, new_start) = match direction {
            Direction::Up => (other.start, [mine, its].concat(), other.start),
            Direction::Down => (
                element.start,
                [its, mine].concat(),
                element.start + other.len(),
            ),
        };
        let follow = |place: Place| Place::new(place.line - element.start + new_start, place.at);
        let Selection { anchor, cursor } = self.selection;
        let after = if !element.contains(&cursor.line) {
            let end = self.text.line(element.start).text().len();
            Selection::at(Place::new(new_start, end))
        } else if element.contains(&anchor.line) {
            Selection {
                anchor: follow(anchor),
                cursor: follow(cursor),
            }
        } else {
            Selection::at(follow(cursor))
        };
        let count = element.len() + other.len();
        self.replace_lines(start, count, new, None, after);
        Some(line - element.start + new_start)
    }

    /// RG-386 : l'accordéon entier.
    pub fn remove_element(&mut self, line: usize) {
        let element = outline::element(self.text.lines(), line);
        let is_last = element.end == self.text.lines().len();
        let place = if !is_last {
            Place::new(element.start, 0)
        } else if let Some(above) = element.start.checked_sub(1) {
            self.visible(Place::new(above, self.text.line(above).text().len()))
        } else {
            Place::default()
        };
        let after = Selection::at(place);
        self.replace_lines(element.start, element.len(), Vec::new(), None, after);
    }
}
