use eframe::egui::{Rect, Shape};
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

// RG-700, RG-713 : le bouton principal est rempli avec la couleur d'accent, ou en rouge s'il supprime. Lui seul.
#[test]
fn only_the_main_button_is_filled() {
    for removes in [false, true] {
        let mut harness = Harness::builder()
            .with_size(vec2(900.0, 700.0))
            .build_ui(move |ui| {
                let buttons = [(true, "Oui"), (false, "Non")];
                if removes {
                    show_removal(ui.ctx(), "Titre", buttons, false, |_| {});
                } else {
                    show(ui.ctx(), "Titre", buttons, false, |_| {});
                }
            });
        harness.run_steps(5);
        let visuals = harness.ctx.global_style().visuals.clone();
        let (accent, red) = (visuals.selection.bg_fill, visuals.error_fg_color);
        let main = harness.get_by_label("Oui").rect();
        let shapes = &harness.output().shapes;
        let filled: Vec<_> = shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                Shape::Rect(shape) if [accent, red].contains(&shape.fill) => {
                    assert!(main.expand(2.0).contains_rect(shape.rect));
                    Some(shape.fill)
                }
                _ => None,
            })
            .collect();
        assert_eq!(filled, [if removes { red } else { accent }]);
    }
}
