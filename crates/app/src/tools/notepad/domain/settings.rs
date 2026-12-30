//! Les réglages de l'outil (RG-397, RG-398) et ses derniers choix (RG-388), dans la section
//! `[tools.notepad]` de `settings.toml`. Sans egui (RG-19).

use serde::{Deserialize, Serialize};

use super::{
    shortcuts::HeldKey,
    style::{Highlight, TextColor},
};

/// Ces noms sont ceux du fichier : ils ne changent plus.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct NotepadSettings {
    pub last_color: TextColor,
    pub last_highlight: Highlight,
    pub shortcut_key: HeldKey,
    pub move_key: HeldKey,
}
