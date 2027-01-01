//! Ce que le JWT propose de vider dans le panneau « Mémoire » (RG-621, RG-622, RG-629).

use eframe::egui::{Key, Modifiers};

use super::*;
use crate::core::kept_data::{KeptData, UNDO_HISTORY};

/// Un peu plus d'une seconde, en images : ce qui suit est une autre action.
const PAUSE: usize = 25;

fn history(bench: &Bench) -> KeptData {
    let data = bench.tool().kept_data(Language::French);
    assert_eq!(data.len(), 1);
    data[0]
}

fn undo(bench: &mut Bench) {
    let harness = &mut bench.harness;
    harness.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    bench.settle();
}

// RG-622 : ni les champs, ni les anciens tokens, ni l'état du token ne changent. RG-621 : 0 ensuite.
#[test]
fn clearing_the_undo_history_changes_no_text() {
    let mut bench = Bench::new();
    assert_eq!(history(&bench).bytes, 0);
    bench.paste("Token", &token_with("{\"a\":1}"));
    bench.paste_over("Token", &token_with("{\"a\":2}"));
    bench.paste("Signature", "un faux secret");
    bench.focus("Contenu");
    bench.harness.event(Input::Text("  ".to_owned()));
    bench.settle();
    let texts = |bench: &Bench| {
        let tool = bench.tool();
        let fields = tool.fields().map(|field| field.text().to_owned());
        (
            fields,
            tool.old_tokens.iter().count(),
            tool.original.clone(),
        )
    };
    let before = texts(&bench);
    assert!(before.1 > 0 && history(&bench).bytes > 0);
    bench.harness.state_mut().forget(UNDO_HISTORY);
    bench.settle();
    assert_eq!(history(&bench).bytes, 0);
    undo(&mut bench);
    assert_eq!(texts(&bench), before);

    // La modification suivante s'annule de nouveau.
    bench.harness.event(Input::Text(" ".to_owned()));
    bench.settle();
    assert_ne!(texts(&bench), before);
    undo(&mut bench);
    assert_eq!(texts(&bench).0[2], before.0[2]);
}

// RG-629 : cent modifications d'un gros texte ne gardent que ce qui a changé.
#[test]
fn many_changes_of_a_large_text_stay_light() {
    let mut bench = Bench::new();
    // Le clavier reste dans le champ, à la fin du texte.
    bench.paste("Contenu", &big_json(EDIT_LIMIT / 2));
    let size = bench.tool().content.text().len();
    let start = history(&bench).bytes;
    for _ in 0..20 {
        bench.harness.event(Input::Text(" ".to_owned()));
        bench.settle();
        // Une pause : chaque frappe est une action.
        bench.harness.run_steps(PAUSE);
    }
    assert_eq!(bench.tool().content.text().len(), size + 20);
    let added = history(&bench).bytes - start;
    assert!(added < size, "{added} / {size}");
    undo(&mut bench);
    assert_eq!(bench.tool().content.text().len(), size + 19);
}

// RG-621 : un gros texte supprimé compte en entier, et « Vider » le rend.
#[test]
fn a_large_removed_text_is_counted_then_released() {
    let mut bench = Bench::new();
    bench.paste("Contenu", &big_json(EDIT_LIMIT * 2));
    bench.harness.state_mut().content.toggle_lock();
    bench.settle();
    // Une pause : sinon, la suppression prolonge l'action d'avant, qui ne garde rien.
    bench.harness.run_steps(PAUSE);
    let size = bench.tool().content.text().len();
    let harness = &mut bench.harness;
    harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
    harness.run();
    harness.key_press(Key::Delete);
    bench.settle();
    assert!(bench.tool().content.text().is_empty());
    assert!(history(&bench).bytes >= size);
    bench.harness.state_mut().forget(UNDO_HISTORY);
    assert_eq!(history(&bench).bytes, 0);
}
