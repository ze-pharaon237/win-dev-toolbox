//! La mise en forme d'un caractère (RG-329, RG-331, RG-399). Sans egui (RG-19).

use serde::{Deserialize, Serialize};

/// RG-331 : la note retient le nom de la couleur, chaque thème donne sa valeur.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextColor {
    #[default]
    Red,
    Orange,
    Green,
    Blue,
    Gray,
}

impl TextColor {
    pub const ALL: [Self; 5] = [Self::Red, Self::Orange, Self::Green, Self::Blue, Self::Gray];
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Highlight {
    #[default]
    Yellow,
    Green,
    Blue,
    Red,
}

impl Highlight {
    pub const ALL: [Self; 4] = [Self::Yellow, Self::Green, Self::Blue, Self::Red];
}

/// RG-517 : `H1` à `H6` sont les titres du Markdown. Leur gras et leur barre : RG-690.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Size {
    H1,
    H2,
    H3,
    H4,
    #[default]
    Normal,
    H5,
    H6,
    Small,
}

impl Size {
    /// Dans l'ordre du menu : de la plus grande à la plus petite.
    pub const ALL: [Self; 8] = [
        Self::H1,
        Self::H2,
        Self::H3,
        Self::H4,
        Self::Normal,
        Self::H5,
        Self::H6,
        Self::Small,
    ];
    /// De `#` à `######`.
    pub const TITLES: [Self; 6] = [Self::H1, Self::H2, Self::H3, Self::H4, Self::H5, Self::H6];

    /// Son nombre de `#`. Rien si ce n'est pas un titre.
    pub fn title_level(self) -> Option<usize> {
        let at = Self::TITLES.iter().position(|title| *title == self)?;
        Some(at + 1)
    }

    /// Le nom écrit dans une note et dans un export `.json` : il ne change plus.
    pub fn written_name(self) -> Option<&'static str> {
        match self {
            Self::H1 => Some("h1"),
            Self::H2 => Some("h2"),
            Self::H3 => Some("h3"),
            Self::H4 => Some("h4"),
            Self::Normal => None,
            Self::H5 => Some("h5"),
            Self::H6 => Some("h6"),
            Self::Small => Some("small"),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Style {
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
    pub code: bool,
    pub color: Option<TextColor>,
    pub highlight: Option<Highlight>,
    pub size: Size,
}

/// Ce qu'un bouton ou une marque Markdown change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Formatting {
    Bold,
    Italic,
    Underline,
    Strike,
    Code,
    Color(Option<TextColor>),
    Highlight(Option<Highlight>),
    Size(Size),
}

impl Formatting {
    pub fn is_in(self, style: Style) -> bool {
        match self {
            Self::Bold => style.bold,
            Self::Italic => style.italic,
            Self::Underline => style.underline,
            Self::Strike => style.strike,
            Self::Code => style.code,
            Self::Color(color) => style.color == color,
            Self::Highlight(highlight) => style.highlight == highlight,
            Self::Size(size) => style.size == size,
        }
    }

    pub fn put(self, mut style: Style) -> Style {
        match self {
            Self::Bold => style.bold = true,
            Self::Italic => style.italic = true,
            Self::Underline => style.underline = true,
            Self::Strike => style.strike = true,
            Self::Code => style.code = true,
            Self::Color(color) => style.color = color,
            Self::Highlight(highlight) => style.highlight = highlight,
            Self::Size(size) => style.size = size,
        }
        style
    }

    pub fn remove(self, mut style: Style) -> Style {
        match self {
            Self::Bold => style.bold = false,
            Self::Italic => style.italic = false,
            Self::Underline => style.underline = false,
            Self::Strike => style.strike = false,
            Self::Code => style.code = false,
            Self::Color(_) => style.color = None,
            Self::Highlight(_) => style.highlight = None,
            Self::Size(_) => style.size = Size::Normal,
        }
        style
    }
}
