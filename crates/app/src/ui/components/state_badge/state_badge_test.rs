use eframe::egui::{Context, RawInput, Shape, Theme};

use super::*;

// RG-160 : le texte et le bord ont la même couleur, différente pour chaque gravité.
#[test]
fn each_tone_has_its_color_in_both_themes() {
    let ctx = Context::default();
    theme::install(&ctx);
    for base in [Theme::Light, Theme::Dark] {
        ctx.set_theme(base);
        let mut colors = Vec::new();
        for tone in [
            Tone::Good,
            Tone::Neutral,
            Tone::Warning,
            Tone::Bad,
            Tone::Pending,
        ] {
            let output = ctx.run_ui(RawInput::default(), |ui| {
                show(ui, tone, "*", "State");
            });
            let shapes: Vec<_> = output.shapes.iter().map(|clipped| &clipped.shape).collect();
            let text = shapes.iter().find_map(|shape| match shape {
                Shape::Text(text) => Some(text.galley.job.sections[0].format.clone()),
                _ => None,
            });
            let text = text.expect("text of the badge");
            // RG-714 : une icône pleine, et aucun cadre.
            assert_eq!(text.font_id.family, style::filled_icons());
            let has_frame = shapes.iter().any(|shape| matches!(shape, Shape::Rect(_)));
            assert!(!has_frame, "{base:?} {tone:?}");
            let text = text.color;
            assert!(!colors.contains(&text), "{base:?} {tone:?}");
            colors.push(text);
            output.drop_without_applying_deltas();
        }
    }
}
