//! Thèmes clair et sombre (F-08). RG-39 : seul endroit du code qui manipule des couleurs.

use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    sync::LazyLock,
};

use eframe::egui::{self, Color32, CursorIcon, Stroke, Visuals};
use serde::{Deserialize, Deserializer, de::Error as _};

use crate::core::{
    code_colors::CodeToken,
    settings::ThemeChoice,
    themes::{NativeTheme, Rgb, Role, SCHEMA},
};

#[cfg(test)]
#[path = "theme_test.rs"]
mod theme_test;

static LIGHT: LazyLock<Theme> = LazyLock::new(|| built_in(NativeTheme::Light));
static DARK: LazyLock<Theme> = LazyLock::new(|| built_in(NativeTheme::Dark));

thread_local! {
    /// Le thème affiché à la place de Clair ou de Sombre : « Sombre 2 » (RG-594) ou un thème personnalisé
    /// (RG-601). Seul le thread de l'interface dessine, donc lit les couleurs.
    static INSTEAD: RefCell<Option<Theme>> = const { RefCell::new(None) };
    /// Augmente à chaque changement de couleur.
    static CHANGES: Cell<u64> = const { Cell::new(0) };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Base {
    Light,
    Dark,
}

#[derive(Debug, Deserialize)]
struct Theme {
    schema: u32,
    // Lu par `core::themes`, affiché dans les Réglages.
    #[allow(dead_code)]
    name: String,
    base: Base,
    colors: Colors,
    syntax: Syntax,
    /// RG-627 : toutes les autres sections, chacune à un outil.
    #[serde(flatten)]
    tools: BTreeMap<String, BTreeMap<String, HexColor>>,
}

#[derive(Clone, Copy, Debug, Deserialize)]
struct HexColor(#[serde(deserialize_with = "hex_color")] Color32);

/// RG-343 : la coloration d'un bloc de code.
#[derive(Clone, Copy, Debug, Deserialize)]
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

/// RG-39 : les couleurs, nommées par leur rôle. Les thèmes livrés les donnent toutes.
#[derive(Clone, Copy, Debug, Deserialize)]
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
fn built_in(theme: NativeTheme) -> Theme {
    parse(&theme.source()).expect("built-in theme file is valid")
}

/// Donne les deux thèmes à egui.
pub fn install(ctx: &egui::Context) {
    for theme in [&*LIGHT, &*DARK] {
        give(ctx, theme);
    }
}

fn give(ctx: &egui::Context, theme: &Theme) {
    let base = match theme.base {
        Base::Light => egui::Theme::Light,
        Base::Dark => egui::Theme::Dark,
    };
    ctx.set_visuals_of(base, visuals(theme));
}

/// RG-605 : affiche ce fichier de thème à la place de Clair ou de Sombre, selon sa base. `None` : Clair et
/// Sombre. À rappeler dès qu'une de ses couleurs change.
pub fn show_instead(ctx: &egui::Context, source: Option<&str>) {
    install(ctx);
    let theme = source.and_then(|source| parse(source).ok());
    if let Some(theme) = &theme {
        give(ctx, theme);
    }
    INSTEAD.set(theme);
    CHANGES.set(CHANGES.get() + 1);
}

/// Change avec les couleurs affichées : un texte déjà coloré est alors à refaire.
pub fn version(visuals: &Visuals) -> u64 {
    // Clair et Sombre ont toujours la même.
    if INSTEAD.with_borrow(Option::is_some) {
        2 + CHANGES.get()
    } else {
        u64::from(visuals.dark_mode)
    }
}

/// RG-606 : pour montrer une couleur qui n'est pas celle du thème.
pub fn color(rgb: Rgb) -> Color32 {
    let [red, green, blue] = rgb;
    Color32::from_rgb(red, green, blue)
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

/// RG-583 : dans un bloc de code, qui a ce fond.
pub fn block_line_number(visuals: &Visuals, fill: Color32) -> Color32 {
    let weak = visuals.weak_text_color();
    weak.lerp_to_gamma(fill, 0.5)
}

/// La couleur d'une réussite. egui n'a pas de place pour elle dans ses `Visuals`.
pub fn success(visuals: &Visuals) -> Color32 {
    shown(visuals, |theme| theme.colors.success)
}

/// RG-343
pub fn syntax(visuals: &Visuals) -> Syntax {
    shown(visuals, |theme| theme.syntax)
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

/// RG-627 : une couleur d'un outil, donnée par son rôle dans le dossier de cet outil.
pub fn tool_color(visuals: &Visuals, role: Role) -> Color32 {
    let found = shown(visuals, |theme| {
        let color = theme.tools.get(role.section)?.get(role.key);
        color.map(|HexColor(color)| *color)
    });
    // Un thème affiché a toutes ses couleurs : seule une faute de frappe dans un rôle arrive ici.
    debug_assert!(found.is_some(), "{role:?} is in no theme");
    found.unwrap_or_else(|| visuals.text_color())
}

/// Une couleur ou un groupe du thème affiché.
fn shown<T>(visuals: &Visuals, read: impl Fn(&Theme) -> T) -> T {
    let base = if visuals.dark_mode { &DARK } else { &LIGHT };
    INSTEAD.with_borrow(|instead| match instead {
        Some(theme) if theme.base == base.base => read(theme),
        _ => read(base),
    })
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
    // RG-712 : le fond d'un champ est celui de la page.
    visuals.extreme_bg_color = colors.background;
    visuals.faint_bg_color = colors.surface_hover;
    visuals.weak_text_color = Some(colors.text_muted);
    visuals.hyperlink_color = colors.info;
    visuals.warn_fg_color = colors.warning;
    visuals.error_fg_color = colors.error;
    // RG-739 : tous les boutons d'egui. Un élément dessiné à la main le fait lui-même.
    visuals.interact_cursor = Some(CursorIcon::PointingHand);
    visuals.text_cursor.stroke.color = colors.accent;
    visuals.selection.bg_fill = colors.accent;
    visuals.selection.stroke = Stroke::new(1.0, colors.text_on_accent);

    // RG-700, RG-712 : un bouton se voit à son fond. Sa bordure n'apparaît qu'avec le clavier.
    let soft = colors.surface.lerp_to_gamma(colors.surface_hover, 0.5);
    let widgets = &mut visuals.widgets;
    for (widget, fill, outline) in [
        (&mut widgets.noninteractive, colors.surface, colors.border),
        (&mut widgets.inactive, soft, NO_FILL),
        (&mut widgets.hovered, colors.surface_hover, NO_FILL),
        (&mut widgets.active, colors.surface_hover, colors.accent),
        (&mut widgets.open, colors.surface_hover, NO_FILL),
    ] {
        widget.bg_fill = fill;
        widget.weak_bg_fill = fill;
        widget.bg_stroke = Stroke::new(1.0, outline);
        widget.fg_stroke.color = colors.text;
    }
    visuals
}
