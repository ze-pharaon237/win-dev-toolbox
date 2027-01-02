//! La corbeille : les notes supprimées et leur date (F-72, RG-361 à RG-363). Sans egui (RG-19).

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use super::note_list::Entry;

/// RG-363 : combien de temps une note supprimée est gardée. Ces noms sont ceux de `settings.toml` : ils
/// ne changent plus.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kept {
    #[serde(rename = "7_days")]
    Week,
    #[default]
    #[serde(rename = "30_days")]
    Month,
    #[serde(rename = "90_days")]
    Quarter,
    #[serde(rename = "always")]
    Always,
}

impl Kept {
    pub const ALL: [Self; 4] = [Self::Week, Self::Month, Self::Quarter, Self::Always];

    /// Rien : jamais effacée.
    pub fn days(self) -> Option<i64> {
        match self {
            Self::Week => Some(7),
            Self::Month => Some(30),
            Self::Quarter => Some(90),
            Self::Always => None,
        }
    }

    pub fn longest(self, other: Self) -> Self {
        let days = |kept: Self| kept.days().unwrap_or(i64::MAX);
        if days(other) > days(self) {
            other
        } else {
            self
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemovedNote {
    pub entry: Entry,
    pub removed_on: NaiveDate,
}

/// Le nombre de jours avant l'effacement. Zéro ou moins : la durée est passée. Rien : elle reste (RG-431).
pub fn days_left(removed_on: NaiveDate, today: NaiveDate, kept: Kept) -> Option<i64> {
    // L'horloge a pu reculer : jamais plus que la durée prévue.
    let elapsed = (today - removed_on).num_days().max(0);
    kept.days().map(|days| days - elapsed)
}
