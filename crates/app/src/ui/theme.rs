//! Thèmes clair et sombre (F-08). RG-39 : seul endroit du code qui manipule des couleurs.

use std::sync::LazyLock;

use eframe::egui::{self, Color32, Stroke, Visuals};
use serde::{Deserialize, Deserializer, de::Error as _};

use crate::core::{code_colors::CodeToken, settings::ThemeChoice};

#[cfg(test)]
#[path = "theme_test.rs"]
mod theme_test;

const LIGHT_SOURCE: &str = include_str!("../../themes/light.toml");
const DARK_SOURCE: &str = include_str!("../../themes/dark.toml");

static LIGHT: LazyLock<Theme> = LazyLock::new(|| built_in(LIGHT_SOURCE));
static DARK: LazyLock<Theme> = LazyLock::new(|| built_in(DARK_SOURCE));

/// Version du schéma des fichiers de thème.
const SCHEMA: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Base {
    Light,
    Dark,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Theme {
    schema: u32,
    // Affiché quand on pourra ajouter des thèmes (F-18).
    #[allow(dead_code)]
    name: String,
    base: Base,
    colors: Colors,
    text_colors: TextColors,
    highlights: Highlights,
    code: Code,
    syntax: Syntax,
    token: Token,
    vault: Vault,
    severity: SeverityColors,
}

/// RG-331 : les couleurs d'un texte mis en forme.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TextColors {
    #[serde(deserialize_with = "hex_color")]
    pub red: Color32,
    #[serde(deserialize_with = "hex_color")]
    pub orange: Color32,
    #[serde(deserialize_with = "hex_color")]
    pub green: Color32,
    #[serde(deserialize_with = "hex_color")]
    pub blue: Color32,
    #[serde(deserialize_with = "hex_color")]
    pub gray: Color32,
}

/// RG-331 : les surlignages, derrière un texte.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Highlights {
    #[serde(deserialize_with = "hex_color")]
    pub yellow: Color32,
    #[serde(deserialize_with = "hex_color")]
    pub green: Color32,
    #[serde(deserialize_with = "hex_color")]
    pub blue: Color32,
    #[serde(deserialize_with = "hex_color")]
    pub red: Color32,
}

/// RG-329 : le cadre du code dans le texte.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Code {
    #[serde(deserialize_with = "hex_color")]
    pub fill: Color32,
    #[serde(deserialize_with = "hex_color")]
    pub edge: Color32,
}

/// RG-343 : la coloration d'un bloc de code.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Syntax {
    #[serde(deserialize_with = "hex_color")]
    pub keyword: Color32,
    #[serde(deserialize_with = "hex_color")]
    pub text: Color32,
    #[serde(deserialize_with = "hex_color")]
    pub number: Color32,
    #[serde(deserialize_with = "hex_color")]
    pub comment: Color32,
    #[serde(deserialize_with = "hex_color")]
    pub key: Color32,
    #[serde(deserialize_with = "hex_color")]
    pub function: Color32,
    /// Un type ou une classe.
    #[serde(deserialize_with = "hex_color")]
    pub kind: Color32,
}

/// RG-504 : les trois parties d'un token.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Token {
    #[serde(deserialize_with = "hex_color")]
    pub header: Color32,
    #[serde(deserialize_with = "hex_color")]
    pub content: Color32,
    #[serde(deserialize_with = "hex_color")]
    pub signature: Color32,
}

/// RG-541 : un vault dans un YAML.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Vault {
    /// Sa première ligne, `$ANSIBLE_VAULT;…`.
    #[serde(deserialize_with = "hex_color")]
    pub header: Color32,
}

/// RG-551 : les gravités d'une vulnérabilité. Un trait n'est pas un texte : il peut être plus vif.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeverityColors {
    #[serde(deserialize_with = "hex_color")]
    pub critical: Color32,
    #[serde(deserialize_with = "hex_color")]
    pub high: Color32,
    #[serde(deserialize_with = "hex_color")]
    pub medium: Color32,
    #[serde(deserialize_with = "hex_color")]
    pub low: Color32,
    #[serde(deserialize_with = "hex_color")]
    pub critical_mark: Color32,
    #[serde(deserialize_with = "hex_color")]
    pub high_mark: Color32,
    #[serde(deserialize_with = "hex_color")]
    pub medium_mark: Color32,
    #[serde(deserialize_with = "hex_color")]
    pub low_mark: Color32,
}

/// RG-39 : les couleurs, nommées par leur rôle. Les thèmes livrés les donnent toutes.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Colors {
    #[serde(deserialize_with = "hex_color")]
    background: Color32,
    #[serde(deserialize_with = "hex_color")]
    surface: Color32,
    #[serde(deserialize_with = "hex_color")]
    surface_hover: Color32,
    #[serde(deserialize_with = "hex_color")]
    text: Color32,
    #[serde(deserialize_with = "hex_color")]
    text_muted: Color32,
    #[serde(deserialize_with = "hex_color")]
    border: Color32,
    #[serde(deserialize_with = "hex_color")]
    accent: Color32,
    #[serde(deserialize_with = "hex_color")]
    text_on_accent: Color32,
    #[serde(deserialize_with = "hex_color")]
    success: Color32,
    #[serde(deserialize_with = "hex_color")]
    warning: Color32,
    #[serde(deserialize_with = "hex_color")]
    error: Color32,
    #[serde(deserialize_with = "hex_color")]
    info: Color32,
}

/// Lit une couleur écrite « #rrggbb ».
fn hex_color<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Color32, D::Error> {
    let text = String::deserialize(deserializer)?;
    Color32::from_hex(&text).map_err(|_| D::Error::custom("expected a color like #rrggbb"))
}

fn parse(source: &str) -> Result<Theme, toml::de::Error> {
    let theme: Theme = toml::from_str(source)?;
    if theme.schema != SCHEMA {
        return Err(toml::de::Error::custom("unknown theme schema"));
    }
    Ok(theme)
}

/// Le fichier fait partie de l'exe et les tests le vérifient : une erreur ici est un bug.
fn built_in(source: &str) -> Theme {
    parse(source).expect("built-in theme file is valid")
}

/// Donne les deux thèmes à egui.
pub fn install(ctx: &egui::Context) {
    for theme in [&*LIGHT, &*DARK] {
        let base = match theme.base {
            Base::Light => egui::Theme::Light,
            Base::Dark => egui::Theme::Dark,
        };
        ctx.set_visuals_of(base, visuals(theme));
    }
}

/// RG-38 : sans choix de ma part, le thème est celui de Windows.
pub fn select(ctx: &egui::Context, choice: Option<ThemeChoice>) {
    ctx.set_theme(match choice {
        None => egui::ThemePreference::System,
        Some(ThemeChoice::Light) => egui::ThemePreference::Light,
        Some(ThemeChoice::Dark) => egui::ThemePreference::Dark,
    });
}

/// Une couleur du thème, pour la transmettre d'une fonction à l'autre sans en écrire une (RG-39).
pub type Color = Color32;

/// Un bouton sans fond (RG-592).
pub const NO_FILL: Color32 = Color32::TRANSPARENT;

/// RG-582 : un numéro de ligne, plus proche du fond qu'un texte. Sur un fond clair, un gris s'efface
/// plus vite.
pub fn line_number(visuals: &Visuals) -> Color32 {
    let fading = if visuals.dark_mode { 0.4 } else { 0.3 };
    let weak = visuals.weak_text_color();
    weak.lerp_to_gamma(visuals.window_fill, fading)
}

/// RG-583 : dans un bloc de code.
pub fn block_line_number(visuals: &Visuals) -> Color32 {
    let weak = visuals.weak_text_color();
    weak.lerp_to_gamma(code(visuals).fill, 0.5)
}

/// La couleur d'une réussite. egui n'a pas de place pour elle dans ses `Visuals`.
pub fn success(visuals: &Visuals) -> Color32 {
    shown(visuals).colors.success
}

/// RG-331
pub fn text_colors(visuals: &Visuals) -> &'static TextColors {
    &shown(visuals).text_colors
}

/// RG-331
pub fn highlights(visuals: &Visuals) -> &'static Highlights {
    &shown(visuals).highlights
}

/// RG-329
pub fn code(visuals: &Visuals) -> &'static Code {
    &shown(visuals).code
}

/// RG-343
pub fn syntax(visuals: &Visuals) -> &'static Syntax {
    &shown(visuals).syntax
}

/// RG-343, RG-505
pub fn syntax_color(visuals: &Visuals, token: CodeToken) -> Color32 {
    let colors = syntax(visuals);
    match token {
        CodeToken::Plain => visuals.text_color(),
        CodeToken::Keyword => colors.keyword,
        CodeToken::Text => colors.text,
        CodeToken::Number => colors.number,
        CodeToken::Comment => colors.comment,
        CodeToken::Key => colors.key,
        CodeToken::Function => colors.function,
        CodeToken::Type => colors.kind,
    }
}

/// RG-504
pub fn token(visuals: &Visuals) -> &'static Token {
    &shown(visuals).token
}

/// RG-541
pub fn vault(visuals: &Visuals) -> &'static Vault {
    &shown(visuals).vault
}

/// RG-551
pub fn severity(visuals: &Visuals) -> &'static SeverityColors {
    &shown(visuals).severity
}

fn shown(visuals: &Visuals) -> &'static Theme {
    if visuals.dark_mode { &DARK } else { &LIGHT }
}

/// Traduit les rôles du thème dans le vocabulaire d'egui.
fn visuals(theme: &Theme) -> Visuals {
    let colors = &theme.colors;
    let mut visuals = match theme.base {
        Base::Light => Visuals::light(),
        Base::Dark => Visuals::dark(),
    };

    visuals.panel_fill = colors.background;
    visuals.window_fill = colors.surface;
    visuals.window_stroke = Stroke::new(1.0, colors.border);
    visuals.extreme_bg_color = colors.surface;
    visuals.faint_bg_color = colors.surface_hover;
    visuals.weak_text_color = Some(colors.text_muted);
    visuals.hyperlink_color = colors.info;
    visuals.warn_fg_color = colors.warning;
    visuals.error_fg_color = colors.error;
    visuals.text_cursor.stroke.color = colors.accent;
    visuals.selection.bg_fill = colors.accent;
    visuals.selection.stroke = Stroke::new(1.0, colors.text_on_accent);

    let widgets = &mut visuals.widgets;
    for (widget, fill, outline) in [
        (&mut widgets.noninteractive, colors.surface, colors.border),
        (&mut widgets.inactive, colors.surface, colors.border),
        (&mut widgets.hovered, colors.surface_hover, colors.accent),
        (&mut widgets.active, colors.surface_hover, colors.accent),
        (&mut widgets.open, colors.surface_hover, colors.border),
    ] {
        widget.bg_fill = fill;
        widget.weak_bg_fill = fill;
        widget.bg_stroke = Stroke::new(1.0, outline);
        widget.fg_stroke.color = colors.text;
    }
    visuals
}
