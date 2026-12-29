//! Les textes d'un écart avec maintenant, comme « il y a 5 min » (RG-60).

use chrono::{DateTime, Local};
use serde::Deserialize;

use crate::core::gap::{Gap, Unit, gap};

#[cfg(test)]
#[path = "gap_texts_test.rs"]
mod gap_texts_test;

/// Au-delà, une date passée s'écrit en entier plutôt que par son âge.
const DAY: i64 = 86_400;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GapTexts {
    pub now: String,
    pub future: String,
    pub past: String,
    pub second: String,
    pub minute: String,
    pub hour: String,
    pub day: String,
    pub year: String,
    pub years: String,
    pub old_date_format: String,
}

impl GapTexts {
    pub fn text(&self, gap: Gap) -> String {
        if gap.count == 0 {
            return self.now.clone();
        }
        let unit = match gap.unit {
            Unit::Second => &self.second,
            Unit::Minute => &self.minute,
            Unit::Hour => &self.hour,
            Unit::Day => &self.day,
            Unit::Year if gap.count == 1 => &self.year,
            Unit::Year => &self.years,
        };
        let text = if gap.is_future {
            &self.future
        } else {
            &self.past
        };
        text.replace("{count}", &gap.count.to_string())
            .replace("{unit}", unit)
    }

    /// RG-130, RG-306 : l'âge d'une date passée, ou la date et l'heure du PC au bout d'un jour.
    pub fn age(&self, at: i64, now: i64) -> String {
        // L'horloge a pu reculer : jamais « dans 5 min ».
        let at = at.min(now);
        let age = gap(now, at);
        match DateTime::from_timestamp(at, 0) {
            Some(date) if now - at >= DAY => {
                let date = date.with_timezone(&Local);
                date.format(&self.old_date_format).to_string()
            }
            _ => self.text(age),
        }
    }

    /// Dans combien de secondes le texte de `age` changera. `None` : plus jamais.
    pub fn age_changes_in(at: i64, now: i64) -> Option<u64> {
        let at = at.min(now);
        let is_recent = now - at < DAY;
        is_recent
            .then(|| u64::try_from(gap(now, at).changes_in).ok())
            .flatten()
    }
}
