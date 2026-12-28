//! Les dates d'un token et sa validité dans le temps (RG-73 à RG-75, RG-128). Sans egui (RG-19).
//! Tout est compté en secondes entières depuis 1970.

use serde::{Deserialize, Serialize};

use super::json::{self, Member};
use crate::core::worker::{Cancel, Cancelled};

#[cfg(test)]
#[path = "dates_test.rs"]
mod dates_test;

const EXPIRES: &str = "exp";
const NOT_BEFORE: &str = "nbf";
const ISSUED: &str = "iat";
const HOUR: i64 = 3600;

/// RG-73 : les dates connues.
pub const CLAIMS: [&str; 5] = [EXPIRES, NOT_BEFORE, ISSUED, "auth_time", "updated_at"];

/// De l'an 1 à l'an 9999 : au-delà, ce n'est pas une date.
const SECONDS: std::ops::RangeInclusive<i64> = -62_135_596_800..=253_402_300_799;
/// À partir de l'an 5138 en secondes, une valeur est sûrement en millisecondes.
const LIKELY_MILLISECONDS: i64 = 100_000_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DateValue {
    At(i64),
    /// RG-128 : écrite en millisecondes. La date voulue, en secondes.
    Milliseconds(i64),
    Invalid,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DateMark {
    pub name: &'static str,
    /// À partir de 1, dans le texte affiché.
    pub line: usize,
    /// La valeur telle qu'elle est écrite : la bulle disparaît si la ligne ne la contient plus.
    pub written: String,
    pub value: DateValue,
}

impl From<Member> for DateMark {
    fn from(member: Member) -> Self {
        Self {
            name: member.name,
            line: member.line,
            value: read(&member.value),
            written: member.value,
        }
    }
}

fn read(value: &str) -> DateValue {
    let seconds = value.parse::<i64>().ok().or_else(|| {
        // La norme accepte les décimales. Arrondi vers le haut : jamais expiré trop tôt.
        let number = value.parse::<f64>().ok()?.ceil();
        // Un texte comme « NaN » ou un nombre démesuré ne passe pas.
        (number.abs() < 1e15).then_some(number as i64)
    });
    match seconds {
        Some(value) if (LIKELY_MILLISECONDS..=SECONDS.end() * 1000).contains(&value) => {
            DateValue::Milliseconds(value / 1000)
        }
        Some(value) if SECONDS.contains(&value) => DateValue::At(value),
        _ => DateValue::Invalid,
    }
}

/// RG-74 : les quatre états, avec l'instant qui compte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Validity {
    Current { until: i64 },
    Expired { since: i64 },
    NotYet { from: i64 },
    NoExpiry,
}

/// RG-117 : les deux dates qui donnent l'état d'un token. La liste des pages les retient.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Period {
    pub expires: Option<i64>,
    pub not_before: Option<i64>,
}

/// `None` si `exp` ou `nbf` n'est pas une date : la bulle le dit déjà (RG-128), et aucun des quatre
/// états ne serait vrai.
pub fn period(marks: &[DateMark]) -> Option<Period> {
    // Avec un champ en double, la plupart des bibliothèques gardent le dernier (RG-71).
    let find = |name| match marks.iter().rfind(|mark| mark.name == name) {
        None => Some(None),
        Some(mark) => match mark.value {
            DateValue::At(at) => Some(Some(at)),
            DateValue::Milliseconds(_) | DateValue::Invalid => None,
        },
    };
    Some(Period {
        expires: find(EXPIRES)?,
        not_before: find(NOT_BEFORE)?,
    })
}

impl Period {
    pub fn validity(self, now: i64) -> Validity {
        match (self.expires, self.not_before) {
            (Some(since), _) if now >= since => Validity::Expired { since },
            (_, Some(from)) if now < from => Validity::NotYet { from },
            (Some(until), _) => Validity::Current { until },
            (None, _) => Validity::NoExpiry,
        }
    }

    /// RG-75 : dans combien de secondes l'état changera.
    pub fn changes_in(self, now: i64) -> Option<i64> {
        let dates = [self.expires, self.not_before].into_iter().flatten();
        dates.filter(|at| *at > now).map(|at| at - now).min()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Second,
    Minute,
    Hour,
    Day,
    Year,
}

/// L'écart avec maintenant, arrondi à l'unité inférieure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gap {
    pub is_future: bool,
    pub count: i64,
    pub unit: Unit,
    /// RG-75 : dans combien de secondes l'écart affiché changera.
    pub changes_in: i64,
}

pub fn gap(now: i64, at: i64) -> Gap {
    let is_future = at > now;
    let distance = (at - now).abs();
    let (unit, length) = match distance {
        0..60 => (Unit::Second, 1),
        60..3600 => (Unit::Minute, 60),
        3600..86_400 => (Unit::Hour, 3600),
        86_400..31_536_000 => (Unit::Day, 86_400),
        _ => (Unit::Year, 31_536_000),
    };
    let count = distance / length;
    let changes_in = if is_future {
        distance - count * length + 1
    } else {
        (count + 1) * length - distance
    };
    Gap {
        is_future,
        count,
        unit,
        changes_in,
    }
}

/// RG-126 : les choix du bouton « Dates ».
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lifetime {
    OneHour,
    OneDay,
    AlreadyExpired,
}

impl Lifetime {
    pub const ALL: [Self; 3] = [Self::OneHour, Self::OneDay, Self::AlreadyExpired];

    /// RG-159 : les valeurs de `iat` et de `exp`.
    fn dates(self, now: i64) -> (i64, i64) {
        match self {
            Self::OneHour => (now, now + HOUR),
            Self::OneDay => (now, now + 24 * HOUR),
            Self::AlreadyExpired => (now - 2 * HOUR, now - HOUR),
        }
    }

    /// Écrit les deux dates dans un contenu déjà contrôlé.
    pub fn write(self, content: &str, now: i64, cancel: &Cancel) -> Result<String, Cancelled> {
        let (issued, expires) = self.dates(now);
        let content = json::set_member(content, ISSUED, &issued.to_string(), cancel)?;
        json::set_member(&content, EXPIRES, &expires.to_string(), cancel)
    }
}
