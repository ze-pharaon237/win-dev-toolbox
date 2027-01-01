//! Le retrait dans un bloc de code (RG-441). Sans egui (RG-19). Les places sont en octets.

use serde::{Deserialize, Serialize};

/// Ce que `Tab` écrit. Ces noms sont ceux des fichiers : ils ne changent plus.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CodeIndent {
    #[serde(rename = "1")]
    One,
    #[serde(rename = "2")]
    Two,
    #[serde(rename = "3")]
    Three,
    #[default]
    #[serde(rename = "4")]
    Four,
    #[serde(rename = "8")]
    Eight,
    #[serde(rename = "tab")]
    Tabulation,
}

impl CodeIndent {
    pub const ALL: [Self; 6] = [
        Self::One,
        Self::Two,
        Self::Three,
        Self::Four,
        Self::Eight,
        Self::Tabulation,
    ];

    pub fn written(self) -> &'static str {
        match self {
            Self::One => "1",
            Self::Two => "2",
            Self::Three => "3",
            Self::Four => "4",
            Self::Eight => "8",
            Self::Tabulation => "tab",
        }
    }

    pub fn find(written: &str) -> Option<Self> {
        let mut all = Self::ALL.into_iter();
        all.find(|indent| indent.written() == written)
    }

    /// Un retrait entier.
    pub fn text(self) -> &'static str {
        match self {
            Self::One => " ",
            Self::Two => "  ",
            Self::Three => "   ",
            Self::Four => "    ",
            Self::Eight => "        ",
            Self::Tabulation => "\t",
        }
    }

    /// Combien d'espaces font un retrait. Un code en tabulations peut en contenir.
    pub fn width(self) -> usize {
        match self {
            Self::Tabulation => Self::Four.text().len(),
            _ => self.text().len(),
        }
    }

    /// Ce que `Tab` ajoute après ce début de ligne : jusqu'au prochain multiple.
    pub fn after(self, before: &str) -> &'static str {
        if self == Self::Tabulation {
            return self.text();
        }
        let width = self.width();
        let column = before.chars().fold(0, |column, letter| match letter {
            '\t' => (column / width + 1) * width,
            _ => column + 1,
        });
        &self.text()[column % width..]
    }

    /// Ce que `Retour arrière` enlève à la fin de ce début de ligne. Rien s'il n'est pas qu'un retrait.
    pub fn erased(self, before: &str) -> Option<usize> {
        if before.is_empty() || !before.bytes().all(|byte| matches!(byte, b' ' | b'\t')) {
            return None;
        }
        let spaces = before.len() - before.trim_end_matches(' ').len();
        Some(match (spaces, spaces % self.width()) {
            // Une tabulation.
            (0, _) => 1,
            (_, 0) => self.width(),
            (_, extra) => extra,
        })
    }

    /// Ce que `Maj` + `Tab` enlève au début de cette ligne.
    pub fn removed(self, text: &str) -> usize {
        if text.starts_with('\t') {
            return 1;
        }
        let spaces = text.bytes().take_while(|byte| *byte == b' ').count();
        spaces.min(self.width())
    }
}
