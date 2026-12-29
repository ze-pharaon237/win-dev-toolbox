//! L'écart entre une date et maintenant, commun aux outils. Tout est compté en secondes entières. Ses
//! textes sont dans `i18n/gap_texts.rs`.

#[cfg(test)]
#[path = "gap_test.rs"]
mod gap_test;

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
