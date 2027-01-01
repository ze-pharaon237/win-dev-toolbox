//! La hauteur d'un long bloc de code (RG-671), et celle des réglages (RG-434). Sans egui (RG-19).

use serde::{Deserialize, Serialize};

/// En lignes. Ces noms sont ceux des réglages : ils ne changent plus.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BlockHeight {
    #[serde(rename = "3_lines")]
    Three,
    #[serde(rename = "5_lines")]
    Five,
    #[serde(rename = "10_lines")]
    Ten,
    #[default]
    #[serde(rename = "20_lines")]
    Twenty,
    #[serde(rename = "30_lines")]
    Thirty,
    #[serde(rename = "50_lines")]
    Fifty,
    // « Toutes » a existé jusqu'à la 0.38.0.
    #[serde(rename = "100_lines", alias = "all")]
    Hundred,
}

impl BlockHeight {
    pub const ALL: [Self; 7] = [
        Self::Three,
        Self::Five,
        Self::Ten,
        Self::Twenty,
        Self::Thirty,
        Self::Fifty,
        Self::Hundred,
    ];

    pub fn lines(self) -> usize {
        match self {
            Self::Three => 3,
            Self::Five => 5,
            Self::Ten => 10,
            Self::Twenty => 20,
            Self::Thirty => 30,
            Self::Fifty => 50,
            Self::Hundred => 100,
        }
    }

    /// Comme dans une note.
    pub fn find(written: &str) -> Option<Self> {
        let mut all = Self::ALL.into_iter();
        all.find(|height| height.lines().to_string() == written)
    }
}
