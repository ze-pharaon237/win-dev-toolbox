//! Les réglages des outils qui calculent pendant la frappe : JWT et Ansible Vault. Chacun garde ses
//! champs dans sa section ; ce qu'ils valent et ce qui est proposé est ici.

use std::time::Duration;

use serde::{Deserialize, Serialize};

use super::i18n::KILOBYTE;

#[cfg(test)]
#[path = "calculation_settings_test.rs"]
mod calculation_settings_test;

/// RG-129, RG-176 : les délais proposés, en millisecondes. `settings.toml` en accepte d'autres.
pub const DELAYS: [u32; 5] = [0, 150, 300, 500, 1000];
pub const DEFAULT_DELAY: u32 = 300;
/// Un délai écrit à la main ne peut pas bloquer l'outil.
const LONGEST_DELAY: u32 = 10_000;

/// RG-100, RG-234 : les tailles proposées, en Ko. Zéro : sans limite.
pub const SIZES: [u32; 10] = [25, 50, 100, 250, 500, 1024, 2048, 5120, 10_240, 0];
pub const DEFAULT_SIZE: u32 = 1024;

/// RG-121, RG-230 : ce que devient le contenu à la fermeture. Ces noms sont ceux du fichier.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OnClose {
    #[default]
    Ask,
    Keep,
    Discard,
}

pub fn delay(milliseconds: u32) -> Duration {
    Duration::from_millis(milliseconds.min(LONGEST_DELAY).into())
}

/// Une des tailles de `SIZES`, en octets.
pub fn size_in_bytes(kilobytes: u32) -> usize {
    kilobytes as usize * KILOBYTE
}

/// La taille maximale d'un texte, en octets.
pub fn text_limit(kilobytes: u32) -> usize {
    match size_in_bytes(kilobytes) {
        0 => usize::MAX,
        size => size,
    }
}
