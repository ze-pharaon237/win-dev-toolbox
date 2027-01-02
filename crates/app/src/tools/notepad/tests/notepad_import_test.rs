//! Les tâches plus faciles à saisir, et une note `.ngbmd` importée ou collée (evol-0029, F-103, RG-779 à
//! RG-783, RG-792 à RG-794).

use std::fs;

use super::{notepad_open_test::outside, notepad_saving_test::reopen, *};
use crate::system::windows_identity::Verification;

const GUIDE: &str = include_str!("../../../../../../docs/bloc-notes/format-ngbmd.md");
const ENTER: Key = Key::Enter;

/// L'exemple complet de la doc du format : le dernier, avec son en-tête.
fn documented() -> String {
    let examples = GUIDE.split("```ngbmd\n").skip(1);
    let examples = examples.map(|rest| rest.split("\n```\n").next().unwrap_or_default());
    let whole = examples.filter(|example| example.starts_with("ngblays-note:"));
    let last = whole.last().expect("a whole example");
    format!("{last}\n")
}

impl Bench {
    fn type_line(&mut self, text: &str) {
        self.type_text(text);
        self.press(Modifiers::NONE, ENTER);
    }

    /// Tous les textes à l'écran.
    fn screen(&self) -> String {
        self.harness.painted().join("\n")
    }

    fn undo(&mut self) {
        self.press(CTRL, Key::Z);
    }

    fn import(&mut self, file: &Path) {
        self.pick(file);
        self.wait(|tool| tool.reading.is_empty());
        self.harness.run_steps(4);
    }
}

// RG-780 : au début d'une ligne, même après des espaces, sous une tâche ou un texte.
#[test]
fn a_task_can_be_indented_with_spaces() {
    let mut bench = Bench::new("");
    for (above, typed, expected) in [
        ("", "[] a", "- [ ] a\n"),
        ("", "  [] a", "- [ ] a\n"),
        ("- [ ] haut\n", "  [] a", "- [ ] haut\n  - [ ] a\n"),
        ("- [ ] haut\n", " [] a", "- [ ] haut\n- [ ] a\n"),
        ("- [ ] haut\n", "    [] a", "- [ ] haut\n  - [ ] a\n"),
        (
            "- un\n  - deux\n",
            "    [] a",
            "- un\n  - deux\n    - [ ] a\n",
        ),
        ("- un\n", "                    [] a", "- un\n  - [ ] a\n"),
        ("texte\n", "  [] a", "texte\n- [ ] a\n"),
    ] {
        bench.write_again(&format!("{above}\n"));
        let last = bench.note().editing.text().lines().len() - 1;
        // Une ligne vide, au premier niveau.
        bench.put_cursor(last, 0);
        bench.type_text(typed);
        assert_eq!(bench.body(), expected, "{typed:?}");
    }
}

// RG-792, RG-793
#[test]
fn a_task_can_end_a_line() {
    let mut bench = Bench::new("");
    for (typed, expected) in [
        ("Acheter du pain []", "- [ ] Acheter du pain\n- [ ] \n"),
        ("Acheter [] demain", "Acheter [] demain\n\n"),
        ("int[]", "int[]\n\n"),
        ("int[] x", "int[] x\n\n"),
        ("[]", "[]\n\n"),
        ("un \\[]", "un \\\\[]\n\n"),
    ] {
        bench.write_again("\n");
        bench.type_line(typed);
        assert_eq!(bench.body(), expected, "{typed:?}");
    }
    // Ailleurs qu'au bout de la ligne, `Entrée` la coupe seulement.
    bench.write_again("un deux []\n");
    bench.put_cursor(0, 3);
    bench.press(Modifiers::NONE, ENTER);
    assert_eq!(bench.body(), "un \ndeux []\n");
}

// RG-779 : les caractères reviennent, et un bloc de code ne change pas.
#[test]
fn the_typed_characters_come_back() {
    let mut bench = Bench::new("");
    bench.write_again("- haut\n\n");
    bench.put_cursor(1, 0);
    bench.type_text("  [] ");
    assert_eq!(bench.body(), "- haut\n  - [ ] \n");
    bench.undo();
    assert_eq!(bench.text(), "haut\n  [] ");

    bench.write_again("\n");
    bench.type_line("pain []");
    bench.undo();
    assert_eq!(bench.text(), "pain []\n");

    bench.write_again("\n");
    bench.type_text("  \\[] a");
    assert_eq!(bench.text(), "  [] a");

    bench.write_again("```\nx\n```\n");
    bench.put_cursor(0, 1);
    bench.type_line(" = []");
    bench.type_text("  [] ");
    assert_eq!(bench.text(), "x = []\n  [] ");
}

// RG-794 : les mêmes règles pour chaque ligne collée. RG-779 : `Ctrl` + `Z` rend le texte collé.
#[test]
fn pasted_lines_follow_the_same_rules() {
    let pasted = "[] un\n  [] deux\n    [] trois\nAcheter du pain []\nAcheter [] demain\nint[]\n- [] puce\n- puce []\n\\[] non\n```\nx = []\n[] y\n```";
    let expected = "- [ ] un\n  - [ ] deux\n    - [ ] trois\n- [ ] Acheter du pain\nAcheter [] demain\nint[]\n- [ ] puce\n- [ ] puce\n[] non\n```\nx = []\n[] y\n```\n";
    let mut bench = Bench::new("");
    bench.paste(pasted);
    assert_eq!(bench.body(), expected);
    bench.undo();
    assert_eq!(bench.text(), pasted);
    // `Ctrl` + `Maj` + `V` : tel quel.
    bench.write_again("\n");
    let shifted = CTRL | Modifiers::SHIFT;
    bench.harness.key_press_modifiers(shifted, Key::V);
    bench.harness.step();
    bench.paste("[] un\nAcheter []");
    assert_eq!(bench.text(), "[] un\nAcheter []");
}

// RG-781, RG-783 : l'exemple complet de la doc, importé puis collé, donne la même note.
#[test]
fn the_documented_note_is_imported_or_pasted() {
    let (folder, elsewhere) = (TestFolder::new(), TestFolder::new());
    let file = outside(&elsewhere, "ancien.ngbmd", documented());
    let mut bench = reopen(&folder);
    bench.import(&file);
    assert!(bench.harness.state().opens.asked.is_none());
    let name = documented();
    let name = name
        .lines()
        .nth(1)
        .and_then(|line| line.strip_prefix("name: "));
    assert_eq!(bench.shown_name().as_deref(), name);
    let body = bench.body();
    assert!(body.contains("date=2026-12-23"), "{body}");
    assert_eq!(fs::read_to_string(&file).expect("a file"), documented());

    bench.click("Nouvelle note");
    bench.paste(&documented());
    assert_eq!(bench.body(), body);
    // Sans l'en-tête, et avec les fins de ligne de Windows.
    let text = documented();
    let (_, text) = text.split_once("\n---\n").expect("a header");
    bench.write_again("\n");
    bench.paste(&text.replace('\n', "\r\n"));
    assert_eq!(bench.body(), body);
    bench.undo();
    assert!(bench.text().contains("<details"));
}

// RG-781, RG-782 : sans nom, sans en-tête, mal écrit, ou d'une version plus récente.
#[test]
fn a_damaged_note_still_opens() {
    let (folder, elsewhere) = (TestFolder::new(), TestFolder::new());
    let mut bench = reopen(&folder);
    for (name, text) in [
        ("sans nom", "ngblays-note: 5\nname: \n---\n- un\n"),
        ("sans en-tete", "- un\n"),
    ] {
        bench.import(&outside(&elsewhere, &format!("{name}.ngbmd"), text));
        assert_eq!(bench.shown_name().as_deref(), Some(name));
        assert_eq!(bench.body(), "- un\n");
    }
    let broken = "ngblays-note: 5\nname: cassée\n---\nun\n<details><summary>a</summary>\n";
    bench.import(&outside(&elsewhere, "c.ngbmd", broken));
    assert_eq!(bench.shown_name().as_deref(), Some("cassée"));
    assert!(matches!(bench.note().view, View::Source(_)));
    let problem = bench.screen();
    assert!(
        problem.contains("Ligne 2 : cet accordéon n'est jamais fermé"),
        "{problem}"
    );

    let count = bench.list().iter().count();
    for (text, expected) in [
        (
            &b"ngblays-note: 99\nname: a\n---\nx\n"[..],
            "version plus récente",
        ),
        (b"\xff\xfe\x00", "texte"),
        (
            b"ngblays-note: 4\nname: a\nencrypted: windows\n---\nAAAA\n",
            "Windows ne peut pas déchiffrer ce fichier",
        ),
    ] {
        bench.import(&outside(&elsewhere, "d.ngbmd", text));
        assert_eq!(bench.list().iter().count(), count);
        let painted = bench.screen();
        assert!(painted.contains(expected), "{expected}: {painted}");
    }
}

// RG-781 : déposé, sans question.
#[test]
fn a_note_can_be_dropped() {
    let (folder, elsewhere) = (TestFolder::new(), TestFolder::new());
    let file = outside(&elsewhere, "Journal.NGBMD", "- un\n");
    let mut bench = reopen(&folder);
    bench.drop_files(&[&file]);
    bench.wait(|tool| tool.reading.is_empty());
    bench.harness.run_steps(4);
    assert_eq!(bench.shown_name().as_deref(), Some("Journal"));
    assert_eq!(bench.body(), "- un\n");
}

// RG-526, RG-781 : une note verrouillée reste chiffrée, et Windows me reconnaît avant de la montrer.
#[test]
fn a_locked_note_is_checked_before_its_import() {
    let (folder, elsewhere) = (TestFolder::new(), TestFolder::new());
    let note = domain::markdown::note_format::Note {
        name: "secrète".to_owned(),
        lines: lines("faux secret\n"),
        protection: domain::notes::protection::Protection::Password,
        ..Default::default()
    };
    let text = domain::markdown::note_format::write(&note).expect("encrypted");
    let file = outside(&elsewhere, "s.ngbmd", text);
    for (answer, is_imported) in [
        (Verification::Cancelled, false),
        (Verification::Accepted, true),
    ] {
        let mut bench = reopen(&folder);
        let count = bench.list().iter().count();
        bench.harness.state_mut().encryption.ask = Arc::new(move |_, _, _| answer);
        bench.pick(&file);
        bench.wait(|tool| tool.reading.is_empty());
        bench.wait(|tool| tool.opens.locked.is_none() && tool.encryption.check.is_none());
        bench.wait(|tool| tool.reading.is_empty());
        bench.harness.run_steps(4);
        assert_eq!(
            bench.list().iter().count(),
            count + usize::from(is_imported)
        );
        assert_eq!(bench.screen().contains("faux secret"), is_imported);
        if is_imported {
            assert_eq!(bench.shown_name().as_deref(), Some("secrète"));
            assert_eq!(bench.close(), (None, true));
        }
    }
    // Rien n'est écrit en clair.
    for entry in fs::read_dir(folder.path().join("session/notes")).expect("a folder") {
        let path = entry.expect("an entry").path();
        if path.is_file() {
            let bytes = fs::read(&path).expect("a file");
            let text = String::from_utf8_lossy(&bytes);
            assert!(!text.contains("faux secret"), "{path:?}");
        }
    }
}

// RG-783 : avec une erreur, le texte est collé tel quel, et un message donne sa ligne.
#[test]
fn a_faulty_pasted_note_stays_as_it_is() {
    let pasted = "ngblays-note: 5\nname: a\n---\nun\n<details><summary>b</summary>";
    let mut bench = Bench::new("");
    bench.paste(pasted);
    assert_eq!(bench.text(), pasted);
    let painted = bench.screen();
    assert!(painted.contains("Ligne 5 : cet accordéon"), "{painted}");
    bench.type_text("x");
    assert!(!bench.screen().contains("Ligne 5"));
}

// RG-783 : un exemple dans un bloc de code n'est pas une note, et un fichier Markdown n'a pas d'accordéon.
#[test]
fn ordinary_markdown_is_still_markdown() {
    let mut bench = Bench::new("");
    bench.paste("# Titre\n```\n<details><summary>a</summary>\n```");
    assert_eq!(
        bench.body(),
        "<s:h1>Titre</s>\n```\n<details><summary>a</summary>\n```\n"
    );
    let (folder, elsewhere) = (TestFolder::new(), TestFolder::new());
    // RG-794 : un fichier lu ne suit pas les règles de la frappe.
    let file = outside(&elsewhere, "a.md", "[] un\nAcheter []\n");
    let mut bench = reopen(&folder);
    bench.open_as(&file, notepad_open_test::COPY);
    assert_eq!(bench.text(), "[] un\nAcheter []\n");
}
