//! Ce qu'est une ligne de la note : un texte, un titre d'accordéon, une tâche, une puce, une
//! citation ou une ligne de code (RG-323). Sans egui (RG-19).

use std::sync::Arc;

use chrono::NaiveDate;

use super::{block_height::BlockHeight, code_indent::CodeIndent};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum LineKind {
    #[default]
    Text,
    Accordion(Accordion),
    Task {
        is_done: bool,
    },
    Bullet,
    /// RG-438
    Quote,
    Code(CodeLine),
}

/// Le titre d'un accordéon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Accordion {
    /// RG-337 : retenu avec la note.
    pub is_open: bool,
    /// RG-341 : seulement pour ceux d'« Aujourd'hui » et de sa flèche.
    pub date: Option<NaiveDate>,
}

/// Une ligne d'un bloc de code. Des lignes de code qui se suivent forment un seul bloc.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CodeLine {
    /// RG-342, RG-378 : tel qu'écrit dans le fichier. Vide pour un texte brut.
    pub language: Option<Arc<str>>,
    /// RG-441
    pub indent: CodeIndent,
    /// Sépare deux blocs qui se touchent.
    pub starts_block: bool,
    /// RG-671 : sur la première ligne d'un bloc, affiché en entier. Pas écrit dans le fichier.
    pub is_expanded: bool,
    /// RG-671 : sur la première ligne d'un bloc, sa hauteur en lignes. Sans choix, celle du réglage.
    pub height: Option<BlockHeight>,
    /// RG-676 : sur la première ligne d'un bloc, sa case « Réduire en écrivant ailleurs ».
    pub reduces: bool,
}

impl LineKind {
    pub const TASK: Self = Self::Task { is_done: false };
    pub const ACCORDION: Self = Self::Accordion(Accordion {
        is_open: true,
        date: None,
    });
    /// Un nouveau bloc de texte brut.
    pub const CODE: Self = Self::Code(CodeLine {
        language: None,
        indent: CodeIndent::Four,
        starts_block: true,
        is_expanded: false,
        height: None,
        reduces: false,
    });

    /// RG-333 : d'autres lignes peuvent être placées dessous.
    pub fn is_container(&self) -> bool {
        matches!(self, Self::Accordion(_) | Self::Task { .. } | Self::Bullet)
    }

    pub fn is_code(&self) -> bool {
        matches!(self, Self::Code(_))
    }

    pub fn is_closed(&self) -> bool {
        matches!(self, Self::Accordion(accordion) if !accordion.is_open)
    }

    /// RG-335 : celui de la ligne que crée `Entrée`.
    pub fn next(&self) -> Self {
        match self {
            Self::Text | Self::Accordion(_) => Self::Text,
            Self::Task { .. } => Self::TASK,
            Self::Bullet => Self::Bullet,
            Self::Quote => Self::Quote,
            Self::Code(code) => Self::Code(CodeLine {
                language: code.language.clone(),
                indent: code.indent,
                ..CodeLine::default()
            }),
        }
    }
}
