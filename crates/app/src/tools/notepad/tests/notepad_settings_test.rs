//! L'effet des réglages de l'outil (F-75).

use super::{
    domain::{notes::trash::Kept, settings::SizeLimit},
    notepad_notes_test::with_notes,
    notepad_saving_test::seconds,
    *,
};

const MEGABYTE: usize = 1024 * 1024;

// RG-369 : juste en dessous, puis juste au-dessus de chaque limite. La note ne change pas.
#[test]
fn a_paste_over_the_limit_is_refused() {
    for (limit, count) in [(SizeLimit::One, 1), (SizeLimit::Five, 5)] {
        let mut bench = Bench::new("");
        bench.harness.state_mut().settings.size_limit = limit;
        // Des lignes d'un Ko, retour à la ligne compris.
        let line = "x".repeat(1023);
        let lines = vec![line; count * 1024];
        let text = lines.join("\n");
        assert_eq!(text.len(), count * MEGABYTE - 1);
        bench.paste(&text);
        bench.paste("yy");
        let refused = format!(
            "Collage refusé : la note dépasserait {count} Mo. Cette limite se change dans les réglages du Bloc-notes."
        );
        assert!(bench.has(&refused));
        assert_eq!(bench.note().editing.text().size(), text.len());
        bench.paste("y");
        assert_eq!(bench.note().editing.text().size(), text.len() + 1);
        assert!(!bench.has(&refused));
        // RG-430 : la frappe n'est jamais bloquée.
        bench.type_text("zz");
        assert_eq!(bench.note().editing.text().size(), text.len() + 3);
    }
}

// RG-369, RG-430 : une limite baissée laisse la note telle quelle, et un bloc agrandi compte toute la note.
#[test]
fn the_limit_counts_the_whole_note() {
    let text = format!("{}\n```\na\n```\n", "x".repeat(MEGABYTE - 4));
    let mut bench = Bench::of(&text);
    bench.harness.state_mut().settings.size_limit = SizeLimit::One;
    bench.press(CTRL, Key::End);
    bench.click("Agrandir");
    let size = bench.note().editing.text().size();
    bench.paste("bbbb");
    assert_eq!(bench.note().editing.text().size(), size);
    bench.paste("b");
    assert_eq!(bench.note().editing.text().size(), size + 1);
}

// RG-395 : rien n'est converti, et les boutons marchent toujours.
#[test]
fn typing_can_stay_as_it_is() {
    let mut bench = Bench::new("");
    bench.harness.state_mut().settings.converts_markdown = false;
    let typed = "# **a** [] [b](https://c.test)";
    bench.type_text(typed);
    assert_eq!(bench.text(), typed);
    assert!(bench.formatted(bold()).is_empty());
    bench.press(CTRL, Key::A);
    bench.click("Gras");
    assert_eq!(bench.formatted(bold()), [typed]);
}

// RG-431 : « Toujours » le dit dans la corbeille.
#[test]
fn a_note_can_be_kept_forever() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &["un"]);
    bench.settle();
    bench.harness.state_mut().settings.trash_kept = Kept::Always;
    bench.choose(bench.note_row("Note 1"), "Supprimer");
    bench.settle();
    bench.click_trash();
    assert!(bench.has("Conservée sans limite de durée"));
}

// F-75 : chaque réglage se choisit, et le dossier est mesuré.
#[test]
fn every_setting_is_chosen() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &["un", "deux"]);
    bench.harness.run_steps(seconds(5.0));
    bench.settle();
    let window = WindowBuilder::new().size(852.0, 2000.0);
    let tool = bench.harness.into_tool();
    let mut harness = window.build(tool, |ui, tool: &mut NotepadTool| {
        tool.follow(ui.ctx());
        show_all_settings(ui, tool, Language::French);
    });
    for name in ["5 Mo", "100 Mo", "90 jours"] {
        harness.get_by_label(name).click();
        harness.run_steps(3);
    }
    // RG-747 : 21 lignes, puis de nouveau 20.
    let by_default = "Par défaut : Lignes affichées d'un bloc de code";
    for (button, lines) in [("Augmenter", 21), (by_default, 20), ("Augmenter", 21)] {
        harness.get_by_label(button).click();
        harness.run_steps(3);
        assert_eq!(harness.state().settings.short_block.lines(), lines);
    }
    // RG-450, RG-461, RG-395 : chacun sa ligne.
    for name in [
        "Enregistrer les notes automatiquement",
        "Enregistrer les fichiers automatiquement",
        "Mettre en forme pendant la saisie",
        "Conserver en mémoire les notes non enregistrées",
    ] {
        harness.get_by_role_and_label(Role::Switch, name).click();
        harness.run_steps(3);
    }
    let settings = &harness.state().settings;
    assert_eq!(settings.size_limit, SizeLimit::Five);
    assert!(!settings.converts_markdown && !settings.keeps_unsaved);
    assert!(!settings.saves_notes && !settings.saves_files);
    assert_eq!(settings.memory_limit.megabytes(), Some(100));
    assert_eq!(settings.trash_kept, Kept::Quarter);
    for _ in 0..1000 {
        if harness.state().measured.is_some() {
            break;
        }
        thread::sleep(Duration::from_millis(1));
        harness.run_steps(1);
    }
    harness.run_steps(2);
    let (count, size) = harness.state().measured.expect("a size");
    assert_eq!(count, 2);
    harness.get_by_label(&format!("session/notes · 2 notes · {size} octets"));
    harness.get_by_label("Ouvrir le dossier").click();
    harness.run_steps(2);
}
