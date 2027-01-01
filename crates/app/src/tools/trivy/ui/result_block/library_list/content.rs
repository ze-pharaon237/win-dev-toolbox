//! Le texte du détail, avec ses couleurs et ses colonnes, et ce que désigne chacune de ses parties
//! (RG-271, RG-273, RG-512 à RG-514). Les lignes d'une bibliothèque sont écrites dans `library_line.rs`,
//! celles d'une vulnérabilité dans `vulnerability_line.rs`.

use std::{collections::HashSet, mem, ops::Range, sync::Arc};

use eframe::egui::{Align, FontId, FontSelection, Galley, Rangef, TextStyle, Ui, text::TextFormat};

use super::lines::{self, Line, Piece};
use crate::{
    tools::trivy::{
        domain::results::{
            library_groups::LibraryGroup,
            report::{Severity, Vulnerability},
            text_search::TextSearch,
            version::Ecosystem,
        },
        texts::Texts,
        themes,
    },
    ui::{
        style,
        theme::{self, Color},
    },
};

/// Une vraie flèche, et non une icône : elle se copie avec le texte. Segoe UI l'a, mais pas la police
/// intégrée qui la remplace (ADR 0005).
const ARROW: char = '→';
const PLAIN_ARROW: &str = "->";
/// Entre deux colonnes, dans le texte copié.
pub(super) const BETWEEN: &str = "  ";

/// La pastille de la gravité, puis le nom de la bibliothèque.
pub const PILL_LEFT: f32 = 34.0;
pub const PILL_WIDTH: f32 = 78.0;
/// L'identifiant d'une vulnérabilité, après son point.
pub const ID_LEFT: f32 = 52.0;
const ID_WIDTH: f32 = 128.0;
pub(super) const COLUMN_GAP: f32 = 16.0;
/// Un nom ou un titre passe à la ligne, mais jamais lettre par lettre.
pub(super) const LEAST_TEXT: f32 = 120.0;
/// À droite de la carte.
pub(super) const RIGHT: f32 = 14.0;

pub(super) const LIBRARY_PADDING: f32 = 9.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// `place` : dans la liste des groupes.
    Library {
        place: usize,
        worst: Severity,
        is_folded: bool,
    },
    /// `place` : dans le résultat.
    Vulnerability {
        place: usize,
        severity: Severity,
        is_opened: bool,
    },
    /// Ce qu'une vulnérabilité dépliée montre en plus.
    Details,
}

/// Une partie du texte, sur une ou plusieurs lignes.
pub struct Block {
    pub kind: Kind,
    /// Son premier caractère.
    start: usize,
    /// RG-273 : les caractères de l'identifiant. Vide s'il n'a pas de lien.
    pub link: Range<usize>,
    /// RG-514 : les caractères de la version à installer, et le fond derrière elle.
    pub version: Range<usize>,
    pub badge: Option<Rangef>,
    /// RG-554 : les caractères du titre, s'il lui manque un début.
    pub short_title: Range<usize>,
    first_line: usize,
}

pub struct Content {
    pub text: String,
    pub galley: Arc<Galley>,
    pub blocks: Vec<Block>,
    /// La hauteur de chaque ligne.
    heights: Vec<Rangef>,
}

impl Content {
    /// La partie qui contient ce caractère, et sa place.
    pub fn block_at(&self, letter: usize) -> Option<(usize, &Block)> {
        let after = self.blocks.partition_point(|block| block.start <= letter);
        let index = after.checked_sub(1)?;
        Some((index, &self.blocks[index]))
    }

    /// La hauteur de sa première ligne : son triangle et son point y sont centrés.
    pub fn first_line(&self, index: usize) -> Rangef {
        self.heights[self.blocks[index].first_line]
    }

    /// Celle de sa version, à droite.
    pub fn last_line(&self, index: usize) -> Rangef {
        self.heights[self.end(index) - 1]
    }

    /// La ligne qui la suit.
    fn end(&self, index: usize) -> usize {
        let next = self.blocks.get(index + 1).map(|block| block.first_line);
        next.unwrap_or(self.heights.len())
    }

    /// Du haut de cette partie au bas de cette autre.
    pub fn span(&self, first: usize, last: usize) -> Rangef {
        Rangef::new(self.first_line(first).min, self.last_line(last).max)
    }
}

pub struct Writer<'a> {
    pub ui: &'a Ui,
    pub texts: &'a Texts,
    pub found: &'a [Vulnerability],
    pub ecosystem: Ecosystem,
    pub is_unfolded: &'a dyn Fn(&LibraryGroup) -> bool,
    /// RG-553 : à surligner.
    pub search: Option<&'a TextSearch>,
    pub opened: &'a HashSet<usize>,
    /// Celle des cartes.
    pub width: f32,
}

/// Le texte en cours d'écriture. `letters` : son nombre de caractères.
#[derive(Default)]
pub(super) struct Draft {
    pub lines: Vec<Line>,
    pub blocks: Vec<Block>,
    pub letters: usize,
}

impl Draft {
    pub fn start(&mut self, kind: Kind) -> &mut Block {
        self.blocks.push(Block {
            kind,
            start: self.letters,
            link: 0..0,
            version: 0..0,
            badge: None,
            short_title: 0..0,
            first_line: self.lines.len(),
        });
        let last = self.blocks.len() - 1;
        &mut self.blocks[last]
    }

    pub fn add(&mut self, line: Line) {
        self.letters += line.text().chars().count();
        self.lines.push(line);
    }
}

impl Writer<'_> {
    pub fn write(&self, groups: &[LibraryGroup]) -> Content {
        let mut draft = Draft::default();
        // La même colonne partout, même pour un identifiant plus long que les autres.
        let shown = groups.iter().flat_map(|group| &group.shown);
        let ids = shown.map(|&place| self.width_of(&self.found[place].id, &self.format()));
        let title_left = ID_LEFT + ids.fold(ID_WIDTH, f32::max) + COLUMN_GAP;
        for (place, group) in groups.iter().enumerate() {
            let is_folded = !(self.is_unfolded)(group);
            self.write_library(&mut draft, place, group, is_folded);
            if !is_folded {
                for &place in &group.shown {
                    self.write_vulnerability(&mut draft, place, title_left);
                }
            }
        }
        if let Some(last) = draft.lines.last_mut() {
            last.ends = false;
        }
        let (text, galley, heights) = lines::assemble(self.ui, &draft.lines);
        Content {
            text,
            galley,
            blocks: draft.blocks,
            heights,
        }
    }

    pub(super) fn width_of(&self, text: &str, format: &TextFormat) -> f32 {
        lines::width(self.ui, text, format)
    }

    pub(super) fn format(&self) -> TextFormat {
        TextFormat {
            font_id: FontSelection::from(TextStyle::Body).resolve(self.ui.style()),
            color: self.ui.visuals().text_color(),
            valign: Align::Center,
            ..TextFormat::default()
        }
    }

    pub(super) fn colored(&self, color: Color) -> TextFormat {
        TextFormat {
            color,
            ..self.format()
        }
    }

    pub(super) fn weak(&self) -> TextFormat {
        self.colored(self.ui.visuals().weak_text_color())
    }

    pub(super) fn bold(&self, color: Color) -> TextFormat {
        let format = self.colored(color);
        let font_id = FontId::new(format.font_id.size, style::bold());
        TextFormat { font_id, ..format }
    }

    pub(super) fn small(&self, format: TextFormat) -> TextFormat {
        let size = TextStyle::Small.resolve(self.ui.style()).size;
        let font_id = FontId::new(size, format.font_id.family.clone());
        TextFormat { font_id, ..format }
    }

    pub(super) fn arrow(&self) -> String {
        let font = self.format().font_id;
        let has_arrow = self.ui.fonts_mut(|fonts| fonts.has_glyph(&font, ARROW));
        if has_arrow {
            ARROW.to_string()
        } else {
            PLAIN_ARROW.to_owned()
        }
    }

    /// RG-553 : ce qui est cherché, dans tout le texte : il peut être à cheval sur deux lignes.
    pub(super) fn searched_in(&self, text: &str) -> Vec<Range<usize>> {
        let found = self.search.map(|search| search.found_in(text));
        found.unwrap_or_default()
    }

    /// Le morceau, coupé autour de ce qui est cherché. `start` : sa place dans le texte entier.
    pub(super) fn marked(&self, piece: Piece, start: usize, found: &[Range<usize>]) -> Vec<Piece> {
        let letters: Vec<char> = piece.text.chars().collect();
        let inside = |at: usize| at.saturating_sub(start).min(letters.len());
        let mark = theme::tool_color(self.ui.visuals(), themes::FOUND);
        let mut pieces = Vec::new();
        let mut left = piece.left;
        let mut add = |range: Range<usize>, is_found: bool| {
            if range.is_empty() {
                return;
            }
            let mut format = piece.format.clone();
            if is_found {
                format.background = mark;
            }
            pieces.push(Piece {
                text: letters[range].iter().collect(),
                format,
                // Seul le premier a une place : les autres le suivent.
                left: mem::take(&mut left),
            });
        };
        let mut at = 0;
        for range in found {
            let range = inside(range.start)..inside(range.end);
            add(at..range.start, false);
            at = range.end;
            add(range, true);
        }
        add(at..letters.len(), false);
        pieces
    }
}
