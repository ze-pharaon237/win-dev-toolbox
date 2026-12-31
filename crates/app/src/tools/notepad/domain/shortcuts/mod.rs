//! Les raccourcis de la barre (RG-370, RG-387, RG-397, RG-398, RG-405). Sans egui (RG-19).

use serde::{Deserialize, Serialize};

#[cfg(test)]
#[path = "shortcuts_test.rs"]
mod shortcuts_test;

/// La touche à tenir. Ces noms sont ceux de `settings.toml` : ils ne changent plus.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HeldKey {
    #[default]
    Alt,
    Ctrl,
    Off,
}

impl HeldKey {
    pub const ALL: [Self; 3] = [Self::Alt, Self::Ctrl, Self::Off];

    /// RG-372 : `Alt Gr` vaut `Ctrl` + `Alt`, et n'est donc ni l'un ni l'autre.
    pub fn is_held(self, alt: bool, ctrl: bool) -> bool {
        match self {
            Self::Alt => alt && !ctrl,
            Self::Ctrl => ctrl && !alt,
            Self::Off => false,
        }
    }
}

/// Ce que font les boutons de la barre, des onglets et du panneau.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Shortcut {
    Today,
    DayMenu,
    SizeMenu,
    Bold,
    Italic,
    Underline,
    Strike,
    Code,
    Color,
    ColorMenu,
    Highlight,
    HighlightMenu,
    Accordion,
    Task,
    Bullet,
    Quote,
    CodeBlock,
    CodeMenu,
    Link,
    Search,
    Export,
    TasksLeft,
    NewNote,
}

impl Shortcut {
    pub const ALL: [Self; 23] = [
        Self::Today,
        Self::DayMenu,
        Self::SizeMenu,
        Self::Bold,
        Self::Italic,
        Self::Underline,
        Self::Strike,
        Self::Code,
        Self::Color,
        Self::ColorMenu,
        Self::Highlight,
        Self::HighlightMenu,
        Self::Accordion,
        Self::Task,
        Self::Bullet,
        Self::Quote,
        Self::CodeBlock,
        Self::CodeMenu,
        Self::Link,
        Self::Search,
        Self::Export,
        Self::TasksLeft,
        Self::NewNote,
    ];

    pub fn letter(self) -> char {
        match self {
            Self::Today | Self::DayMenu => 'J',
            Self::SizeMenu => 'M',
            Self::Bold => 'B',
            Self::Italic => 'I',
            Self::Underline => 'U',
            Self::Strike => 'D',
            Self::Code => 'Q',
            Self::Color | Self::ColorMenu => 'L',
            Self::Highlight | Self::HighlightMenu => 'H',
            Self::Accordion => 'O',
            Self::Task => 'T',
            Self::Bullet => 'P',
            // Comme « guillemets ». Le C est celui de « Copier » quand la touche est `Ctrl`.
            Self::Quote => 'G',
            Self::CodeBlock | Self::CodeMenu => 'E',
            Self::Link => 'K',
            Self::Search => 'F',
            Self::Export => 'S',
            Self::TasksLeft => 'R',
            Self::NewNote => 'N',
        }
    }

    /// RG-387 : `Maj` en plus ouvre le menu du même bouton. RG-456 : `Ctrl` + `S` enregistre, « Exporter »
    /// prend donc `Maj` quand la touche est `Ctrl`.
    pub fn has_shift(self, key: HeldKey) -> bool {
        match self {
            Self::DayMenu | Self::ColorMenu | Self::HighlightMenu | Self::CodeMenu => true,
            Self::Export => key == HeldKey::Ctrl,
            _ => false,
        }
    }

    pub fn find(letter: char, has_shift: bool, key: HeldKey) -> Option<Self> {
        let mut all = Self::ALL.into_iter();
        all.find(|each| each.letter() == letter && each.has_shift(key) == has_shift)
    }
}
