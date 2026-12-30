//! La corbeille : les notes supprimées et leur date (F-72, RG-361 à RG-363). Sans egui (RG-19).

use chrono::NaiveDate;

use super::note_list::Entry;

/// RG-363. Le réglage vient en livraison 4.
pub const KEPT_DAYS: i64 = 30;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemovedNote {
    pub entry: Entry,
    pub removed_on: NaiveDate,
}

/// Le nombre de jours avant l'effacement. Zéro ou moins : la durée est passée.
pub fn days_left(removed_on: NaiveDate, today: NaiveDate) -> i64 {
    // L'horloge a pu reculer : jamais plus que la durée prévue.
    let elapsed = (today - removed_on).num_days().max(0);
    KEPT_DAYS - elapsed
}
