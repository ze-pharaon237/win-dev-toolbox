//! Les dates d'un token et sa validité dans le temps (RG-73 à RG-75, RG-128). Sans egui (RG-19).
//! Tout est compté en secondes entières depuis 1970.

use super::json::Member;

#[cfg(test)]
#[path = "dates_test.rs"]
mod dates_test;

const EXPIRES: &str = "exp";
const NOT_BEFORE: &str = "nbf";

/// RG-73 : les dates connues.
pub const CLAIMS: [&str; 5] = [EXPIRES, NOT_BEFORE, "iat", "auth_time", "updated_at"];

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

/// `None` si `exp` ou `nbf` n'est pas une date : la bulle le dit déjà (RG-128), et aucun des quatre
/// états ne serait vrai.
pub fn validity(marks: &[DateMark], now: i64) -> Option<Validity> {
    // Avec un champ en double, la plupart des bibliothèques gardent le dernier (RG-71).
    let find = |name| match marks.iter().rfind(|mark| mark.name == name) {
        None => Some(None),
        Some(mark) => match mark.value {
            DateValue::At(at) => Some(Some(at)),
            DateValue::Milliseconds(_) | DateValue::Invalid => None,
        },
    };
    let expires = find(EXPIRES)?;
    let not_before = find(NOT_BEFORE)?;
    Some(match (expires, not_before) {
        (Some(since), _) if now >= since => Validity::Expired { since },
        (_, Some(from)) if now < from => Validity::NotYet { from },
        (Some(until), _) => Validity::Current { until },
        (None, _) => Validity::NoExpiry,
    })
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
