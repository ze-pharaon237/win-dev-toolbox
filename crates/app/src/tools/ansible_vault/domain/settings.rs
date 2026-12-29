//! Les réglages de l'outil (F-49, ADR 0029), dans la section `[tools.ansible_vault]` de `settings.toml`,
//! avec la taille des blocs et la vue choisie. Jamais un contenu. Sans egui (RG-19).

use std::time::Duration;

use serde::{Deserialize, Serialize};

#[cfg(test)]
#[path = "settings_test.rs"]
mod settings_test;

const KILOBYTE: usize = 1024;

/// Les délais proposés, en millisecondes. `settings.toml` en accepte d'autres.
pub const DELAYS: [u32; 5] = [0, 150, 300, 500, 1000];
/// Un délai écrit à la main ne peut pas bloquer l'outil.
const LONGEST_DELAY: u32 = 10_000;

/// Les tailles proposées, en Ko. Zéro : sans limite.
pub const SIZES: [u32; 10] = [25, 50, 100, 250, 500, 1024, 2048, 5120, 10_240, 0];
/// RG-203 : un vault est quatre fois plus gros que son contenu.
const ENCRYPTED_RATIO: usize = 5;

/// RG-230 : ce que devient « Chiffré » à la fermeture.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OnClose {
    #[default]
    Ask,
    Keep,
    Discard,
}

/// RG-138 : la part de la première zone d'une séparation, en millièmes. Absente : la taille par défaut.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Sizes {
    /// Entre « Chiffré » et « Clair ».
    #[serde(skip_serializing_if = "Option::is_none")]
    pub columns: Option<u16>,
    /// RG-226 : entre la liste des valeurs et la valeur ouverte.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub values: Option<u16>,
}

/// RG-215 : ce que montre « Clair » pour les valeurs d'un YAML.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum View {
    #[default]
    List,
    Yaml,
}

/// Ces noms sont ceux du fichier : ils ne changent plus.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct VaultSettings {
    pub on_close: OnClose,
    /// RG-236
    pub keep_password: bool,
    /// RG-237
    pub encrypt_password: bool,
    /// RG-176, RG-183
    pub update_delay_ms: u32,
    /// RG-234 : zéro, sans limite.
    pub max_text_kb: u32,
    pub view: View,
    pub sizes: Sizes,
}

impl Default for VaultSettings {
    fn default() -> Self {
        Self {
            on_close: OnClose::default(),
            keep_password: true,
            encrypt_password: true,
            update_delay_ms: 300,
            max_text_kb: 1024,
            view: View::default(),
            sizes: Sizes::default(),
        }
    }
}

impl VaultSettings {
    pub fn update_delay(&self) -> Duration {
        Duration::from_millis(self.update_delay_ms.min(LONGEST_DELAY).into())
    }

    /// RG-234 : pour « Clair » et le mot de passe, en octets.
    pub fn text_limit(&self) -> usize {
        match size_in_bytes(self.max_text_kb) {
            0 => usize::MAX,
            size => size,
        }
    }

    /// RG-234 : pour « Chiffré », en octets.
    pub fn encrypted_limit(&self) -> usize {
        self.text_limit().saturating_mul(ENCRYPTED_RATIO)
    }
}

/// Une des tailles de `SIZES`, en octets.
pub fn size_in_bytes(kilobytes: u32) -> usize {
    kilobytes as usize * KILOBYTE
}
