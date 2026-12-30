//! La place de la fenêtre, retenue d'une ouverture à l'autre (F-09, RG-486 à RG-489). Sans affichage.
//! Une position est en pixels, commune à tous les écrans. Une taille est en points : elle reste la même
//! sur un écran qui a un autre zoom.

use serde::{Deserialize, Deserializer, Serialize};

#[cfg(test)]
#[path = "window_place_test.rs"]
mod window_place_test;

/// RG-04 : taille minimale, en points.
pub const MIN_SIZE: [f32; 2] = [900.0, 600.0];
/// RG-488 : ce qui doit rester visible de la barre de titre pour l'attraper, en points.
const GRIP: [f32; 2] = [100.0, 20.0];

/// Section `[window]` de `settings.toml`. Ces noms ne changent plus.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct WindowPlace {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    /// RG-487 : la position et la taille sont alors celles d'avant l'agrandissement.
    pub maximized: bool,
}

/// Un écran : sa position et sa taille en pixels, et son zoom.
#[cfg_attr(
    not(any(windows, test)),
    expect(dead_code, reason = "seul Windows donne ses écrans")
)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Screen {
    pub position: [f32; 2],
    pub size: [f32; 2],
    pub scale: f32,
}

impl Screen {
    /// Assez de la barre de titre est sur cet écran pour l'attraper. En hauteur, seul son bord du haut
    /// compte.
    fn shows_title_bar(&self, place: &WindowPlace) -> bool {
        let [left, top] = self.position;
        let [right, bottom] = [left + self.size[0], top + self.size[1]];
        let window_right = place.x + place.width * self.scale;
        let visible = window_right.min(right) - place.x.max(left);
        visible >= GRIP[0] * self.scale
            && place.y >= top - GRIP[1] * self.scale
            && place.y + GRIP[1] * self.scale <= bottom
    }
}

impl WindowPlace {
    /// RG-489 : une valeur impossible, écrite à la main dans le fichier.
    fn is_possible(&self) -> bool {
        let values = [self.x, self.y, self.width, self.height];
        values.iter().all(|value| value.is_finite()) && self.width > 0.0 && self.height > 0.0
    }

    /// RG-488 : la même place, ramenée sur un écran présent. L'écran principal est le premier. Rien si
    /// aucun écran n'est connu.
    #[cfg_attr(
        not(any(windows, test)),
        expect(dead_code, reason = "seul Windows donne ses écrans")
    )]
    pub fn fitted(self, screens: &[Screen]) -> Option<Self> {
        let current = screens.iter().find(|screen| screen.shows_title_bar(&self));
        let screen = current.or(screens.first())?;
        let mut place = self;
        let axes = [
            (&mut place.x, &mut place.width),
            (&mut place.y, &mut place.height),
        ];
        for (axis, (position, size)) in axes.into_iter().enumerate() {
            let room = screen.size[axis] / screen.scale;
            let is_too_large = *size > room;
            // RG-04 passe avant : sur un écran trop petit, la fenêtre dépasse.
            *size = size.min(room).max(MIN_SIZE[axis]);
            if current.is_none() {
                let free = (screen.size[axis] - *size * screen.scale).max(0.0);
                *position = (screen.position[axis] + free / 2.0).round();
            } else if is_too_large {
                *position = screen.position[axis];
            }
        }
        Some(place)
    }
}

/// RG-489 : une section incorrecte est ignorée. Les autres réglages restent.
pub fn read_or_forget<'de, D: Deserializer<'de>>(from: D) -> Result<Option<WindowPlace>, D::Error> {
    let section = toml::Value::deserialize(from)?;
    let place: Option<WindowPlace> = section.try_into().ok();
    Ok(place.filter(WindowPlace::is_possible))
}
