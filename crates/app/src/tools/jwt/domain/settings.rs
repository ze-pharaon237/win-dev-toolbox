//! Les réglages de l'outil (F-35), dans la section `[tools.jwt]` de `settings.toml` (ADR 0014).
//! Sans egui (RG-19).

use std::time::Duration;

use serde::{Deserialize, Serialize};

#[cfg(test)]
#[path = "settings_test.rs"]
mod settings_test;

const KILOBYTE: usize = 1024;

/// RG-129 : les délais proposés, en millisecondes. `settings.toml` en accepte d'autres.
pub const DELAYS: [u32; 5] = [0, 150, 300, 500, 1000];
/// Un délai écrit à la main ne peut pas bloquer l'outil.
const LONGEST_DELAY: u32 = 10_000;

/// RG-100 : les tailles proposées, en Ko. Zéro : sans limite.
pub const SIZES: [u32; 10] = [25, 50, 100, 250, 500, 1024, 2048, 5120, 10_240, 0];

/// RG-121 : ce que deviennent à la fermeture les pages non épinglées.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OnClose {
    #[default]
    Ask,
    Keep,
    Discard,
}

/// RG-138 : la part de la première zone de chaque séparation, en millièmes. Absente : la taille par
/// défaut.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Sizes {
    /// Le panneau des pages.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub panel: Option<u16>,
    /// Entre le contenu et la colonne de droite. `columns`, `token` et `header` étaient ceux de
    /// l'ancienne disposition : ces noms ne sont pas repris (RG-503).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<u16>,
    /// Entre l'en-tête et la signature.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature: Option<u16>,
}

/// Un réglage absent prend sa valeur par défaut. Ces noms sont ceux du fichier : ils ne changent plus.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct JwtSettings {
    /// RG-120
    #[serde(rename = "history")]
    pub has_history: bool,
    pub on_close: OnClose,
    /// RG-123
    pub keep_secrets: bool,
    /// RG-129
    pub update_delay_ms: u32,
    /// RG-100 : zéro, sans limite.
    pub max_text_kb: u32,
    /// RG-137
    #[serde(rename = "pages_panel")]
    pub is_panel_open: bool,
    pub sizes: Sizes,
}

impl Default for JwtSettings {
    fn default() -> Self {
        Self {
            has_history: true,
            on_close: OnClose::default(),
            keep_secrets: true,
            update_delay_ms: 300,
            max_text_kb: 1024,
            is_panel_open: true,
            sizes: Sizes::default(),
        }
    }
}

impl JwtSettings {
    pub fn update_delay(&self) -> Duration {
        Duration::from_millis(self.update_delay_ms.min(LONGEST_DELAY).into())
    }

    /// RG-100 : la taille maximale d'un texte collé, en octets.
    pub fn text_limit(&self) -> usize {
        match size_in_bytes(self.max_text_kb) {
            0 => usize::MAX,
            size => size,
        }
    }
}

/// Une des tailles de `SIZES`, en octets.
pub fn size_in_bytes(kilobytes: u32) -> usize {
    kilobytes as usize * KILOBYTE
}
