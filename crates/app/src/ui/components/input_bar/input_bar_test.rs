use eframe::egui::{Event, Key, Shape};
use egui_kittest::kittest::Queryable;

use super::*;
use crate::test_bench::{ToolWindow, WindowBuilder};

const WIDTH: f32 = 180.0;

fn harness() -> ToolWindow<String> {
    WindowBuilder::new().build(String::new(), |ui, text: &mut String| {
        let bar = SearchBar {
            id: ui.make_persistent_id("test_search"),
            width: WIDTH,
            name: "Rechercher",
            clear: "Effacer",
            most_chars: 20,
        };
        bar.show(ui, text);
    })
}

// RG-699 : la croix n'est là que s'il y a un texte. Elle l'efface, et rend le clavier au champ.
#[test]
fn the_cross_clears_the_text() {
    let mut harness = harness();
    assert!(harness.query_by_label("Effacer").is_none());
    let empty = harness.get_by_role(Role::SearchInput).rect();
    harness.get_by_role(Role::SearchInput).focus();
    harness.run();
    harness.event(Event::Text("un texte".to_owned()));
    harness.run();
    assert_eq!(harness.state(), "un texte");
    let (field, cross) = (
        harness.get_by_role(Role::SearchInput).rect(),
        harness.get_by_label("Effacer").rect(),
    );
    // Rien ne bouge, et rien ne dépasse du cadre.
    assert_eq!(field, empty);
    assert!(field.right() <= cross.left());
    assert!(cross.right() - field.left() < WIDTH - PADDING_X);
    harness.get_by_label("Effacer").click();
    harness.run();
    assert_eq!(harness.state(), "");
    assert!(harness.query_by_label("Effacer").is_none());
    assert!(harness.get_by_role(Role::SearchInput).is_focused());
}

// RG-712 : une seule bordure, celle de la barre. egui en ajoute une autre autour d'un champ actif.
#[test]
fn the_active_field_has_no_frame_of_its_own() {
    let mut harness = harness();
    harness.get_by_role(Role::SearchInput).focus();
    harness.run();
    let accent = harness.ctx.global_style().visuals.widgets.active.bg_stroke;
    let mut edges = Vec::new();
    harness.each_shape(|shape| {
        if let Shape::Rect(frame) = shape
            && frame.stroke.width > 0.0
            && frame.stroke.color != NO_FILL
        {
            edges.push((frame.rect.width(), frame.stroke.color));
        }
    });
    assert_eq!(edges, [(WIDTH, accent.color)]);
}

// RG-703
#[test]
fn the_cross_works_with_the_keyboard() {
    let mut harness = harness();
    *harness.state_mut() = "un".to_owned();
    harness.run();
    for _ in 0..2 {
        harness.key_press(Key::Tab);
        harness.run();
    }
    assert!(harness.get_by_label("Effacer").is_focused());
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(harness.state(), "");
}
