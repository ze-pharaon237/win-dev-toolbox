//! Le style des nouveaux accordéons et des nouvelles citations (F-92), et l'aspect des titres (F-94). Sans
//! egui (RG-19).

use serde::{Deserialize, Deserializer, Serialize, de::DeserializeOwned};

use super::text::{
    line::Line,
    line_kind::LineKind,
    style::{Size, Style},
};

#[cfg(test)]
#[path = "default_styles_test.rs"]
mod default_styles_test;

/// RG-677 : il est écrit dans la note, comme une mise en forme ordinaire (RG-680).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DefaultStyle {
    pub size: Size,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
}

impl DefaultStyle {
    /// RG-679 : s'ajoute à ce qui est déjà mis en forme. Une taille déjà choisie reste.
    pub fn add_to(self, style: Style) -> Style {
        Style {
            bold: style.bold || self.bold,
            italic: style.italic || self.italic,
            underline: style.underline || self.underline,
            strike: style.strike || self.strike,
            size: match style.size {
                Size::Normal => self.size,
                chosen => chosen,
            },
            ..style
        }
    }

    pub fn style(self) -> Style {
        self.add_to(Style::default())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct DefaultStyles {
    pub accordion: DefaultStyle,
    pub day: DefaultStyle,
    pub quote: DefaultStyle,
}

impl Default for DefaultStyles {
    /// RG-678
    fn default() -> Self {
        Self {
            accordion: DefaultStyle::default(),
            day: DefaultStyle {
                size: Size::H3,
                ..DefaultStyle::default()
            },
            quote: DefaultStyle::default(),
        }
    }
}

impl<'de> Deserialize<'de> for DefaultStyles {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        let (written, start) = (toml::Value::deserialize(from)?, Self::default());
        Ok(Self {
            accordion: line_or(&written, "accordion", start.accordion),
            day: line_or(&written, "day", start.day),
            quote: line_or(&written, "quote", start.quote),
        })
    }
}

/// Une ligne absente ou abîmée, modifiée à la main dans le fichier, reprend sa valeur de départ. Les autres
/// réglages restent.
fn line_or<T: DeserializeOwned>(written: &toml::Value, name: &str, start: T) -> T {
    let line = written.get(name).cloned();
    line.and_then(|line| line.try_into().ok()).unwrap_or(start)
}

impl DefaultStyles {
    pub fn of(&self, kind: &LineKind) -> Option<DefaultStyle> {
        match kind {
            LineKind::Accordion(accordion) if accordion.date.is_some() => Some(self.day),
            LineKind::Accordion(_) => Some(self.accordion),
            LineKind::Quote => Some(self.quote),
            _ => None,
        }
    }
}

/// RG-690
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TitleLook {
    pub bold: bool,
    pub bar: bool,
}

/// RG-691 : seulement à l'écran.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct TitleLooks {
    pub h1: TitleLook,
    pub h2: TitleLook,
    pub h3: TitleLook,
    pub h4: TitleLook,
    pub h5: TitleLook,
    pub h6: TitleLook,
}

impl Default for TitleLooks {
    /// Comme un rendu Markdown courant.
    fn default() -> Self {
        let bold = |bar| TitleLook { bold: true, bar };
        Self {
            h1: bold(true),
            h2: bold(true),
            h3: bold(false),
            h4: bold(false),
            h5: bold(false),
            h6: bold(false),
        }
    }
}

impl<'de> Deserialize<'de> for TitleLooks {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        let (written, start) = (toml::Value::deserialize(from)?, Self::default());
        Ok(Self {
            h1: line_or(&written, "h1", start.h1),
            h2: line_or(&written, "h2", start.h2),
            h3: line_or(&written, "h3", start.h3),
            h4: line_or(&written, "h4", start.h4),
            h5: line_or(&written, "h5", start.h5),
            h6: line_or(&written, "h6", start.h6),
        })
    }
}

impl TitleLooks {
    /// Dans l'ordre de `Size::TITLES`.
    pub fn all_mut(&mut self) -> [&mut TitleLook; 6] {
        [
            &mut self.h1,
            &mut self.h2,
            &mut self.h3,
            &mut self.h4,
            &mut self.h5,
            &mut self.h6,
        ]
    }

    /// RG-692 : rien si toute la ligne n'est pas un titre.
    pub fn of(&self, line: &Line) -> TitleLook {
        match line.title_level() {
            Some(1) => self.h1,
            Some(2) => self.h2,
            Some(3) => self.h3,
            Some(4) => self.h4,
            Some(5) => self.h5,
            Some(6) => self.h6,
            _ => TitleLook::default(),
        }
    }
}
