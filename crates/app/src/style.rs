//! Style de base commun à toute l'appli (F-05) : police, tailles et espacements, sans couleur.

use std::{env, fs, path::PathBuf, sync::Arc};

use eframe::egui::{self, FontData, FontDefinitions, FontFamily, FontId, TextStyle, vec2};

#[cfg(test)]
#[path = "style_test.rs"]
mod style_test;

/// Marge autour du contenu d'une page.
pub const PAGE_MARGIN: i8 = 24;
/// Espace entre deux groupes d'une page.
pub const SECTION_SPACING: f32 = 16.0;
/// Titre d'un groupe : egui n'a pas de police grasse, c'est la taille qui le distingue.
pub const SECTION_TITLE_SIZE: f32 = 17.0;

/// Coins arrondis des cartes.
pub const CARD_RADIUS: u8 = 8;

const SYSTEM_FONT: &str = "Segoe UI";

pub fn install(ctx: &egui::Context) {
    ctx.set_fonts(fonts(system_font()));
    ctx.all_styles_mut(|style| {
        for (text_style, size) in [
            (TextStyle::Small, 12.0),
            (TextStyle::Body, 15.0),
            (TextStyle::Button, 15.0),
            (TextStyle::Heading, 22.0),
        ] {
            let font = FontId::new(size, FontFamily::Proportional);
            style.text_styles.insert(text_style, font);
        }
        style.spacing.item_spacing = vec2(8.0, 8.0);
        style.spacing.button_padding = vec2(10.0, 6.0);
        style.spacing.interact_size.y = 32.0;
        // Entre un bouton radio et son texte.
        style.spacing.icon_spacing = 8.0;
    });
}

/// ADR 0005 : Segoe UI, lue dans Windows. Absente ou illisible, la police intégrée la remplace.
fn system_font() -> Option<Vec<u8>> {
    let windows = PathBuf::from(env::var_os("SystemRoot")?);
    let bytes = fs::read(windows.join("Fonts").join("segoeui.ttf")).ok()?;
    is_truetype(&bytes).then_some(bytes)
}

/// Les premiers octets d'un fichier TrueType. egui ne supporte pas un fichier qui n'en est pas un.
fn is_truetype(bytes: &[u8]) -> bool {
    bytes.starts_with(&[0, 1, 0, 0])
}

/// La police du système passe en premier, puis les icônes, puis les polices intégrées.
fn fonts(system: Option<Vec<u8>>) -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    if let Some(bytes) = system {
        let data = Arc::new(FontData::from_owned(bytes));
        fonts.font_data.insert(SYSTEM_FONT.to_owned(), data);
        let family = fonts.families.entry(FontFamily::Proportional).or_default();
        family.insert(0, SYSTEM_FONT.to_owned());
    }
    egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
    fonts
}
