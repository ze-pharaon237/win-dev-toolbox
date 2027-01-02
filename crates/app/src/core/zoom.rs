//! Un zoom, en pour cent : celui de toute l'appli (F-95) et celui de la note (F-93). Sans affichage.

use serde::{Deserialize, Deserializer};

#[cfg(test)]
#[path = "zoom_test.rs"]
mod zoom_test;

pub const PLAIN: u16 = 100;
pub const STEP: u16 = 10;
pub const LEAST: u16 = 50;
/// RG-693 : au-delà, la fenêtre n'a plus la place de s'afficher.
pub const MOST_APP: u16 = 200;
/// RG-685
pub const MOST_NOTE: u16 = 250;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZoomMove {
    In,
    Out,
    Reset,
}

pub fn moved(now: u16, zoom: ZoomMove, most: u16) -> u16 {
    let wanted = match zoom {
        ZoomMove::In => now.saturating_add(STEP),
        ZoomMove::Out => now.saturating_sub(STEP),
        ZoomMove::Reset => PLAIN,
    };
    wanted.clamp(LEAST, most)
}

/// 1 à 100 %.
pub fn factor(percent: u16) -> f32 {
    f32::from(percent) / 100.0
}

/// Une valeur impossible, écrite à la main dans le fichier, redevient 100 %. Les autres réglages restent.
fn read<'de, D: Deserializer<'de>>(from: D, most: u16) -> Result<u16, D::Error> {
    let written = toml::Value::deserialize(from)?;
    let percent = written.try_into().ok();
    Ok(percent
        .filter(|percent| (LEAST..=most).contains(percent))
        .unwrap_or(PLAIN))
}

pub fn read_app<'de, D: Deserializer<'de>>(from: D) -> Result<u16, D::Error> {
    read(from, MOST_APP)
}

pub fn read_note<'de, D: Deserializer<'de>>(from: D) -> Result<u16, D::Error> {
    read(from, MOST_NOTE)
}
