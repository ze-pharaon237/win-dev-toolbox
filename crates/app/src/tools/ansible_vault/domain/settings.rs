//! Ce que l'outil retient, dans la section `[tools.ansible_vault]` de `settings.toml` : la taille des
//! blocs, jamais un contenu (RG-196). Sans egui (RG-19).

use serde::{Deserialize, Serialize};

/// RG-138 : la part de la première zone d'une séparation, en millièmes. Absente : la taille par défaut.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Sizes {
    /// Entre « Chiffré » et « Clair ».
    #[serde(skip_serializing_if = "Option::is_none")]
    pub columns: Option<u16>,
}

/// Ces noms sont ceux du fichier : ils ne changent plus.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct VaultSettings {
    pub sizes: Sizes,
}
