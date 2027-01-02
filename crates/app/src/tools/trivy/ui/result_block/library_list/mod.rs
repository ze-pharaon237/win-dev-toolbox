//! Le détail d'un résultat : les bibliothèques, repliables, et leurs vulnérabilités (RG-270 à RG-273,
//! RG-281, RG-312), et ce qu'une recherche en garde (RG-553). Le texte est écrit dans
//! `library_list/content.rs`, mis en page dans `lines.rs`, et ses cartes sont dessinées dans `cards.rs`.

use std::{collections::HashSet, mem, ops::Range, sync::Arc};

use eframe::egui::{Galley, Id, ScrollArea, Shape, TextStyle, Tooltip, Ui};

use crate::{
    core::i18n::Language,
    tools::trivy::{
        domain::{
            results::{
                library_groups::{self, FixScope, LibraryGroup, SeverityFilter},
                report::{Severity, Summary, Vulnerability},
                version::Ecosystem,
            },
            text_search::TextSearch,
        },
        texts::Texts,
    },
    ui::{
        components::selection::selectable_text::{self, Place, SelectableText},
        theme,
    },
};
use content::{Block, Content, Kind};

mod cards;
mod content;
mod library_line;
mod lines;
mod vulnerability_line;

/// Sous cette hauteur, c'est la page qui défile.
const MIN_HEIGHT: f32 = 160.0;

pub fn id() -> Id {
    Id::unique("trivy_library_list")
}

pub struct LibraryList {
    ecosystem: Ecosystem,
    pub filter: SeverityFilter,
    /// RG-561 : repliées au départ. Par bibliothèque et version : le filtre peut changer leur place.
    unfolded: HashSet<(String, String)>,
    /// RG-553 : tel qu'il est saisi, et ce qui a servi au texte affiché.
    pub searched: String,
    search: Option<TextSearch>,
    /// RG-561 : une recherche déplie tout. Ce que je replie pendant ce temps ne vaut que pour elle.
    folded_in_search: HashSet<(String, String)>,
    /// Les vulnérabilités dépliées, par leur place dans le résultat.
    opened: HashSet<usize>,
    groups: Vec<LibraryGroup>,
    scope: Option<FixScope>,
    is_new: bool,
    written: Option<Written>,
    text: SelectableText,
}

/// Le texte affiché, refait seulement quand il change.
struct Written {
    language: Language,
    theme: u64,
    width: f32,
    /// Refait par egui quand ses polices changent : il faut alors tout remettre en page.
    witness: Arc<Galley>,
    content: Content,
}

impl LibraryList {
    pub fn new(ecosystem: Ecosystem) -> Self {
        Self {
            ecosystem,
            filter: SeverityFilter::default(),
            unfolded: HashSet::new(),
            searched: String::new(),
            search: None,
            folded_in_search: HashSet::new(),
            opened: HashSet::new(),
            groups: Vec::new(),
            scope: None,
            is_new: true,
            written: None,
            text: SelectableText::default(),
        }
    }

    pub fn ecosystem(&self) -> Ecosystem {
        self.ecosystem
    }

    /// RG-274 : les vulnérabilités visibles avec le filtre et la recherche, dans l'ordre affiché. Un
    /// groupe replié compte aussi.
    pub fn shown(&self) -> Vec<usize> {
        let shown = self.groups.iter().flat_map(|group| &group.shown);
        shown.copied().collect()
    }

    /// Faux si toutes les gravités présentes sont masquées, ou si rien n'est trouvé.
    pub fn has_shown(&self) -> bool {
        !self.groups.is_empty()
    }

    /// Toutes les gravités présentes sont masquées.
    pub fn hides_all(&self, summary: &Summary) -> bool {
        let mut all = Severity::FROM_WORST.into_iter();
        all.all(|one| summary.count(one) == 0 || !self.filter.shows(one))
    }

    fn is_searching(&self) -> bool {
        self.search.is_some()
    }

    /// Rend faux s'il n'y avait rien à effacer.
    pub fn clear_search(&mut self, ui: &Ui) -> bool {
        // Comparé au champ, et non à la recherche : des espaces seuls s'effacent aussi.
        let had_text = !self.searched.is_empty();
        self.searched.clear();
        if had_text {
            ui.ctx().request_repaint();
        }
        had_text
    }

    fn is_unfolded(&self, group: &LibraryGroup) -> bool {
        if self.is_searching() {
            !self.folded_in_search.contains(&key(group))
        } else {
            self.unfolded.contains(&key(group))
        }
    }

    fn turn(&mut self, place: usize) {
        let key = key(&self.groups[place]);
        let known = if self.is_searching() {
            &mut self.folded_in_search
        } else {
            &mut self.unfolded
        };
        if !known.remove(&key) {
            known.insert(key);
        }
    }

    pub fn are_all_folded(&self) -> bool {
        !self.groups.iter().any(|group| self.is_unfolded(group))
    }

    pub fn fold_all(&mut self, ui: &Ui, folds: bool) {
        let keys = self.groups.iter().map(key);
        if self.is_searching() {
            self.folded_in_search = keys.filter(|_| folds).collect();
        } else {
            self.unfolded = keys.filter(|_| !folds).collect();
        }
        self.rewrite(ui);
    }

    /// RG-272
    pub fn toggle(&mut self, ui: &Ui, severity: Severity) {
        self.filter.toggle(severity);
        self.scope = None;
        self.rewrite(ui);
    }

    fn rewrite(&mut self, ui: &Ui) {
        self.written = None;
        self.text.forget_selection(ui, id());
    }

    /// À appeler avant tout affichage : le réglage ou la recherche ont pu changer.
    pub fn follow(&mut self, ui: &Ui, found: &[Vulnerability], scope: FixScope) {
        let search = TextSearch::new(&self.searched);
        if search != self.search {
            self.search = search;
            self.folded_in_search.clear();
            self.scope = None;
            self.text.forget_selection(ui, id());
        }
        if self.scope != Some(scope) {
            self.scope = Some(scope);
            let ecosystem = self.ecosystem;
            self.groups = library_groups::group(found, ecosystem, &self.filter, scope);
            if let Some(search) = &self.search {
                library_groups::keep(&mut self.groups, found, ecosystem, |one| {
                    let title = vulnerability_line::on_one_line(&one.title);
                    let texts = [&*one.id, &*title, &*one.library];
                    texts.into_iter().any(|text| search.is_in(text))
                });
            }
            self.written = None;
        }
        // RG-561 : une seule bibliothèque n'a pas de raison d'être repliée.
        if mem::take(&mut self.is_new)
            && let [only] = &*self.groups
        {
            self.unfolded.insert(key(only));
        }
    }

    /// Rend la vulnérabilité dont le lien est à copier (RG-273).
    pub fn show(&mut self, ui: &mut Ui, texts: &Texts, found: &[Vulnerability]) -> Option<usize> {
        let area = ScrollArea::vertical()
            .id_salt("vulnerabilities")
            .auto_shrink([false, true])
            .max_height(ui.available_height().max(MIN_HEIGHT));
        area.show(ui, |ui| self.show_text(ui, texts, found)).inner
    }

    fn show_text(&mut self, ui: &mut Ui, texts: &Texts, found: &[Vulnerability]) -> Option<usize> {
        let theme_version = theme::version(ui.visuals());
        let width = ui.available_width();
        let font = TextStyle::Body.resolve(ui.style());
        let color = ui.visuals().text_color();
        let witness = ui.painter().layout_no_wrap("·".to_owned(), font, color);
        let is_ready = self.written.as_ref().is_some_and(|written| {
            written.language == texts.language
                && written.theme == theme_version
                && written.width == width
                && Arc::ptr_eq(&written.witness, &witness)
        });
        if !is_ready {
            let writer = content::Writer {
                ui,
                texts,
                found,
                ecosystem: self.ecosystem,
                is_unfolded: &|group| self.is_unfolded(group),
                search: self.search.as_ref(),
                opened: &self.opened,
                width,
            };
            self.written = Some(Written {
                language: texts.language,
                theme: theme_version,
                width,
                witness,
                content: writer.write(&self.groups),
            });
        }
        let content = &self.written.as_ref()?.content;
        let field_texts = &texts.language.texts().fields;
        let behind = ui.painter().add(Shape::Noop);
        let shown = self
            .text
            .show(ui, id(), &content.text, &content.galley, field_texts);
        let origin = shown.origin.to_vec2();
        let link = |place: Place| {
            let (index, block) = content.block_at(place.row)?;
            let is_link = place.letter.is_some_and(|at| block.link.contains(&at));
            Some((index, is_link))
        };
        // RG-314 : un texte déplié se lit, il ne se clique pas.
        let hovered = shown.hovered.and_then(link);
        let hovered = hovered.filter(|&(index, _)| content.blocks[index].kind != Kind::Details);
        if hovered.is_some() {
            selectable_text::show_as_link(ui);
        }
        let hovered = hovered.map(|(index, _)| index);
        let shape = cards::behind(ui, content, origin, width, hovered);
        ui.painter().set(behind, shape);
        cards::show_marks(ui, content, origin);
        let letter = shown.hovered.and_then(|place| place.letter);
        // RG-513 : le point est à côté du texte.
        let pointer = ui.input(|input| input.pointer.hover_pos());
        let is_on_dot = letter.is_none()
            && pointer.is_some_and(|pointer| pointer.x < shown.origin.x + content::ID_LEFT);
        if let Some(index) = hovered
            && let Some(help) = self.help(texts, found, &content.blocks[index], letter, is_on_dot)
        {
            let parent = id().with("help");
            let tooltip =
                Tooltip::always_open(ui.ctx().clone(), ui.layer_id(), parent, shown.origin);
            tooltip.at_pointer().show(|ui| ui.label(help));
        }
        let (index, is_link) = shown.activated.and_then(link)?;
        match content.blocks[index].kind {
            Kind::Vulnerability { place, .. } if is_link => return Some(place),
            Kind::Vulnerability { place, .. } => {
                if !self.opened.remove(&place) {
                    self.opened.insert(place);
                }
            }
            Kind::Library { place, .. } => {
                self.turn(place);
            }
            // Un texte déplié se lit et se sélectionne : un clic ne le referme pas.
            Kind::Details => return None,
        }
        // Le curseur reste sur sa ligne : seul ce qui la suit change.
        self.written = None;
        ui.ctx().request_repaint();
        None
    }

    /// Ce que le texte ne dit pas, là où est la souris.
    fn help<'a>(
        &self,
        texts: &'a Texts,
        found: &'a [Vulnerability],
        block: &Block,
        letter: Option<usize>,
        is_on_dot: bool,
    ) -> Option<&'a str> {
        let is_on = |part: &Range<usize>| letter.is_some_and(|letter| part.contains(&letter));
        // RG-555 : ce que corrige la version proposée (RG-309).
        if is_on(&block.version) {
            return Some(match self.scope {
                Some(FixScope::All) => &texts.fixes_all_help,
                _ => &texts.fixes_visible_help,
            });
        }
        let Kind::Vulnerability {
            place, severity, ..
        } = block.kind
        else {
            return None;
        };
        // RG-554
        if is_on(&block.short_title) {
            return Some(&found[place].title);
        }
        // RG-513
        is_on_dot.then(|| texts.severity_name(severity))
    }
}

#[cfg(test)]
impl LibraryList {
    pub fn text(&self) -> &str {
        let written = self.written.as_ref();
        written.map_or("", |written| &written.content.text)
    }

    /// La place d'un morceau de texte, depuis le début du détail.
    pub fn area_of(&self, piece: &str) -> eframe::egui::Rect {
        let letters = self.letters_of(piece);
        letters[0].union(letters[letters.len() - 1])
    }

    /// La place du curseur avant chacune de ses lettres, puis après la dernière.
    pub fn letters_of(&self, piece: &str) -> Vec<eframe::egui::Rect> {
        let at = self.text().find(piece).expect("the text is shown");
        let start = self.text()[..at].chars().count();
        let written = self.written.as_ref().expect("laid out");
        let galley = &written.content.galley;
        let letters = start..=start + piece.chars().count();
        let place = |letter| galley.pos_from_cursor(eframe::egui::text::CCursor::new(letter));
        letters.map(place).collect()
    }
}

fn key(group: &LibraryGroup) -> (String, String) {
    (group.library.clone(), group.installed.clone())
}
