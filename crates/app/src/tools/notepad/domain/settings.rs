//! Les derniers choix faits dans l'outil (RG-388), dans la section `[tools.notepad]` de
//! `settings.toml`. Sans egui (RG-19).

use serde::{Deserialize, Serialize};

use super::style::{Highlight, TextColor};

/// Ces noms sont ceux du fichier : ils ne changent plus.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct NotepadSettings {
    pub last_color: TextColor,
    pub last_highlight: Highlight,
}
