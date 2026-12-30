//! Les réglages de l'outil (RG-397, RG-398) et ses derniers choix (RG-388), dans la section
//! `[tools.notepad]` de `settings.toml`. Sans egui (RG-19).

use serde::{Deserialize, Serialize};

use super::{
    code_colors::CodeLanguage,
    code_indent::CodeIndent,
    shortcuts::HeldKey,
    style::{Highlight, TextColor},
    trash::Kept,
    visible_lines::SHORT_BLOCK,
};
use crate::core::i18n::MEGABYTE;

#[cfg(test)]
#[path = "settings_test.rs"]
mod settings_test;

/// RG-369 : la taille maximale d'une note, en Mo.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum SizeLimit {
    #[serde(rename = "1_mb")]
    One,
    #[serde(rename = "5_mb")]
    Five,
    #[serde(rename = "10_mb")]
    Ten,
    #[serde(rename = "50_mb")]
    Fifty,
    #[default]
    #[serde(rename = "none")]
    None,
}

impl SizeLimit {
    pub const ALL: [Self; 5] = [Self::One, Self::Five, Self::Ten, Self::Fifty, Self::None];

    pub fn megabytes(self) -> Option<usize> {
        match self {
            Self::One => Some(1),
            Self::Five => Some(5),
            Self::Ten => Some(10),
            Self::Fifty => Some(50),
            Self::None => None,
        }
    }

    pub fn bytes(self) -> Option<usize> {
        self.megabytes().map(|megabytes| megabytes * MEGABYTE)
    }
}

/// RG-434 : les lignes qu'un long bloc de code montre.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShortBlock {
    #[serde(rename = "10_lines")]
    Ten,
    #[default]
    #[serde(rename = "20_lines")]
    Twenty,
    #[serde(rename = "50_lines")]
    Fifty,
    #[serde(rename = "all")]
    All,
}

impl ShortBlock {
    pub const ALL: [Self; 4] = [Self::Ten, Self::Twenty, Self::Fifty, Self::All];

    pub fn lines(self) -> Option<usize> {
        match self {
            Self::Ten => Some(10),
            Self::Twenty => Some(SHORT_BLOCK),
            Self::Fifty => Some(50),
            Self::All => None,
        }
    }
}

/// Ces noms sont ceux du fichier : ils ne changent plus.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct NotepadSettings {
    pub last_color: TextColor,
    pub last_highlight: Highlight,
    pub last_language: CodeLanguage,
    /// RG-441
    pub last_indent: CodeIndent,
    pub shortcut_key: HeldKey,
    pub move_key: HeldKey,
    pub size_limit: SizeLimit,
    pub short_block: ShortBlock,
    /// RG-395 : la mise en forme pendant la frappe.
    pub converts_markdown: bool,
    pub trash_kept: Kept,
}

impl Default for NotepadSettings {
    fn default() -> Self {
        Self {
            last_color: TextColor::default(),
            last_highlight: Highlight::default(),
            last_language: CodeLanguage::default(),
            last_indent: CodeIndent::default(),
            shortcut_key: HeldKey::default(),
            move_key: HeldKey::default(),
            size_limit: SizeLimit::default(),
            short_block: ShortBlock::default(),
            converts_markdown: true,
            trash_kept: Kept::default(),
        }
    }
}
