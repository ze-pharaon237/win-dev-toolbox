//! Les thèmes dans les Réglages (evol-0009) : la liste, les fenêtres, les fichiers et le choix des couleurs.

use std::io;

use crate::core::{
    theme_import::ImportedTheme,
    themes::{Rgb, Role, Themes},
};
use theme_files::ThemeFiles;

pub mod color_block;
pub mod color_history;
pub mod file_buttons;
pub mod theme_button;
pub mod theme_dialogs;
pub mod theme_files;
pub mod theme_list;

/// La fenêtre ouverte, avec le nom en cours de saisie.
enum ThemeDialog {
    /// RG-597
    New {
        name: String,
    },
    /// RG-614 : le fichier est valide, il ne manque que son nom.
    Import {
        theme: ImportedTheme,
        name: String,
    },
    Rename {
        id: String,
        name: String,
    },
    /// RG-599
    Delete {
        id: String,
    },
}

/// Une couleur que je n'ai pas encore relâchée (RG-605).
struct Held {
    theme: String,
    role: Role,
    before: Rgb,
}

/// Les thèmes personnalisés, et ce que je suis en train d'y changer.
pub struct ThemeEditing {
    pub themes: Themes,
    dialog: Option<ThemeDialog>,
    files: ThemeFiles,
    /// RG-604 : le code en cours de saisie.
    typed: Option<(Role, String)>,
    held: Option<Held>,
    /// Les couleurs affichées sont à remplacer.
    has_changed: bool,
    /// RG-610 : « Actualiser » n'a pas retrouvé le thème actif.
    is_active_lost: bool,
    failure: Option<io::ErrorKind>,
}

impl ThemeEditing {
    pub fn new(themes: Themes) -> Self {
        Self {
            themes,
            dialog: None,
            files: ThemeFiles::default(),
            typed: None,
            held: None,
            has_changed: false,
            is_active_lost: false,
            failure: None,
        }
    }

    /// RG-617
    fn reload(&mut self) {
        self.themes.reload();
        self.typed = None;
        self.held = None;
        self.has_changed = true;
    }

    /// Vrai une seule fois après un changement de couleur.
    pub fn take_change(&mut self) -> bool {
        std::mem::take(&mut self.has_changed)
    }

    /// De même, quand le thème actif a disparu.
    pub fn take_loss(&mut self) -> bool {
        std::mem::take(&mut self.is_active_lost)
    }

    /// Un enregistrement qui vient d'échouer.
    pub fn take_failure(&mut self) -> Option<io::ErrorKind> {
        self.failure.take()
    }

    /// Retient l'échec, et rend la réussite.
    fn done<T>(&mut self, result: io::Result<T>) -> Option<T> {
        result
            .map_err(|error| self.failure = Some(error.kind()))
            .ok()
    }

    /// RG-605 : pendant que je choisis.
    fn preview(&mut self, id: &str, role: Role, rgb: Rgb) {
        let is_other = |held: &Held| held.role != role || held.theme != id;
        if self.held.as_ref().is_some_and(is_other) {
            self.keep();
        }
        let Some(before) = self.themes.get(id).and_then(|theme| theme.color(role)) else {
            return;
        };
        self.held.get_or_insert_with(|| Held {
            theme: id.to_owned(),
            role,
            before,
        });
        self.themes.preview(id, role, rgb);
        self.has_changed = true;
    }

    /// RG-605 : la couleur est relâchée.
    fn keep(&mut self) {
        if let Some(held) = self.held.take() {
            let result = self.themes.keep(&held.theme, held.role, held.before);
            self.done(result);
        }
    }
}
