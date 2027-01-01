//! Les trois parties d'un token, chacune dans sa couleur (RG-504).

use eframe::egui::Visuals;

use crate::{
    tools::jwt::themes,
    ui::{components::text_field::Pieces, theme},
};

#[cfg(test)]
#[path = "token_colors_test.rs"]
mod token_colors_test;

/// Vide si le texte n'est pas un token signé : sans point, ou à cinq parties (RG-101).
pub(super) fn pieces(visuals: &Visuals, text: &str) -> Pieces {
    let dots: Vec<_> = text.match_indices('.').map(|(at, _)| at).take(3).collect();
    if dots.is_empty() || dots.len() > 2 {
        return Pieces::new();
    }
    let parts = [themes::HEADER, themes::CONTENT, themes::SIGNATURE];
    let mut parts = parts
        .into_iter()
        .map(|role| theme::tool_color(visuals, role));
    let mut pieces = Pieces::new();
    for dot in dots {
        pieces.extend(parts.next().map(|color| (dot, color)));
        pieces.push((dot + 1, visuals.weak_text_color()));
    }
    pieces.extend(parts.next().map(|color| (text.len(), color)));
    pieces
}
