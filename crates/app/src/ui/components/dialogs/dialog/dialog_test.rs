use eframe::egui::Rect;
use egui_kittest::{Harness, kittest::Queryable};

use super::*;

// fix-0006 : une question courte, juste après une longue, garde sa propre hauteur.
#[test]
fn a_short_question_is_not_as_tall_as_the_previous_one() {
    let mut harness = Harness::builder()
        .with_size(vec2(900.0, 700.0))
        .build_ui_state(
            |ui, lines: &mut usize| {
                show(
                    ui.ctx(),
                    "Titre",
                    [(true, "Oui"), (false, "Non")],
                    false,
                    |ui| {
                        for _ in 0..*lines {
                            ui.label("ligne");
                        }
                    },
                );
            },
            1,
        );
    // Du titre au bouton.
    let height = |harness: &Harness<'_, usize>| {
        let rect = |name: &str| -> Rect { harness.get_by_label(name).rect() };
        rect("Oui").bottom() - rect("Titre").top()
    };
    harness.run_steps(5);
    let short = height(&harness);
    *harness.state_mut() = 15;
    harness.run_steps(5);
    assert!(height(&harness) > short + 100.0);
    *harness.state_mut() = 1;
    harness.run_steps(5);
    assert!((height(&harness) - short).abs() < 1.0);
}
