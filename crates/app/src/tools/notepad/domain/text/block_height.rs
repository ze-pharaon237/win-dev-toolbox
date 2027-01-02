//! La hauteur d'un long bloc de code (RG-671), et celle des réglages (RG-747). Sans egui (RG-19).

use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

#[cfg(test)]
#[path = "block_height_test.rs"]
mod block_height_test;

/// En lignes, de 3 à 100. Dans les réglages, `"20_lines"` : cette forme ne change plus.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct BlockHeight(u8);

impl BlockHeight {
    pub const LIMITS: RangeInclusive<u32> = 3..=100;
    /// Les choix du menu d'un bloc, dans une note.
    pub const ALL: [Self; 7] = [
        Self(3),
        Self(5),
        Self(10),
        Self(20),
        Self(30),
        Self(50),
        Self(100),
    ];

    /// La limite la plus proche, si ce nombre en sort.
    pub fn new(lines: u32) -> Self {
        let lines = lines.clamp(*Self::LIMITS.start(), *Self::LIMITS.end());
        Self(u8::try_from(lines).unwrap_or(u8::MAX))
    }

    pub fn lines(self) -> usize {
        self.0.into()
    }

    /// Comme dans une note : un des choix du menu.
    pub fn find(written: &str) -> Option<Self> {
        let mut all = Self::ALL.into_iter();
        all.find(|height| height.lines().to_string() == written)
    }
}

impl Default for BlockHeight {
    fn default() -> Self {
        Self(20)
    }
}

impl From<BlockHeight> for String {
    fn from(height: BlockHeight) -> Self {
        format!("{}_lines", height.0)
    }
}

impl TryFrom<String> for BlockHeight {
    type Error = &'static str;

    fn try_from(written: String) -> Result<Self, Self::Error> {
        // « Toutes » a existé jusqu'à la 0.38.0.
        if written == "all" {
            return Ok(Self::new(*Self::LIMITS.end()));
        }
        let lines = written.strip_suffix("_lines");
        let lines = lines.and_then(|lines| lines.parse().ok());
        lines.map(Self::new).ok_or("not a number of lines")
    }
}
