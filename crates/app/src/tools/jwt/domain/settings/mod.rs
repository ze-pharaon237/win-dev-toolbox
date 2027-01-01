//! Les réglages de l'outil (F-35), dans la section `[tools.jwt]` de `settings.toml` (ADR 0014).
//! Sans egui (RG-19).

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::core::calculation_settings::{self, DEFAULT_DELAY, DEFAULT_SIZE, OnClose};

#[cfg(test)]
#[path = "settings_test.rs"]
mod settings_test;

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
            update_delay_ms: DEFAULT_DELAY,
            max_text_kb: DEFAULT_SIZE,
            is_panel_open: true,
            sizes: Sizes::default(),
        }
    }
}

impl JwtSettings {
    pub fn update_delay(&self) -> Duration {
        calculation_settings::delay(self.update_delay_ms)
    }

    /// RG-100 : la taille maximale d'un texte collé, en octets.
    pub fn text_limit(&self) -> usize {
        calculation_settings::text_limit(self.max_text_kb)
    }
}
