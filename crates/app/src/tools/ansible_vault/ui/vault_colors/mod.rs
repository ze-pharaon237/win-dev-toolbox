//! Les couleurs de « Chiffré », de « Clair » et de la liste (RG-541, RG-542, RG-546).

use eframe::egui::Visuals;

use crate::{
    core::code_colors::CodeToken,
    tools::ansible_vault::{domain::vault::pasted_text::MARKER, themes},
    ui::{
        components::text_field::{Colors, Pieces},
        theme::{self, Color},
    },
};

#[cfg(test)]
#[path = "vault_colors_test.rs"]
mod vault_colors_test;

const YAML: &str = "yaml";

/// RG-541 : un YAML, où les vaults ont leurs propres couleurs.
pub(super) const ENCRYPTED: Colors<'static> = Colors::CodeExcept(YAML, vault_line);
/// RG-542
pub(super) const CLEAR_YAML: Colors<'static> = Colors::Code(YAML);
pub(super) const CLEAR_JSON: Colors<'static> = Colors::Code("json");
/// RG-546 : une valeur seule.
pub(super) const CLEAR_VALUE: Colors<'static> = Colors::Pieces(&whole_value);

/// RG-546
pub(super) fn name(visuals: &Visuals) -> Color {
    theme::syntax_color(visuals, CodeToken::Key)
}

/// RG-546
pub(super) fn value(visuals: &Visuals) -> Color {
    theme::syntax_color(visuals, CodeToken::Text)
}

fn whole_value(visuals: &Visuals, text: &str) -> Pieces {
    vec![(text.len(), value(visuals))]
}

/// Une ligne de chiffres suit toujours la première ligne d'un vault, ou d'autres chiffres : ailleurs dans
/// un YAML, un nombre reste un nombre.
fn vault_line(visuals: &Visuals, line: &str, above: Option<Color>) -> Option<Color> {
    let line = line.trim();
    if line.starts_with(MARKER) {
        return Some(theme::tool_color(visuals, themes::HEADER));
    }
    let is_digits = !line.is_empty() && line.bytes().all(|byte| byte.is_ascii_hexdigit());
    (above.is_some() && is_digits).then(|| visuals.weak_text_color())
}
