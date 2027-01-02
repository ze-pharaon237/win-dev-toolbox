//! La note en cours de modification : son texte, la sélection et l'historique (F-64, F-65).
//! Sans egui (RG-19). Toute modification passe par `replace_lines`, sauf replier et ouvrir (RG-412).

use std::sync::Arc;

use super::{
    default_styles::DefaultStyles,
    markdown::{
        self,
        markdown_reader::{self, marks},
        note_format,
        source::Problem,
    },
    text::{
        code_indent::CodeIndent,
        line::Line,
        line_kind::{CodeLine, LineKind},
        note_text::{Lines, NoteText, Place},
        outline,
        style::Style,
        visible_lines,
    },
};
use formatting::with_default;
use history::{Change, Group, History, Splice};

mod accordions;
mod code_blocks;
mod days;
pub mod days_order;
mod formatting;
mod from_source;
pub mod history;
pub mod json_layout;
mod link;
mod selecting;
mod structure;

pub use accordions::Direction;
pub use link::LinkHere;

#[cfg(test)]
#[path = "editing_test.rs"]
mod editing_test;

/// Du point de départ au curseur, dans un sens ou dans l'autre.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Selection {
    pub anchor: Place,
    pub cursor: Place,
}

impl Selection {
    pub fn at(place: Place) -> Self {
        Self {
            anchor: place,
            cursor: place,
        }
    }

    pub fn start(self) -> Place {
        self.anchor.min(self.cursor)
    }

    pub fn end(self) -> Place {
        self.anchor.max(self.cursor)
    }

    pub fn is_empty(self) -> bool {
        self.anchor == self.cursor
    }
}

/// Jusqu'où va un effacement ou un déplacement du curseur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
    PreviousLetter,
    NextLetter,
    PreviousWord,
    NextWord,
}

pub struct Editing {
    text: NoteText,
    selection: Selection,
    /// RG-756 : le curseur a été placé depuis l'ouverture de la note. Sinon, il est seulement là où il était
    /// la dernière fois.
    is_cursor_placed: bool,
    /// RG-329 : choisie sans sélection, pour ce que je tape ensuite.
    typing_style: Option<Style>,
    history: History,
    /// Ce que l'affichage n'a pas encore vu.
    splices: Vec<Splice>,
    /// Change à chaque modification.
    revision: u64,
    /// RG-345 : un bloc de code agrandi. Toutes ses lignes restent du code.
    is_code_only: bool,
    /// RG-441
    new_indent: CodeIndent,
    /// RG-679
    default_styles: DefaultStyles,
    /// RG-446 : un fichier Markdown modifié sur place.
    is_markdown_only: bool,
    /// RG-464 : le texte d'où viennent ces lignes, si le source d'un fichier Markdown l'a changé.
    file_text: Option<Arc<str>>,
}

impl Editing {
    pub fn new(lines: Lines) -> Self {
        Self {
            text: NoteText::new(lines),
            selection: Selection::default(),
            is_cursor_placed: false,
            typing_style: None,
            history: History::default(),
            splices: Vec::new(),
            revision: 0,
            is_code_only: false,
            new_indent: CodeIndent::default(),
            default_styles: DefaultStyles::default(),
            is_markdown_only: false,
            file_text: None,
        }
    }

    pub fn undo_memory(&self) -> usize {
        self.history.occupied()
    }

    /// RG-622 : la note ne change pas, mais rien de ce qui est déjà fait ne s'annule plus.
    pub fn forget_undo(&mut self) {
        self.history = History::default();
    }

    /// RG-420 : la note quitte la mémoire, mais pas son historique.
    pub fn into_history(self) -> History {
        self.history
    }

    /// `history` : celui du même texte, avant qu'il ne quitte la mémoire.
    pub fn with_history(self, history: History) -> Self {
        Self { history, ..self }
    }

    /// RG-446 : ce que le Markdown n'a pas n'entre plus dans ce texte.
    pub fn keep_to_markdown(&mut self) {
        self.is_markdown_only = true;
    }

    pub fn text(&self) -> &NoteText {
        &self.text
    }

    pub fn selection(&self) -> Selection {
        self.selection
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn take_splices(&mut self) -> Vec<Splice> {
        std::mem::take(&mut self.splices)
    }

    // --- Modifier le texte ---

    /// Des caractères tapés, qui remplacent la sélection. RG-390 : une marque fermée met en forme.
    pub fn type_text(&mut self, typed: &str) {
        // Un clavier peut donner deux caractères d'un coup, comme « ~~ » avec une touche morte.
        for letter in typed.chars().filter(|letter| !letter.is_control()) {
            self.type_as_is(letter.encode_utf8(&mut [0; 4]));
            self.convert_markdown();
        }
    }

    /// RG-395 : sans rien convertir.
    pub fn type_as_is(&mut self, typed: &str) {
        for letter in typed.chars().filter(|letter| !letter.is_control()) {
            let style = self.style_here();
            let line = Line::styled(letter.encode_utf8(&mut [0; 4]), style);
            // RG-423 : au milieu d'un lien, elle en fait partie.
            let link = self.link_around();
            let line = line.linked(0..line.text().len(), link.as_ref());
            self.replace_selection(vec![Arc::new(line)], Some(Group::Typing));
            self.typing_style = Some(style);
        }
    }

    /// Une action à part : `Ctrl` + `Z` rend les caractères tapés.
    fn convert_markdown(&mut self) {
        let Place { line, at } = self.selection.cursor;
        let Some(conversion) = markdown::convert(self.text.line(line), at) else {
            return;
        };
        let after = Selection::at(Place::new(line, conversion.at));
        let mut converted = conversion.line;
        if self.is_markdown_only && matches!(converted.kind(), LineKind::Accordion(_)) {
            // Une citation dans une citation, comme dans tout Markdown.
            let level = converted.level();
            converted = converted.with(LineKind::Quote, level);
        }
        if let LineKind::Code(code) = converted.kind() {
            let kind = LineKind::Code(CodeLine {
                indent: self.new_indent,
                ..code.clone()
            });
            let level = converted.level();
            converted = converted.with(kind, level);
        }
        let mut style = conversion.style;
        if converted.kind() != self.text.line(line).kind()
            && let Some(default) = self.default_style(converted.kind())
        {
            converted = with_default(&converted, default);
            style = default.add_to(style);
        }
        self.replace_lines(line, 1, vec![Arc::new(converted)], None, after);
        self.typing_style = Some(style);
    }

    /// RG-369 : la taille de la note après ce collage. Un retour à la ligne compte pour un octet.
    pub fn size_after_paste(&self, lines: &Lines) -> usize {
        let selected = NoteText::new(self.selected_lines());
        let pasted = NoteText::new(lines.clone());
        self.text.size() - selected.size() + pasted.size()
    }

    /// RG-327, RG-328 : `lines` arrive avec sa propre mise en forme, ou sans aucune.
    pub fn paste(&mut self, lines: Lines) {
        let takes_kind = self.is_on_empty_text();
        let (first, rest, lines) = self.placed(lines, takes_kind);
        self.replace_around(first, &rest, lines, None);
    }

    fn is_on_empty_text(&self) -> bool {
        let (first, rest) = self.around_selection();
        first.text().is_empty() && rest.text().is_empty() && *first.kind() == LineKind::Text
    }

    /// Les lignes à coller, telles qu'elles seront ici, avec ce qui les entoure. `takes_kind` : la première
    /// garde son type.
    fn placed(&self, mut lines: Lines, takes_kind: bool) -> (Line, Line, Lines) {
        let (mut first, rest) = self.around_selection();
        if first.kind().is_code() {
            let kind = first.kind().next();
            for line in &mut lines {
                *line = Arc::new(Line::plain(line.text()).with(kind.clone(), first.level()));
            }
            return (first, rest, lines);
        }
        if takes_kind {
            let by = i16::from(first.level()) - i16::from(lines[0].level());
            lines = outline::shifted(&lines, by);
            first = Line::empty(lines[0].kind().clone(), lines[0].level());
        } else if lines.len() > 1 {
            if lines[0].kind().is_code() {
                lines.insert(0, Arc::default());
            }
            let level = self.level_below(self.selection.start().line);
            let highest = lines[1..].iter().map(|line| line.level()).min();
            let by = i16::from(level) - i16::from(highest.unwrap_or_default());
            lines = outline::shifted(&lines, by);
        }
        // Ce qui suivait le curseur n'entre pas dans un bloc de code.
        if lines.last().is_some_and(|last| last.kind().is_code()) && !rest.text().is_empty() {
            let level = lines[lines.len() - 1].level();
            lines.push(Arc::new(Line::empty(LineKind::Text, level)));
        }
        (first, rest, lines)
    }

    /// RG-440 : un texte venu d'ailleurs, lu comme du Markdown. Deux actions : `Ctrl` + `Z` rend le texte
    /// tel qu'il était. RG-783 : ou lu comme une note `.ngbmd`. Avec une erreur, il est collé tel quel, et
    /// elle est rendue.
    pub fn paste_markdown(&mut self, plain: Lines) -> Option<Problem> {
        if self.is_in_code() {
            self.paste(plain);
            return None;
        }
        let texts: Vec<&str> = plain.iter().map(|line| line.text()).collect();
        let text = texts.join("\n");
        // RG-446 : un fichier Markdown n'a pas d'accordéon.
        let note = (!self.is_markdown_only).then(|| note_format::read_pasted(&text));
        let (lines, takes_kind) = match note.flatten() {
            Some(Err(problem)) => {
                self.paste(plain);
                return Some(problem);
            }
            Some(Ok(lines)) => self.fitted(lines, false),
            None => self.read_markdown(&text),
        };
        let (first, rest, lines) = self.placed(lines, takes_kind);
        let (new, cursor) = self.joined(first, &rest, lines);

        let start = self.selection.start().line;
        self.paste(plain);
        let pasted = start..self.selection.cursor.line + 1;
        if self.text.lines()[pasted.clone()] != new[..] {
            // RG-783 : un accordéon collé replié le reste. Le curseur va au bout de son titre.
            let hidden_by = visible_lines::shown_instead(&new, cursor.line - start);
            let cursor = hidden_by.map_or(cursor, |title| {
                Place::new(start + title, new[title].text().len())
            });
            let after = Selection::at(cursor);
            self.replace_lines(start, pasted.len(), new, None, after);
        }
        None
    }

    /// Rend aussi vrai si la première ligne garde son type : elle arrive sur une ligne vide.
    fn read_markdown(&self, text: &str) -> (Lines, bool) {
        let (first, rest) = self.around_selection();
        let is_empty = first.text().is_empty() && rest.text().is_empty();
        if !is_empty && !text.contains('\n') {
            // Au milieu d'une ligne, « - » ou « # » n'est pas une marque.
            let line = marks::read(text, Style::default());
            let whole = 0..line.text().len();
            let line = line.with_addresses_linked(&whole).unwrap_or(line);
            return (vec![Arc::new(line)], false);
        }
        let elements = markdown_reader::read_pasted(text);
        let starts_block = elements[0].before > 0;
        let lines = elements.into_iter().flat_map(|element| element.lines);
        self.fitted(lines.map(Arc::new).collect(), starts_block)
    }

    /// Ces lignes, prêtes pour l'endroit du curseur, et vrai si la première y garde son type.
    /// `starts_block` : elle ne peut pas continuer une ligne déjà écrite.
    fn fitted(&self, mut lines: Lines, starts_block: bool) -> (Lines, bool) {
        let (first, rest) = self.around_selection();
        let is_empty = first.text().is_empty() && rest.text().is_empty();
        let has_kind = *lines[0].kind() != LineKind::Text;
        // Une puce collée sur une puce vide n'en fait qu'une.
        let takes_kind = is_empty
            && match first.kind() {
                LineKind::Text => true,
                LineKind::Accordion(_) | LineKind::Code(_) => false,
                LineKind::Task { .. } | LineKind::Bullet | LineKind::Quote => has_kind,
            };
        if !takes_kind && (starts_block || has_kind) {
            lines.insert(0, Arc::default());
        }
        (lines, takes_kind)
    }

    /// `Entrée`, avec un lien sur l'adresse que je viens de taper (RG-423).
    pub fn start_line_and_link(&mut self) {
        let Place { line, at } = self.selection.cursor;
        let has_selection = !self.selection.is_empty();
        self.start_line();
        if has_selection || line == self.selection.cursor.line {
            return;
        }
        if at == self.text.line(line).text().len()
            && let Some(task) = markdown::convert_line_end(self.text.line(line))
        {
            return self.make_tasks(line, task);
        }
        if let Some(linked) = self.text.line(line).with_word_linked(at) {
            let style = self.typing_style;
            self.replace_lines(line, 1, vec![Arc::new(linked)], None, self.selection);
            self.typing_style = style;
        }
    }

    /// RG-792 : `line` finissait par `[]`, et `Entrée` vient d'ajouter celle du dessous. RG-779 : en une seule
    /// action, pour que `Ctrl` + `Z` rende les caractères tapés.
    fn make_tasks(&mut self, line: usize, task: Line) {
        let next = self.text.line(line + 1);
        let next = Line::clone(next).with(LineKind::TASK, next.level());
        let after = Selection::at(Place::new(line + 1, 0));
        self.replace_lines(line, 2, vec![Arc::new(task), Arc::new(next)], None, after);
    }

    /// `Retour arrière` et `Suppr`.
    pub fn erase(&mut self, reach: Reach) {
        let mut group = None;
        if self.selection.is_empty() {
            let cursor = self.selection.cursor;
            let is_backward = matches!(reach, Reach::PreviousLetter | Reach::PreviousWord);
            if is_backward && cursor.at == 0 && self.leaves_kind(cursor.line) {
                return;
            }
            let reached = self
                .erased_indent(reach)
                .unwrap_or_else(|| self.reached(reach));
            if reached == cursor || (reached.line != cursor.line && !self.can_join(reached.line)) {
                return;
            }
            // Le groupe se referme si le curseur a bougé entre-temps.
            group = Some(Group::Erasing);
            self.selection.anchor = reached;
        }
        self.erase_selection(group);
    }

    /// RG-441 : dans le retrait d'une ligne de code, `Retour arrière` l'enlève en entier.
    fn erased_indent(&self, reach: Reach) -> Option<Place> {
        let Place { line, at } = self.selection.cursor;
        let LineKind::Code(code) = self.text.line(line).kind() else {
            return None;
        };
        let before = &self.text.line(line).text()[..at];
        let erased = code.indent.erased(before)?;
        (reach == Reach::PreviousLetter).then(|| Place::new(line, at - erased))
    }

    /// RG-407, RG-410 : `Retour arrière` au début d'une ligne qui n'est pas un texte. Rend faux s'il doit
    /// la joindre à celle du dessus.
    fn leaves_kind(&mut self, line: usize) -> bool {
        let lines = self.text.lines();
        let kind = lines[line].kind();
        if *kind == LineKind::Text {
            return false;
        }
        if kind.is_code() {
            if !outline::starts_block(lines, line) {
                return false;
            }
            let is_empty = lines[line].text().is_empty();
            if !is_empty || outline::block_end(lines, line) > line + 1 || self.is_code_only {
                return true;
            }
        }
        self.set_kind(line, LineKind::Text);
        true
    }

    /// Peut-on joindre la ligne du curseur et sa voisine `other` ? RG-338 : ce qui est caché s'ouvre
    /// d'abord. Du code ne se mélange pas à du texte.
    fn can_join(&mut self, other: usize) -> bool {
        let line = self.selection.cursor.line;
        let (upper, lower) = (line.min(other), line.max(other));
        let lines = self.text.lines();
        for edge in [upper, lower] {
            if lines[edge].kind().is_closed() {
                self.toggle_fold(edge);
                return false;
            }
        }
        let (upper, lower) = (&lines[upper], &lines[lower]);
        upper.kind().is_code() == lower.kind().is_code()
            || upper.text().is_empty()
            || lower.text().is_empty()
    }

    fn erase_selection(&mut self, group: Option<Group>) {
        if self.selection.is_empty() {
            return;
        }
        let (start, end) = self.covered();
        if start.line < end.line && start.at == 0 && end.at == 0 {
            // Des lignes entières : celle qui suit garde son type.
            let kept = vec![Arc::clone(self.text.line(end.line))];
            let removed = end.line - start.line + 1;
            self.replace_lines(start.line, removed, kept, group, Selection::at(start));
            return;
        }
        let (first, rest) = self.around_selection();
        self.replace_around(first, &rest, vec![Arc::default()], group);
    }

    /// Ce que « Couper » enlève.
    pub fn cut(&mut self) -> Lines {
        let cut = self.selected_lines();
        self.erase_selection(None);
        cut
    }

    pub fn selected_lines(&self) -> Lines {
        let (start, end) = self.covered();
        self.text.slice(start, end)
    }

    /// La sélection, avec le contenu caché qu'elle couvre (RG-338, RG-411).
    fn covered(&self) -> (Place, Place) {
        let (start, end) = (self.selection.start(), self.selection.end());
        let last = self.text.line(end.line);
        let is_covered = start.line < end.line && end.at == last.text().len();
        if !is_covered || !last.kind().is_closed() {
            return (start, end);
        }
        let line = outline::element(self.text.lines(), end.line).end - 1;
        let at = self.text.line(line).text().len();
        (start, Place::new(line, at))
    }

    /// Ce qui reste des lignes sélectionnées, avant puis après la sélection.
    fn around_selection(&self) -> (Line, Line) {
        let (start, end) = self.covered();
        let first = self.text.line(start.line);
        let last = self.text.line(end.line);
        let rest = last.slice(end.at..last.text().len());
        let first_part = first.slice(0..start.at);
        let is_whole = start.line < end.line && start.at == 0 && end.at == last.text().len();
        let is_code = first.kind().is_code() && last.kind().is_code();
        if is_whole && !is_code {
            // Rien ne reste de ces lignes, pas même leur type.
            return (first_part.with(LineKind::Text, first.level()), rest);
        }
        (first_part, rest)
    }

    fn replace_selection(&mut self, new: Lines, group: Option<Group>) {
        let (first, rest) = self.around_selection();
        self.replace_around(first, &rest, new, group);
    }

    /// Remplace la sélection. `first` et `rest` viennent de `around_selection`.
    fn replace_around(&mut self, first: Line, rest: &Line, new: Lines, group: Option<Group>) {
        let (start, end) = self.covered();
        let (new, cursor) = self.joined(first, rest, new);
        let removed = end.line - start.line + 1;
        self.replace_lines(start.line, removed, new, group, Selection::at(cursor));
    }

    /// `new` entre `first` et `rest`, et la place du curseur ensuite.
    fn joined(&self, mut first: Line, rest: &Line, mut new: Lines) -> (Lines, Place) {
        let (start, end) = self.covered();
        let count = new.len();
        let cursor = if let [only] = &mut new[..] {
            let old = self.text.line(start.line);
            let own = (start.line == end.line).then(|| old.own_address(start.at));
            let own = own
                .flatten()
                .zip(old.link_at(start.at).map(|(range, _)| range));
            first.append(only);
            let at = first.text().len();
            first.append(rest);
            if let Some((address, range)) = own {
                let end = (range.end + first.text().len()).saturating_sub(old.text().len());
                first = first.with_address_followed(range.start..end, &address);
            }
            *only = Arc::new(first);
            Place::new(start.line, at)
        } else {
            first.append(&new[0]);
            new[0] = Arc::new(first);
            let mut end = (*new[count - 1]).clone();
            let at = end.text().len();
            end.append(rest);
            new[count - 1] = Arc::new(end);
            Place::new(start.line + count - 1, at)
        };
        (new, cursor)
    }

    /// `after` : la nouvelle sélection.
    fn replace_lines(
        &mut self,
        start: usize,
        mut removed: usize,
        mut new: Lines,
        group: Option<Group>,
        after: Selection,
    ) {
        if self.is_markdown_only {
            for line in &mut new {
                if let Some(kept) = line.markdown_only() {
                    *line = Arc::new(kept);
                }
            }
        }
        let lines = self.text.lines();
        if new.is_empty() && removed == lines.len() {
            new.push(Arc::default());
        }
        // RG-333 : chaque ligne a un conteneur, dans `new` comme juste après.
        let above = start.checked_sub(1).map(|above| &*lines[above]);
        outline::settle(above, &mut new);
        let last = new.last().map(|last| &**last).or(above);
        let below = &lines[start + removed..];
        let orphans = outline::orphans(last, below);
        if orphans > 0 {
            let mut moved = below[..orphans].to_vec();
            outline::settle(last, &mut moved);
            removed += orphans;
            new.extend(moved);
        }

        let added = new.len();
        let old = self.text.splice(start, removed, new);
        // Un effacement élargit la sélection : à l'annulation, seul le curseur d'avant compte.
        let before = match group {
            Some(Group::Erasing) => Selection::at(self.selection.cursor),
            _ => self.selection,
        };
        self.history
            .record(start, old, added, group, [before, after]);
        // Cocher une tâche, par exemple, ne déplace pas le curseur.
        self.is_cursor_placed |= self.selection != after;
        self.selection = after;
        self.typing_style = None;
        self.changed(Splice {
            start,
            removed,
            added,
        });
        self.show_cursor();
    }

    fn changed(&mut self, splice: Splice) {
        self.splices.push(splice);
        self.revision += 1;
    }

    // --- Annuler et rétablir (RG-325) ---

    pub fn undo(&mut self) {
        let change = self.history.undo(&mut self.text);
        self.follow_history(change);
    }

    pub fn redo(&mut self) {
        let change = self.history.redo(&mut self.text);
        self.follow_history(change);
    }

    fn follow_history(&mut self, change: Option<Change>) {
        if let Some(change) = change {
            self.selection = change.selection;
            self.is_cursor_placed = true;
            self.typing_style = None;
            if change.file_text.is_some() {
                self.file_text = change.file_text;
            }
            self.changed(change.splice);
            self.show_cursor();
        }
    }
}
