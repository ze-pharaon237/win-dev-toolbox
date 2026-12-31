use eframe::egui::{Event, Key};

use super::*;

// RG-125, RG-150 : la taille décide, jusqu'à mon choix.
#[test]
fn the_lock_follows_the_size_until_i_choose() {
    let mut field = TextField::default();
    assert!(!field.is_locked());
    field.set("a".repeat(EDIT_LIMIT + 1));
    assert!(field.is_locked());
    field.toggle_lock();
    assert!(!field.is_locked());
    field.set("a".to_owned());
    field.toggle_lock();
    assert!(field.is_locked());
    field.set_lock(None);
    assert!(!field.is_locked());
}

// RG-188 : le champ garde les fins de ligne Windows du texte collé, mais Entrée n'ajoute que « \n ».
#[test]
fn the_field_keeps_windows_line_ends() {
    let texts = &crate::core::i18n::Language::French.texts().fields;
    let id = Id::unique("field_test");
    let mut harness = egui_kittest::Harness::new_ui_state(
        |ui, field: &mut TextField| {
            let title = ui.label(&texts.copy).id;
            let options = Options::new(id, title, "", texts, KILOBYTE);
            field.show(ui, &options);
        },
        TextField::default(),
    );
    harness.ctx.memory_mut(|memory| memory.request_focus(id));
    harness.run();
    harness.event(Event::Paste("un\r\ndeux\r\n".to_owned()));
    harness.run();
    assert_eq!(harness.state().text(), "un\r\ndeux\r\n");
    harness.key_press(Key::Enter);
    harness.run();
    harness.event(Event::Text("trois".to_owned()));
    harness.run();
    assert_eq!(harness.state().text(), "un\r\ndeux\r\n\ntrois");
}

// fix-0003 : un token se coupe au bord du champ, pas après un point ou un tiret.
#[test]
fn a_token_is_cut_at_the_edge_of_the_field() {
    let texts = &crate::core::i18n::Language::French.texts().fields;
    let id = Id::unique("cut_test");
    let token = format!("{}.{}-{}", "a".repeat(30), "b".repeat(50), "c".repeat(90));
    let mut field = TextField::default();
    field.set(token.clone());
    let mut harness = egui_kittest::Harness::builder()
        .with_size(vec2(400.0, 300.0))
        .build_ui_state(
            |ui, field: &mut TextField| {
                let title = ui.label(&texts.copy).id;
                let options = Options {
                    cuts_anywhere: true,
                    ..Options::new(id, title, "", texts, KILOBYTE)
                };
                field.show(ui, &options);
            },
            field,
        );
    harness.run();
    let shapes = &harness.output().shapes;
    let rows = shapes.iter().find_map(|clipped| match &clipped.shape {
        eframe::egui::Shape::Text(text) if text.galley.text() == token => {
            let rows = text.galley.rows.iter();
            Some(
                rows.map(|row| row.char_count_including_newline().0)
                    .collect::<Vec<_>>(),
            )
        }
        _ => None,
    });
    let rows = rows.expect("the painted token");
    let (last, full) = rows.split_last().expect("a row");
    assert!(full.len() > 1, "{rows:?}");
    // egui arrondit la place de chaque lettre : un caractère d'écart au plus.
    assert!(
        full.iter().all(|count| count.abs_diff(full[0]) <= 1),
        "{rows:?}"
    );
    assert!(*last <= full[0] + 1, "{rows:?}");
}
