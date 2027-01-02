//! Style de base commun à toute l'appli (F-05) : police, tailles et espacements, sans couleur.

use std::{
    env,
    path::PathBuf,
    sync::{Arc, LazyLock},
};

use eframe::egui::{
    self, FontData, FontDefinitions, FontFamily, FontId, TextStyle,
    epaint::text::{Blob, FallbackRequest, FontInsert, Fonts, TextOptions},
    vec2,
};

use super::theme::Color;
use crate::system::mapped_file::MappedFile;

#[cfg(test)]
#[path = "style_test.rs"]
mod style_test;

/// Marge autour du contenu d'une page.
pub const PAGE_MARGIN: i8 = 24;
/// Espace entre deux groupes d'une page.
pub const SECTION_SPACING: f32 = 16.0;
/// Titre d'un groupe : c'est la taille qui le distingue.
pub const SECTION_TITLE_SIZE: f32 = 17.0;

/// Coins arrondis des cartes.
pub const CARD_RADIUS: u8 = 8;

const SYSTEM_FONT: &str = "Segoe UI";
const SYSTEM_BOLD_FONT: &str = "Segoe UI Bold";
const EMOJI_FONT: &str = "Segoe UI Emoji";
/// Son nom dans `egui-phosphor`.
const ICONS_FONT: &str = "phosphor";
const FILLED_ICONS_FONT: &str = "phosphor-fill";
/// Le milieu des icônes au-dessus de la ligne d'écriture, en part de leur taille : 448 sur 1024 dans leur
/// police.
const ICONS_CENTER: f32 = 0.4375;
/// Assez grand pour que les arrondis d'egui ne comptent pas.
const MEASURED_SIZE: f32 = 100.0;

/// RG-329 : le gras d'un texte mis en forme. egui n'en a pas : c'est une autre police.
pub fn bold() -> FontFamily {
    FontFamily::Name(SYSTEM_BOLD_FONT.into())
}

/// RG-714 : les icônes pleines. Elles ont les mêmes codes que les autres : c'est aussi une autre police.
pub fn filled_icons() -> FontFamily {
    FontFamily::Name(FILLED_ICONS_FONT.into())
}

pub fn install(ctx: &egui::Context) {
    ctx.set_fonts(fonts(
        system_font("segoeui.ttf"),
        system_font("segoeuib.ttf"),
    ));
    ctx.add_font_provider(Arc::new(emoji_font));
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

/// ADR 0005 : Segoe UI, lue dans Windows. Absente ou illisible, la police intégrée la remplace. Elle reste
/// dans son fichier : celle des emojis pèse plusieurs Mo.
fn system_font(file: &str) -> Option<Blob> {
    let windows = PathBuf::from(env::var_os("SystemRoot")?);
    let font = MappedFile::open(&windows.join("Fonts").join(file))?;
    is_truetype(font.as_ref()).then(|| Arc::new(font) as Blob)
}

/// ADR 0037 : les emojis, en couleur. egui l'appelle quand un caractère manque à
/// toutes les polices. Le fichier n'est donc lu que si je m'en sers, et une seule fois.
fn emoji_font(_request: &FallbackRequest<'_>) -> Option<FontInsert> {
    static FONT: LazyLock<Option<Blob>> = LazyLock::new(|| system_font("seguiemj.ttf"));
    let data = FontData::from_blob(Arc::clone(FONT.as_ref()?), 0);
    Some(FontInsert::new(EMOJI_FONT, data, Vec::new()))
}

/// Les premiers octets d'un fichier TrueType. egui ne supporte pas un fichier qui n'en est pas un.
fn is_truetype(bytes: &[u8]) -> bool {
    bytes.starts_with(&[0, 1, 0, 0])
}

/// fix-0005 : de combien descendre les icônes pour les centrer dans la hauteur d'une ligne, en part de la
/// taille du texte. egui les pose sur la ligne d'écriture du texte : cela dépend donc de sa police.
fn icons_offset(fonts: &FontDefinitions) -> f32 {
    let mut fonts = Fonts::new(TextOptions::default(), fonts.clone());
    let mut fonts = fonts.with_pixels_per_point(1.0);
    let font = FontId::proportional(MEASURED_SIZE);
    // La couleur ne sert à rien ici.
    let galley = fonts.layout_no_wrap("x".to_owned(), font, Color::default());
    let Some(letter) = galley.rows.first().and_then(|row| row.glyphs.first()) else {
        return 0.0;
    };
    let line_center = letter.font_ascent - letter.font_height / 2.0;
    ICONS_CENTER - line_center / MEASURED_SIZE
}

/// La police du système passe en premier, puis les icônes, puis les polices intégrées. Sans la police
/// grasse de Windows, le gras s'affiche en police normale.
fn fonts(system: Option<Blob>, system_bold: Option<Blob>) -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    if let Some(font) = system {
        let data = Arc::new(FontData::from_blob(font, 0));
        fonts.font_data.insert(SYSTEM_FONT.to_owned(), data);
        let family = fonts.families.entry(FontFamily::Proportional).or_default();
        family.insert(0, SYSTEM_FONT.to_owned());
    }
    let icons_offset = icons_offset(&fonts);
    egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
    let filled = egui_phosphor::Variant::Fill.font_bytes();
    egui_phosphor::add_font_bytes_as_family(&mut fonts, FILLED_ICONS_FONT, filled);
    for name in [ICONS_FONT, FILLED_ICONS_FONT] {
        if let Some(icons) = fonts.font_data.get_mut(name) {
            Arc::make_mut(icons).tweak.y_offset_factor = icons_offset;
        }
    }
    let mut names = fonts.families[&FontFamily::Proportional].clone();
    if let Some(font) = system_bold {
        let data = Arc::new(FontData::from_blob(font, 0));
        fonts.font_data.insert(SYSTEM_BOLD_FONT.to_owned(), data);
        names.insert(0, SYSTEM_BOLD_FONT.to_owned());
    }
    fonts.families.insert(bold(), names);
    fonts
}
