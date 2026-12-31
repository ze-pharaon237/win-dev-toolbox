use eframe::egui::{PointerButton, accesskit::Role, vec2};
use egui_kittest::kittest::Queryable;

use super::*;
use crate::test_bench::{ToolWindow, WindowBuilder};

const TEXT: &str = "un deux trois";

fn id() -> Id {
    Id::unique("field")
}

fn window() -> ToolWindow<KeptSelection> {
    WindowBuilder::new().build(KeptSelection::default(), |ui, kept: &mut KeptSelection| {
        kept.give_focus(ui, id());
        kept.before_field(ui, id());
        let response = ui.add(TextEdit::singleline(&mut &*TEXT).id(id()));
        kept.after_field(ui, id());
        response.context_menu(|ui| {
            if ui.button("Tout").clicked() {
                kept.select_all(ui, id(), TEXT);
                ui.close();
            }
        });
        kept.after_menu(&response);
    })
}

fn length(window: &ToolWindow<KeptSelection>) -> usize {
    let state = TextEdit::load_state(&window.ctx, id());
    let range = state.and_then(|state| state.cursor.char_range());
    range.map_or(0, |range| {
        let range = range.as_sorted_char_range();
        range.end.0 - range.start.0
    })
}

// RG-149, RG-281 : un clic droit sur la sélection la garde, à côté il l'enlève.
#[test]
fn a_right_click_keeps_the_selection_under_it() {
    let mut window = window();
    let field = window.get_by_role(Role::TextInput).rect();
    let start = field.left_center() + vec2(8.0, 0.0);
    window.click_at(start);
    window.click_with(start, PointerButton::Secondary);
    window.click_at(window.center("Tout"));
    assert_eq!(length(&window), TEXT.len());
    // Le champ a repris le clavier.
    assert!(window.ctx.memory(|memory| memory.has_focus(id())));

    window.click_with(start, PointerButton::Secondary);
    assert!(window.state().is_menu_open());
    assert_eq!(length(&window), TEXT.len());
}
