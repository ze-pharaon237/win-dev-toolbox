//! Un champ de texte : modifiable, ou en lecture seule quand il est trop gros (RG-125, RG-143).
//! Ses parties ont chacune leur fichier dans `text_field/`.

use std::ops::Range;

use eframe::egui::{Frame, Id, Margin, Sense, StrokeKind, TextStyle, Ui, UiBuilder, vec2};

use crate::core::i18n::{FieldTexts, KILOBYTE};
use {
    colors::ReadLines,
    history::{Edit, History},
    line_bubble::ICON_WIDTH,
    line_numbers::count_breaks,
    paste::Paste,
    rows::{Changed, Rows},
    selection::Selection,
};

pub use {
    colors::{Colors, Pieces},
    line_bubble::Bubble,
};

mod colors;
mod context_menu;
mod history;
mod keyboard;
mod line_bubble;
pub mod line_numbers;
mod mouse;
mod paste;
mod rows;
mod selection;
mod visible_rows;

#[cfg(test)]
#[path = "editing_test.rs"]
mod editing_test;
#[cfg(test)]
#[path = "text_field_test.rs"]
mod text_field_test;

/// RG-125 : au-delà, un texte s'ouvre en lecture seule. Plus bas dans les tests : dessiner un texte de
/// cette taille à chaque image prend trop de temps sans optimisation (fix-0008).
pub const EDIT_LIMIT: usize = if cfg!(test) { 16 } else { 250 } * KILOBYTE;

const PADDING: Margin = Margin::same(8);
const RADIUS: u8 = 6;

/// D'où vient un changement : un JSON collé est mis en forme, pas un JSON tapé (RG-113).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    Typed,
    Pasted,
}

#[derive(Default)]
pub struct TextField {
    text: String,
    /// Augmente à chaque changement.
    revision: u64,
    /// RG-630 : où commence chaque rangée affichée.
    rows: Option<Rows>,
    selection: Selection,
    /// Le curseur est au bout d'une rangée coupée, et non au début de la suivante : c'est le même endroit
    /// du texte.
    is_at_row_end: bool,
    /// La colonne visée par `↑` et `↓`, même à travers une rangée plus courte.
    wanted_x: Option<f32>,
    /// Le curseur doit être ramené à l'écran.
    follows_cursor: bool,
    /// La souris est en train de sélectionner.
    is_selecting: bool,
    /// La sélection est une saisie composée qui n'est pas encore validée.
    is_composing: bool,
    /// L'heure de la dernière action, pour le clignotement du curseur.
    acted_at: f64,
    /// RG-505 : les couleurs déjà lues.
    read_lines: ReadLines,
    /// RG-155 : le nombre de retours à la ligne.
    line_breaks: usize,
    /// RG-143, RG-150 : mon choix avec le cadenas. Sans choix, la taille décide (RG-125).
    is_locked: Option<bool>,
    /// Le dernier collage a remplacé tout le texte.
    pub was_replaced: bool,
    /// RG-118 : le texte que ce collage a remplacé, si l'outil le demande.
    previous: Option<String>,
    /// RG-100 : le dernier collage a été refusé.
    pub too_long: bool,
    /// RG-149 : le clavier revient au champ à l'image qui suit un choix dans le menu.
    takes_focus: bool,
    is_menu_open: bool,
    /// RG-158 : créé par l'outil. Un texte collé le remplace.
    is_placeholder: bool,
    /// RG-149 : « Couper » choisi dans le menu, fait à l'image suivante.
    cuts: bool,
    /// RG-629
    history: History,
}

/// Ce que je peux faire du texte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    Editable,
    /// RG-72 : pas modifiable, mais on peut coller un autre texte à la place.
    Replaceable,
    ReadOnly,
}

pub struct Options<'a> {
    pub id: Id,
    /// Le titre du bloc.
    pub title: Id,
    pub title_text: &'a str,
    pub access: Access,
    pub texts: &'a FieldTexts,
    /// Taille maximale d'un texte collé, en octets.
    pub limit: usize,
    /// Une seule ligne : un retour à la ligne collé devient une espace.
    pub is_single_line: bool,
    /// fix-0003 : une ligne pleine se coupe à n'importe quel caractère. Sinon, egui préfère couper après un
    /// signe, comme le point d'un token.
    pub cuts_anywhere: bool,
    /// RG-509 : une ligne n'est jamais coupée. Le champ défile aussi en largeur.
    pub keeps_lines: bool,
    /// RG-497 : sans cadre, le texte est directement sur la carte de son bloc.
    pub is_bare: bool,
    /// RG-504, RG-505
    pub colors: Colors<'a>,
    /// RG-155 : numéros de ligne à gauche.
    pub has_numbers: bool,
    /// RG-128 : garde une place devant chaque ligne pour l'icône d'une date non valable.
    pub has_icons: bool,
    /// RG-86 : des points à la place des lettres.
    pub is_masked: bool,
    /// RG-86 : affiché à la place du texte, qui se copie et se remplace toujours.
    pub summary: Option<&'a str>,
    /// Ce qui s'ajoute au bout ou devant une ligne, d'après le texte affiché.
    pub bubbles: &'a dyn Fn(&str) -> Vec<Bubble>,
    /// RG-118 : retient le texte remplacé par un collage.
    pub keeps_previous: bool,
}

impl<'a> Options<'a> {
    /// Un champ modifiable, sans rien de particulier. `title` est l'identifiant du titre du bloc.
    pub fn new(
        id: Id,
        title: Id,
        title_text: &'a str,
        texts: &'a FieldTexts,
        limit: usize,
    ) -> Self {
        Self {
            id,
            title,
            title_text,
            access: Access::Editable,
            texts,
            limit,
            is_single_line: false,
            cuts_anywhere: false,
            keeps_lines: false,
            is_bare: false,
            colors: Colors::None,
            has_numbers: false,
            has_icons: false,
            is_masked: false,
            summary: None,
            bubbles: &|_| Vec::new(),
            keeps_previous: false,
        }
    }
}

/// La hauteur d'un champ qui montre une seule ligne.
pub fn line_height(ui: &Ui) -> f32 {
    ui.text_style_height(&TextStyle::Monospace) + PADDING.sum().y
}

/// La hauteur d'un texte sans cadre, avec ses numéros de ligne, de une à `most` lignes, coupé à la largeur
/// du champ (RG-502, RG-738).
pub fn text_height(ui: &Ui, text: &str, most: usize) -> f32 {
    let numbers = line_numbers::width(ui, line_numbers::count_breaks(text) + 1);
    let columns = columns(ui, ui.available_width() - numbers.ceil());
    let rows = text
        .split('\n')
        .map(|line| line.len().div_ceil(columns).max(1));
    let rows = rows.take(most).sum::<usize>().min(most);
    rows as f32 * ui.text_style_height(&TextStyle::Monospace)
}

/// Combien de caractères tiennent sur une ligne, barre de défilement comprise.
fn columns(ui: &Ui, width: f32) -> usize {
    (((width - bar_width(ui)) / letter_width(ui)) as usize).max(1)
}

/// RG-510 : la largeur d'un champ sans cadre qui montre des lignes de `letters` caractères et `lines`
/// numéros de ligne, sans défiler en largeur.
pub fn width_for(ui: &Ui, letters: usize, lines: usize) -> f32 {
    let numbers = line_numbers::width(ui, lines).ceil();
    (letters as f32 * letter_width(ui) + numbers + bar_width(ui)).ceil()
}

fn letter_width(ui: &Ui) -> f32 {
    let font = TextStyle::Monospace.resolve(ui.style());
    ui.fonts_mut(|fonts| fonts.glyph_width(&font, '0')).max(1.0)
}

fn bar_width(ui: &Ui) -> f32 {
    ui.spacing().scroll.bar_width + ui.spacing().scroll.bar_inner_margin
}

/// La place d'un champ d'une ligne, au milieu d'autres éléments. Un champ prend toute la place de son
/// `Ui`.
pub fn one_line(ui: &mut Ui, width: f32) -> Ui {
    let size = vec2(width, line_height(ui));
    let (area, _) = ui.allocate_exact_size(size, Sense::hover());
    ui.new_child(UiBuilder::new().max_rect(area))
}

impl TextField {
    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn is_blank(&self) -> bool {
        self.text.trim_start().is_empty()
    }

    pub fn is_large(&self) -> bool {
        self.text.len() > EDIT_LIMIT
    }

    /// RG-125, RG-150
    pub fn is_locked(&self) -> bool {
        self.is_locked.unwrap_or_else(|| self.is_large())
    }

    pub fn toggle_lock(&mut self) {
        self.is_locked = Some(!self.is_locked());
    }

    /// RG-143 : mon choix, retenu avec la page.
    pub fn lock(&self) -> Option<bool> {
        self.is_locked
    }

    /// RG-143 : sans choix, il est redemandé.
    pub fn set_lock(&mut self, lock: Option<bool>) {
        self.is_locked = lock;
    }

    /// Change à chaque modification du texte.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn take_previous(&mut self) -> Option<String> {
        self.previous.take()
    }

    /// RG-629 : ce que `Ctrl` + `Z` garde en mémoire, en octets.
    pub fn undo_memory(&self) -> usize {
        self.history.memory()
    }

    /// RG-622 : le texte ne change pas, mais rien de ce qui est déjà fait ne s'annule plus.
    pub fn forget_undo(&mut self) {
        self.history = History::default();
    }

    /// RG-98 : vide le champ, historique d'annulation compris.
    pub fn erase(&mut self) {
        *self = Self {
            revision: self.revision + 1,
            ..Self::default()
        };
    }

    pub fn set(&mut self, text: String) {
        if self.text != text {
            let edit = Edit::between(&self.text, &text);
            let changed = edit.changed();
            self.history.changed_outside(edit, &self.text);
            self.text = text;
            // RG-634 : un texte calculé a jusqu'à deux fois la place qu'il lui faut.
            self.text.shrink_to_fit();
            self.follow(changed);
        }
    }

    /// Ce qui est sélectionné, en octets.
    #[cfg(test)]
    pub fn selected(&self) -> Range<usize> {
        self.selection.range()
    }

    pub fn is_placeholder(&self) -> bool {
        self.is_placeholder
    }

    pub fn mark_as_placeholder(&mut self) {
        self.is_placeholder = true;
    }

    /// Remplace une partie du texte. Le curseur est à placer ensuite.
    fn replace(&mut self, part: Range<usize>, new: &str) -> Edit {
        let edit = Edit {
            start: part.start,
            added: new.len(),
            removed: self.text[part.clone()].to_owned(),
        };
        if part.is_empty() && new.is_empty() {
            return edit;
        }
        self.text.replace_range(part, new);
        self.follow(edit.changed());
        edit
    }

    /// Le texte vient de changer à cet endroit.
    fn follow(&mut self, changed: Changed) {
        self.is_placeholder = false;
        self.revision += 1;
        self.line_breaks = count_breaks(&self.text);
        self.selection.stay_inside(&self.text);
        if let Some(rows) = &mut self.rows
            && !rows.wait_for(changed)
        {
            // Deux changements depuis la dernière image : tout est à recalculer.
            self.rows = None;
        }
        // La mémoire d'un gros texte supprimé est rendue tout de suite.
        if self.text.capacity() / 2 > self.text.len() + KILOBYTE {
            self.text.shrink_to_fit();
        }
    }

    /// La place à gauche du texte : l'icône, puis le numéro de ligne.
    fn gutter(&self, ui: &Ui, options: &Options<'_>) -> Margin {
        let mut width = 0.0;
        if options.has_icons {
            width += ICON_WIDTH;
        }
        if options.has_numbers {
            width += line_numbers::width(ui, self.line_breaks + 1);
        }
        Margin {
            left: width.ceil() as i8,
            ..Margin::ZERO
        }
    }

    /// Affiche le champ dans toute la place restante.
    pub fn show(&mut self, ui: &mut Ui, options: &Options<'_>) -> Option<Change> {
        let is_read_only = |field: &Self| {
            options.access != Access::Editable || options.summary.is_some() || field.is_locked()
        };
        // Pas pendant le clic lui-même : egui retire le clavier au champ quand on clique ailleurs.
        if self.takes_focus && !ui.input(|input| input.pointer.any_click()) {
            self.takes_focus = false;
            ui.memory_mut(|memory| memory.request_focus(options.id));
        }
        let paste = self.take_paste(ui, options, is_read_only(self));
        let has_focus = ui.memory(|memory| memory.has_focus(options.id));
        let widgets = &ui.visuals().widgets;
        let stroke = if has_focus {
            widgets.active.bg_stroke
        } else {
            widgets.inactive.bg_stroke
        };
        let area = ui.available_rect_before_wrap();
        let padding = if options.is_bare {
            Margin::ZERO
        } else {
            let fill = ui.visuals().extreme_bg_color;
            ui.painter()
                .rect(area, RADIUS, fill, stroke, StrokeKind::Inside);
            PADDING
        };
        let changed = Frame::new()
            .inner_margin(padding)
            .show(ui, |ui| self.show_rows(ui, options, !is_read_only(self)))
            .inner;
        if changed {
            self.too_long = false;
        }
        match paste {
            Paste::Applied => Some(Change::Pasted),
            Paste::LeftToEditor if changed => Some(Change::Pasted),
            _ => changed.then_some(Change::Typed),
        }
    }
}
