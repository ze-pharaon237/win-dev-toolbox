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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Size {
    Small,
    #[default]
    Normal,
    Large,
    Title,
}

impl Size {
    pub const ALL: [Self; 4] = [Self::Small, Self::Normal, Self::Large, Self::Title];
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
