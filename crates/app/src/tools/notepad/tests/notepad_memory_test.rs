//! La limite de mémoire, sa bande et les notes non enregistrées (RG-459 à RG-461).

use super::{
    domain::settings::MemoryLimit,
    notepad_notes_test::with_notes,
    notepad_saving_test::{file, reopen, seconds},
    *,
};

const CLOSE: &str = "Masquer ce message";

fn loaded(bench: &Bench) -> Vec<u32> {
    let mut ids: Vec<_> = bench.harness.state().loaded().map(|note| note.id).collect();
    ids.sort_unstable();
    ids
}

// RG-460 : toutes les notes ouvertes comptent, même libérées. Fermée, la bande attend le prochain dépassement.
#[test]
fn heavy_notes_are_announced() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &["0123456789", "0123456789"]);
    bench.harness.state_mut().memory = Some(15);
    bench.harness.run_steps(seconds(2.5));
    bench.settle();
    assert_eq!(loaded(&bench), [2]);
    let text = "Les notes ouvertes font 20 octets, pour une limite de 15 octets. Fermer celles qui ne sont plus nécessaires.";
    assert!(bench.has(text));
    let band = bench.rect(text);
    assert!(band.right() <= 852.0 && band.bottom() < bench.editor().top());
    bench.click(CLOSE);
    bench.type_text("a");
    assert!(!bench.has(text));

    // Une seule note ouverte : il n'y a rien à fermer.
    bench.click("Fermer : Note 1");
    assert!(!bench.has(CLOSE));
    bench.harness.state_mut().memory = Some(5);
    bench.harness.run_steps(3);
    assert!(!bench.has(CLOSE));
    bench.harness.state_mut().memory = Some(15);
    bench.harness.run_steps(3);
    bench.click("Nouvelle note");
    assert!(!bench.has(CLOSE));
    bench.type_text("bcdef");
    assert!(bench.has(CLOSE));
}

// RG-459 : la limite des réglages, et aucune sans limite.
#[test]
fn the_limit_follows_the_settings() {
    let folder = TestFolder::new();
    let mut bench = reopen(&folder);
    let line = "0123456789".repeat(100);
    // 6 Mo par note.
    let text = vec![line.as_str(); 6000].join("\n");
    for _ in 0..2 {
        bench.click("Nouvelle note");
        bench.paste(&text);
    }
    bench.settle();
    assert_eq!((loaded(&bench).len(), bench.has(CLOSE)), (2, false));
    bench.harness.state_mut().settings.memory_limit = MemoryLimit::Ten;
    bench.harness.run_steps(3);
    bench.settle();
    assert_eq!((loaded(&bench).len(), bench.has(CLOSE)), (1, true));
    bench.harness.state_mut().settings.memory_limit = MemoryLimit::None;
    bench.harness.run_steps(3);
    assert!(!bench.has(CLOSE));
}

// RG-461 : non enregistrée, elle reste en mémoire, ou revient de sa copie de secours, selon le réglage.
#[test]
fn an_unsaved_note_stays_or_rests_in_its_backup() {
    for keeps_unsaved in [true, false] {
        let folder = TestFolder::new();
        let mut bench = reopen(&folder);
        let tool = bench.harness.state_mut();
        tool.memory = Some(15);
        tool.settings.saves_notes = false;
        tool.settings.keeps_unsaved = keeps_unsaved;
        for text in ["premiere", "deuxieme"] {
            bench.click("Nouvelle note");
            bench.paste(text);
            bench.type_text("!");
        }
        bench.harness.run_steps(seconds(3.0));
        bench.settle();
        let expected: &[u32] = if keeps_unsaved { &[1, 2] } else { &[2] };
        assert_eq!(loaded(&bench), expected);
        let place = bench.tab("Note 1");
        bench.click_at(place);
        bench.settle();
        assert_eq!(bench.text(), "premiere!");
        assert!(bench.note().keeping.is_waiting_for_me());
        // RG-420 : avec son historique.
        bench.press(CTRL, Key::Z);
        assert_eq!(bench.text(), "premiere");
        bench.press(CTRL, Key::S);
        bench.settle();
        assert!(file(&folder, 1).ends_with("\npremiere\n"));
    }
}

fn kept(bench: &Bench) -> [usize; 2] {
    let data = bench.harness.state().kept_data(Language::French);
    let bytes: Vec<_> = data.iter().map(|data| data.bytes).collect();
    bytes.try_into().expect("two kinds of data")
}

fn forget(bench: &mut Bench, index: usize) {
    let key = bench.harness.state().kept_data(Language::French)[index].key;
    bench.harness.state_mut().forget(key);
    bench.settle();
}

// RG-621, RG-622 : les notes enregistrées quittent la mémoire et reviennent telles quelles, avec leur
// historique tant qu'il n'est pas vidé.
#[test]
fn hidden_notes_can_leave_the_memory() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &["un", "deux", "trois"]);
    bench.harness.run_steps(seconds(2.5));
    bench.settle();
    assert_eq!(loaded(&bench), [1, 2, 3]);
    let [notes, history] = kept(&bench);
    assert!(notes >= "undeux".len() && history > 0);
    forget(&mut bench, 0);
    assert_eq!((loaded(&bench), kept(&bench)[0]), (vec![3], 0));
    assert_eq!(bench.text(), "trois");
    let place = bench.tab("Note 1");
    bench.click_at(place);
    bench.settle();
    assert_eq!(bench.text(), "un");
    bench.press(CTRL, Key::Z);
    assert_eq!(bench.text(), "");
    bench.press(CTRL, Key::Y);

    // L'historique, celui des notes hors de la mémoire compris.
    forget(&mut bench, 1);
    assert_eq!(kept(&bench)[1], 0);
    for (name, text) in [("Note 1", "un"), ("Note 2", "deux"), ("Note 3", "trois")] {
        let place = bench.tab(name);
        bench.click_at(place);
        bench.settle();
        bench.press(CTRL, Key::Z);
        assert_eq!(bench.text(), text);
    }
    bench.type_text("!");
    bench.press(CTRL, Key::Z);
    assert_eq!(bench.text(), "trois");
}

// RG-622 : avec l'enregistrement manuel, une note non enregistrée reste en mémoire et n'est pas proposée.
#[test]
fn an_unsaved_note_is_never_offered() {
    let folder = TestFolder::new();
    let mut bench = reopen(&folder);
    bench.harness.state_mut().settings.saves_notes = false;
    for text in ["premiere", "deuxieme"] {
        bench.click("Nouvelle note");
        bench.paste(text);
    }
    bench.harness.run_steps(seconds(3.0));
    bench.settle();
    assert_eq!(kept(&bench)[0], 0);
    forget(&mut bench, 0);
    forget(&mut bench, 1);
    assert_eq!(loaded(&bench), [1, 2]);
    let place = bench.tab("Note 1");
    bench.click_at(place);
    assert_eq!(bench.text(), "premiere");
}
