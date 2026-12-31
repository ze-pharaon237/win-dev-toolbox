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

// RG-460 : tous les onglets comptent, même libérés. Fermée, la bande attend le prochain dépassement.
#[test]
fn heavy_tabs_are_announced() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &["0123456789", "0123456789"]);
    bench.harness.state_mut().memory = Some(15);
    bench.harness.run_steps(seconds(2.5));
    bench.settle();
    assert_eq!(loaded(&bench), [2]);
    let text = "Les onglets ouverts font 20 octets, pour une limite de 15 octets. Fermer ceux qui ne sont plus nécessaires.";
    assert!(bench.has(text));
    let band = bench.rect(text);
    assert!(band.right() <= 852.0 && band.bottom() < bench.editor().top());
    bench.click(CLOSE);
    bench.type_text("a");
    assert!(!bench.has(text));

    // Un seul onglet : il n'y a rien à fermer.
    bench.click("Fermer l'onglet : Note 1");
    assert!(!bench.has(CLOSE));
    bench.harness.state_mut().memory = Some(5);
    bench.harness.run_steps(3);
    assert!(!bench.has(CLOSE));
    bench.harness.state_mut().memory = Some(15);
    bench.harness.run_steps(3);
    bench.click("Nouvelle");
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
        bench.click("Nouvelle");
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
            bench.click("Nouvelle");
            bench.paste(text);
            bench.type_text("!");
        }
        bench.harness.run_steps(seconds(3.0));
        bench.settle();
        let expected: &[u32] = if keeps_unsaved { &[1, 2] } else { &[2] };
        assert_eq!(loaded(&bench), expected);
        let place = bench.rect("Note 1").left_center() + vec2(12.0, 0.0);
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
