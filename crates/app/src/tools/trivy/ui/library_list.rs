//! Le détail d'un résultat : les bibliothèques, repliables, et leurs vulnérabilités (RG-270 à RG-273,
//! RG-281, RG-312). Le contenu du texte est écrit dans `library_list/content.rs`.

use std::{collections::HashSet, sync::Arc};

use eframe::egui::{
    Align2, FontId, Galley, Id, Rect, ScrollArea, TextStyle, Ui, epaint::text::LayoutJob, pos2,
    text::TextWrapping, vec2,
};
use egui_phosphor::regular as icons;

use self::content::{Block, Content, Kind};
use super::severity_color;
use crate::{
    core::i18n::Language,
    tools::trivy::{
        domain::{
            library_groups::{self, FixScope, LibraryGroup, SeverityFilter},
            report::{Severity, Vulnerability},
            version::Ecosystem,
        },
        texts::Texts,
    },
    ui::components::selectable_text::{self, Place, SelectableText},
};

mod content;

/// Devant une bibliothèque : la place du triangle.
const CARET_WIDTH: f32 = 20.0;
/// Devant une vulnérabilité : la barre à la couleur de sa gravité.
const BAR_LEFT: f32 = 18.0;
const BAR_WIDTH: f32 = 4.0;
/// Entre la barre et le texte : le triangle (RG-314).
const INNER_CARET_LEFT: f32 = 28.0;
const INDENT: f32 = 46.0;
/// Au-dessus d'une bibliothèque, puis d'une vulnérabilité.
const GROUP_GAP: f32 = 10.0;
const LINE_GAP: f32 = 5.0;
/// Sous cette hauteur, c'est la page qui défile.
const MIN_HEIGHT: f32 = 160.0;

pub fn id() -> Id {
    Id::unique("trivy_library_list")
}

pub struct LibraryList {
    ecosystem: Ecosystem,
    pub filter: SeverityFilter,
    /// Par bibliothèque et version : le filtre peut changer leur place.
    folded: HashSet<(String, String)>,
    /// Les vulnérabilités dépliées, par leur place dans le résultat.
    opened: HashSet<usize>,
    groups: Vec<LibraryGroup>,
    scope: Option<FixScope>,
    written: Option<Written>,
    text: SelectableText,
}

/// Le texte affiché, refait seulement quand il change.
struct Written {
    language: Language,
    is_dark: bool,
    content: Content,
    /// Ce que rend egui, puis la même chose avec les retraits et les espaces.
    galleys: Option<(Arc<Galley>, Arc<Galley>)>,
}

impl LibraryList {
    pub fn new(ecosystem: Ecosystem) -> Self {
        Self {
            ecosystem,
            filter: SeverityFilter::default(),
            folded: HashSet::new(),
            opened: HashSet::new(),
            groups: Vec::new(),
            scope: None,
            written: None,
            text: SelectableText::default(),
        }
    }

    pub fn ecosystem(&self) -> Ecosystem {
        self.ecosystem
    }

    /// RG-274 : les vulnérabilités visibles avec le filtre, dans l'ordre affiché. Un groupe replié
    /// compte aussi.
    pub fn shown(&self) -> Vec<usize> {
        let shown = self.groups.iter().flat_map(|group| &group.shown);
        shown.copied().collect()
    }

    /// Faux si toutes les gravités présentes sont masquées.
    pub fn has_shown(&self) -> bool {
        !self.groups.is_empty()
    }

    pub fn are_all_folded(&self) -> bool {
        self.groups
            .iter()
            .all(|group| self.folded.contains(&key(group)))
    }

    pub fn fold_all(&mut self, ui: &Ui, folds: bool) {
        self.folded.clear();
        if folds {
            self.folded.extend(self.groups.iter().map(key));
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

    /// À appeler avant tout affichage : le réglage a pu changer.
    pub fn follow(&mut self, found: &[Vulnerability], scope: FixScope) {
        if self.scope != Some(scope) {
            self.scope = Some(scope);
            self.groups = library_groups::group(found, self.ecosystem, &self.filter, scope);
            self.written = None;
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
        let is_dark = ui.visuals().dark_mode;
        let is_ready = self.written.as_ref().is_some_and(|written| {
            written.language == texts.language && written.is_dark == is_dark
        });
        if !is_ready {
            let writer = content::Writer {
                texts,
                found,
                ecosystem: self.ecosystem,
                folded: &self.folded,
                opened: &self.opened,
            };
            self.written = Some(Written {
                language: texts.language,
                is_dark,
                content: writer.write(ui, &self.groups),
                galleys: None,
            });
        }
        let written = self.written.as_mut()?;
        let galley = written.lay_out(ui);
        let content = &written.content;
        let field_texts = &texts.language.texts().fields;
        let shown = self
            .text
            .show(ui, id(), &content.job.text, &galley, field_texts);
        show_margin(ui, content, &galley, shown.origin.to_vec2());
        let link = |place: Place| {
            let (index, block) = content.block_at(place.row)?;
            let is_link = place.letter.is_some_and(|at| block.link.contains(&at));
            Some((index, is_link))
        };
        if let Some((index, is_link)) = shown.hovered.and_then(link)
            // RG-314 : un texte déplié se lit, il ne se clique pas.
            && (is_link || !matches!(content.blocks[index].kind, Kind::Details { .. }))
        {
            selectable_text::show_as_link(ui);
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
                let key = key(&self.groups[place]);
                if !self.folded.remove(&key) {
                    self.folded.insert(key);
                }
            }
            // Un texte déplié se lit et se sélectionne : un clic ne le referme pas.
            Kind::Details { .. } => return None,
        }
        // Le curseur reste sur sa ligne : seul ce qui la suit change.
        self.written = None;
        ui.ctx().request_repaint();
        None
    }
}

#[cfg(test)]
impl LibraryList {
    pub fn text(&self) -> &str {
        let written = self.written.as_ref();
        written.map_or("", |written| &written.content.job.text)
    }

    /// La place d'un morceau de texte, depuis le début du détail.
    pub fn area_of(&self, piece: &str) -> Rect {
        let at = self.text().find(piece).expect("the text is shown");
        let letters = self.text()[..at].chars().count();
        let galleys = self.written.as_ref().and_then(|w| w.galleys.as_ref());
        let (_, galley) = galleys.expect("laid out");
        let place =
            |letter: usize| galley.pos_from_cursor(eframe::egui::text::CCursor::new(letter));
        place(letters).union(place(letters + piece.chars().count()))
    }
}

fn key(group: &LibraryGroup) -> (String, String) {
    (group.library.clone(), group.installed.clone())
}

impl Written {
    /// egui garde lui-même sa mise en page d'une image à l'autre, et la refait si les polices changent.
    fn lay_out(&mut self, ui: &Ui) -> Arc<Galley> {
        let job = LayoutJob {
            wrap: TextWrapping::wrap_at_width((ui.available_width() - INDENT).max(1.0)),
            ..self.content.job.clone()
        };
        let plain = ui.fonts_mut(|fonts| fonts.layout_job(job));
        if let Some((known, placed)) = &self.galleys
            && Arc::ptr_eq(known, &plain)
        {
            return Arc::clone(placed);
        }
        let placed = Arc::new(place_rows(&plain, &self.content));
        self.galleys = Some((plain, Arc::clone(&placed)));
        placed
    }
}

/// Ajoute les retraits et les espaces, qu'egui ne sait pas appliquer à un texte qui passe à la ligne.
fn place_rows(plain: &Galley, content: &Content) -> Galley {
    let mut galley = plain.clone();
    let mut down = 0.0;
    let mut start = 0;
    let mut last = None;
    let mut size = vec2(0.0, 0.0);
    let mut bounds = Rect::NOTHING;
    for row in &mut galley.rows {
        if let Some((index, block)) = content.block_at(start) {
            let (indent, gap) = match block.kind {
                Kind::Library { .. } => (CARET_WIDTH, GROUP_GAP),
                Kind::Vulnerability { .. } => (INDENT, LINE_GAP),
                Kind::Details { .. } => (INDENT, 0.0),
            };
            if last.is_some_and(|last| last != index) {
                down += gap;
            }
            last = Some(index);
            row.pos += vec2(indent, down);
        }
        start += row.char_count_including_newline().0;
        size = size.max(row.rect().max.to_vec2());
        bounds |= row.visuals.mesh_bounds.translate(row.pos.to_vec2());
    }
    galley.rect = Rect::from_min_size(pos2(0.0, 0.0), size);
    galley.mesh_bounds = bounds;
    galley
}

/// Les triangles et les barres : dessinés à côté du texte, ils ne sont pas copiés avec lui.
fn show_margin(ui: &Ui, content: &Content, galley: &Galley, origin: eframe::egui::Vec2) {
    let visible = ui.clip_rect();
    let font = FontId::proportional(ui.text_style_height(&TextStyle::Small));
    let mut areas: Vec<Option<Rect>> = vec![None; content.blocks.len()];
    let mut start = 0;
    for row in &galley.rows {
        if let Some((index, _)) = content.block_at(start) {
            let area = row.rect().translate(origin);
            areas[index] = Some(areas[index].map_or(area, |known| known.union(area)));
        }
        start += row.char_count_including_newline().0;
    }
    let left = origin.x;
    let is_visible = |area: &Rect| area.y_range().intersects(visible.y_range());
    let blocks = content.blocks.iter().zip(areas);
    for (Block { kind, .. }, area) in blocks.filter_map(|(block, area)| Some((block, area?))) {
        if !is_visible(&area) {
            continue;
        }
        let caret = |left: f32, is_open: bool| {
            let icon = if is_open {
                icons::CARET_DOWN
            } else {
                icons::CARET_RIGHT
            };
            let height = ui.text_style_height(&TextStyle::Body);
            let place = pos2(left, area.top() + height / 2.0);
            let color = ui.visuals().text_color();
            let painter = ui.painter();
            painter.text(place, Align2::LEFT_CENTER, icon, font.clone(), color);
        };
        let bar = |severity: Severity| {
            let x = left + BAR_LEFT..=left + BAR_LEFT + BAR_WIDTH;
            let bar = Rect::from_x_y_ranges(x, area.y_range());
            let color = severity_color::color(ui, severity);
            ui.painter().rect_filled(bar, 0.0, color);
        };
        match *kind {
            Kind::Library { is_folded, .. } => caret(left, !is_folded),
            Kind::Vulnerability {
                severity,
                is_opened,
                ..
            } => {
                bar(severity);
                caret(left + INNER_CARET_LEFT, is_opened);
            }
            Kind::Details { severity } => bar(severity),
        }
    }
}
