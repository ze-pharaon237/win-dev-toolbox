//! Les réglages de l'outil (RG-397, RG-398) et ses derniers choix (RG-388), dans la section
//! `[tools.notepad]` de `settings.toml`. Sans egui (RG-19).

use serde::{Deserialize, Serialize};

use super::{
    default_styles::{DefaultStyles, TitleLooks},
    editing::days_order::DaysOrder,
    notes::trash::Kept,
    shortcuts::HeldKey,
    text::{
        block_height::BlockHeight,
        code_indent::CodeIndent,
        style::{Highlight, TextColor},
    },
};
use crate::core::{code_colors::CodeLanguage, i18n::MEGABYTE, zoom};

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

/// RG-459 : le texte des notes ouvertes gardé en mémoire (RG-353), en Mo.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum MemoryLimit {
    #[serde(rename = "10_mb")]
    Ten,
    #[default]
    #[serde(rename = "20_mb")]
    Twenty,
    #[serde(rename = "50_mb")]
    Fifty,
    #[serde(rename = "100_mb")]
    Hundred,
    #[serde(rename = "none")]
    None,
}

impl MemoryLimit {
    pub const ALL: [Self; 5] = [
        Self::Ten,
        Self::Twenty,
        Self::Fifty,
        Self::Hundred,
        Self::None,
    ];

    pub fn megabytes(self) -> Option<usize> {
        match self {
            Self::Ten => Some(10),
            Self::Twenty => Some(20),
            Self::Fifty => Some(50),
            Self::Hundred => Some(100),
            Self::None => None,
        }
    }

    pub fn bytes(self) -> Option<usize> {
        self.megabytes().map(|megabytes| megabytes * MEGABYTE)
    }
}

/// RG-567 : au-delà de ce délai, une note déverrouillée redemande le PIN.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PinDelay {
    #[serde(rename = "1_hour")]
    Hour,
    #[serde(rename = "4_hours")]
    FourHours,
    #[serde(rename = "8_hours")]
    EightHours,
    #[default]
    #[serde(rename = "1_day")]
    Day,
    #[serde(rename = "2_days")]
    TwoDays,
    #[serde(rename = "7_days")]
    Week,
    #[serde(rename = "30_days")]
    Month,
}

impl PinDelay {
    pub const ALL: [Self; 7] = [
        Self::Hour,
        Self::FourHours,
        Self::EightHours,
        Self::Day,
        Self::TwoDays,
        Self::Week,
        Self::Month,
    ];

    pub fn hours(self) -> u32 {
        match self {
            Self::Hour => 1,
            Self::FourHours => 4,
            Self::EightHours => 8,
            Self::Day => 24,
            Self::TwoDays => 48,
            Self::Week => 7 * 24,
            Self::Month => 30 * 24,
        }
    }

    pub fn seconds(self) -> f64 {
        f64::from(self.hours()) * 3600.0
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
    pub short_block: BlockHeight,
    /// RG-395 : la mise en forme pendant la frappe.
    pub converts_markdown: bool,
    pub trash_kept: Kept,
    /// RG-450 : l'enregistrement automatique des notes, puis des fichiers modifiés sur place.
    pub saves_notes: bool,
    pub saves_files: bool,
    pub memory_limit: MemoryLimit,
    /// RG-461 : au-delà de cette limite, une note non enregistrée reste en mémoire.
    pub keeps_unsaved: bool,
    pub pin_delay: PinDelay,
    /// RG-785 : le dernier ordre appliqué.
    pub days_order: DaysOrder,
    /// RG-687 : le zoom de la note, en pour cent.
    #[serde(deserialize_with = "zoom::read_note")]
    pub zoom: u16,
    /// RG-677, RG-690. En dernier : le format TOML veut les sections après les valeurs simples.
    pub default_styles: DefaultStyles,
    pub titles: TitleLooks,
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
            short_block: BlockHeight::default(),
            converts_markdown: true,
            trash_kept: Kept::default(),
            saves_notes: true,
            saves_files: true,
            memory_limit: MemoryLimit::default(),
            keeps_unsaved: true,
            pin_delay: PinDelay::default(),
            days_order: DaysOrder::default(),
            zoom: zoom::PLAIN,
            default_styles: DefaultStyles::default(),
            titles: TitleLooks::default(),
        }
    }
}
