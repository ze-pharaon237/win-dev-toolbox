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
