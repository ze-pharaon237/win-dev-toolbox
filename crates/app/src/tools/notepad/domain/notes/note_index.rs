//! `session/notes/index.json` : où j'en étais (RG-355), les épingles et les dates de suppression. Refait à
//! partir des notes s'il manque (ADR 0040). Sans egui (RG-19).

use std::collections::BTreeMap;

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::tools::notepad::domain::text::note_text::Place;

/// Le numéro d'une note, et de son fichier.
pub type NoteId = u32;

/// RG-355 : où j'en étais dans une note.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Position {
    pub cursor_line: usize,
    pub cursor_at: usize,
    /// La première ligne affichée.
    pub top_line: usize,
}

impl Position {
    pub fn cursor(self) -> Place {
        Place::new(self.cursor_line, self.cursor_at)
    }
}

/// L'onglet d'une note ouverte.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tab {
    pub id: NoteId,
    #[serde(default)]
    pub position: Position,
}

/// Ces noms sont ceux du fichier : ils ne changent plus.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Index {
    pub shown: Option<NoteId>,
    pub tabs: Vec<Tab>,
    /// RG-415 : dans l'ordre d'épinglage.
    pub pins: Vec<NoteId>,
    /// RG-578 : l'ordre de « Toutes ». Vide jusqu'à la version 0.32.1.
    pub order: Vec<NoteId>,
    /// RG-363
    pub removed: BTreeMap<NoteId, NaiveDate>,
    /// RG-445 : le chemin des fichiers modifiés sur place.
    pub outside: BTreeMap<NoteId, String>,
    pub is_panel_hidden: bool,
    /// RG-574 : les groupes repliés.
    pub is_open_folded: bool,
    pub is_all_folded: bool,
    /// RG-590 : en points.
    pub panel_width: Option<u16>,
    /// Jusqu'à la version 0.32.1 : en millièmes de la largeur. Lue, jamais écrite.
    #[serde(skip_serializing)]
    pub panel_size: Option<u16>,
    /// Jusqu'à la version 0.19.0 : la position de la seule note, avant les onglets. Lue, jamais écrite.
    #[serde(skip_serializing)]
    pub position: Position,
}

impl Index {
    /// Un fichier absent ou abîmé vaut un index vide.
    pub fn read(bytes: Option<Vec<u8>>) -> Self {
        let index = bytes.and_then(|bytes| serde_json::from_slice(&bytes).ok());
        let mut index: Self = index.unwrap_or_default();
        let position = std::mem::take(&mut index.position);
        if let Some(id) = index.shown.filter(|_| index.tabs.is_empty()) {
            index.tabs.push(Tab { id, position });
        }
        index
    }
}
