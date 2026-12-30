use super::*;

/// Le curseur est à la fin de cette ligne.
fn note_at(body: &str, line: usize) -> Editing {
    let mut editing = Editing::new(lines(body));
    let at = editing.text().line(line).text().len();
    editing.select(Selection::at(Place::new(line, at)));
    editing
}

fn body(editing: &Editing) -> String {
    written(editing.text().lines())
}

const OPEN: &str = "<details open><summary>a</summary>\n";
const CLOSED: &str = "<details><summary>a</summary>\n";
const END: &str = "</details>\n";

// RG-335, RG-408 : `Entrée` à la fin d'une ligne de chaque type, puis une lettre.
#[test]
fn enter_starts_a_line_of_the_same_kind() {
    for (before, after) in [
        ("a\n", "a\nX\n".to_owned()),
        ("- a\n", "- a\n- X\n".to_owned()),
        ("- [x] a\n", "- [x] a\n- [ ] X\n".to_owned()),
        // Elle ne prend pas les sous-tâches de la ligne du dessus.
        ("- [ ] a\n  - b\n", "- [ ] a\n  - [ ] X\n  - b\n".to_owned()),
        ("```\na\n```\n", "```\na\nX\n```\n".to_owned()),
        (&format!("{OPEN}b\n{END}"), format!("{OPEN}X\nb\n{END}")),
        (
            &format!("{CLOSED}b\n{END}c\n"),
            format!("{CLOSED}b\n{END}X\nc\n"),
        ),
    ] {
        let mut editing = note_at(before, 0);
        editing.start_line();
        editing.type_text("X");
        assert_eq!(body(&editing), after, "{before}");
        editing.undo();
        editing.undo();
        assert_eq!(body(&editing), before);
    }
}

#[test]
fn enter_on_an_empty_line_goes_back_to_text() {
    for before in ["- \n", "- [ ] \n"] {
        let mut editing = note_at(before, 0);
        editing.start_line();
        assert_eq!(body(&editing), "\n");
    }
    // RG-410 : la dernière ligne d'un bloc de code, mais pas une ligne vide au milieu.
    let mut editing = note_at("```\na\n\n```\n", 1);
    editing.start_line();
    assert_eq!(body(&editing), "```\na\n```\n\n");
    let mut editing = note_at("```\na\n\nb\n```\n", 1);
    editing.start_line();
    assert_eq!(body(&editing), "```\na\n\n\nb\n```\n");
}

// Au début d'une ligne, c'est elle qui descend : une tâche terminée le reste.
#[test]
fn enter_at_the_start_pushes_the_line_down() {
    let mut editing = Editing::new(lines("- [x] a\n  - b\n"));
    editing.start_line();
    assert_eq!(body(&editing), "- [ ] \n- [x] a\n  - b\n");
    assert_eq!(editing.selection().cursor, Place::new(1, 0));
}

// RG-407 : au début d'une ligne, dans chaque type.
#[test]
fn backspace_at_the_start_gives_a_text_first() {
    for (before, after) in [
        ("x\n- a\n", "x\na\n"),
        ("x\n- [x] a\n  - b\n", "x\na\n- b\n"),
        (
            "x\n<details date=2026-12-23><summary>a</summary>\n- b\n  - c\n</details>\n",
            "x\na\n- b\n  - c\n",
        ),
    ] {
        let mut editing = Editing::new(lines(before));
        editing.move_to(Place::new(1, 0), false);
        editing.erase(Reach::PreviousLetter);
        assert_eq!(body(&editing), after);
        editing.erase(Reach::PreviousLetter);
        assert!(body(&editing).starts_with("xa\n"), "{before}");
        editing.undo();
        editing.undo();
        assert_eq!(body(&editing), before);
    }
}

// RG-333, RG-334 : dix niveaux dans chaque type, puis un onzième refusé.
#[test]
fn tab_goes_down_to_the_tenth_level() {
    for mark in ["- ", "- [ ] "] {
        let mut editing = Editing::new(lines(&format!("{mark}a\n").repeat(11)));
        for line in 1..11 {
            editing.move_to(Place::new(line, 0), false);
            for _ in 0..12 {
                editing.change_level(true);
            }
        }
        let levels = editing.text().lines().iter().map(|line| line.level());
        assert_eq!(
            levels.collect::<Vec<_>>(),
            [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 9]
        );
        // Tout descendre d'un coup est refusé aussi.
        let revision = editing.revision();
        editing.move_to(Place::default(), false);
        editing.change_level(true);
        assert_eq!(editing.revision(), revision);
    }
}

// RG-333 : chaque type dans chaque conteneur, et retour.
#[test]
fn every_kind_fits_in_every_container() {
    let inside = [
        "b\n",
        "- b\n",
        "- [ ] b\n",
        "```\nb\n```\n",
        "<details open><summary>b</summary>\n</details>\n",
    ];
    for container in [
        "- a\n",
        "- [ ] a\n",
        "<details open><summary>a</summary>\n</details>\n",
    ] {
        for kind in inside {
            let before = format!("{container}{kind}");
            let mut editing = Editing::new(lines(&before));
            // Un bloc de code entier : `Tab` dedans ajoute un retrait au code.
            editing.move_to(Place::new(0, 0), false);
            editing.move_to(Place::new(1, 1), true);
            let is_code = editing.text().line(1).kind().is_code();
            if !is_code {
                editing.move_to(Place::new(1, 0), false);
                editing.change_level(true);
                assert_eq!(editing.text().line(1).level(), 1, "{before}");
                editing.change_level(false);
                assert_eq!(body(&editing), before);
            }
        }
    }
}

// RG-408 : les sous-tâches suivent.
#[test]
fn the_content_follows_its_line() {
    let mut editing = Editing::new(lines("- a\n- b\n  - c\n- d\n"));
    editing.move_to(Place::new(1, 0), false);
    editing.change_level(true);
    assert_eq!(body(&editing), "- a\n  - b\n    - c\n- d\n");
    editing.change_level(false);
    assert_eq!(body(&editing), "- a\n- b\n  - c\n- d\n");
    // Plusieurs lignes à la fois.
    select(&mut editing, (1, 0), (3, 1));
    editing.change_level(true);
    assert_eq!(body(&editing), "- a\n  - b\n    - c\n  - d\n");
    assert_eq!(editing.selected_lines().len(), 3);
}

#[test]
fn a_line_entering_a_closed_accordion_opens_it() {
    let mut editing = note_at(&format!("{CLOSED}b\n{END}c\n"), 2);
    editing.change_level(true);
    assert_eq!(body(&editing), format!("{OPEN}b\nc\n{END}"));
}

// RG-334 : dans un bloc de code, c'est le code qui bouge.
#[test]
fn tab_indents_code() {
    let before = "```\nun\n\n  deux\n```\n";
    let mut editing = note_at(before, 0);
    editing.change_level(true);
    assert_eq!(editing.text().line(0).text(), "un    ");
    editing.undo();
    select(&mut editing, (0, 1), (2, 3));
    editing.change_level(true);
    assert_eq!(body(&editing), "```\n    un\n\n      deux\n```\n");
    assert_eq!(editing.selection().anchor, Place::new(0, 5));
    editing.change_level(false);
    assert_eq!(body(&editing), before);
    editing.change_level(false);
    assert_eq!(body(&editing), "```\nun\n\ndeux\n```\n");
    let revision = editing.revision();
    editing.change_level(false);
    assert_eq!(editing.revision(), revision);
}

// RG-409
#[test]
fn a_button_changes_the_kind_of_the_selected_lines() {
    let mut editing = Editing::new(lines("a\n\n- b\n- [x] c\n"));
    select(&mut editing, (0, 0), (3, 1));
    editing.toggle_kind(&LineKind::TASK);
    assert_eq!(body(&editing), "- [ ] a\n\n- [ ] b\n- [x] c\n");
    editing.toggle_kind(&LineKind::TASK);
    assert_eq!(body(&editing), "a\n\nb\nc\n");
    editing.move_to(Place::new(1, 0), false);
    editing.toggle_kind(&LineKind::Bullet);
    editing.type_text("X");
    assert_eq!(body(&editing), "a\n- X\nb\nc\n");
}

// RG-339 : la mise en forme et les sous-tâches ne changent pas.
#[test]
fn a_task_done_then_undone_is_unchanged() {
    let before = "- [ ] un **mot**\n  - [ ] deux\n";
    let mut editing = Editing::new(lines(before));
    editing.toggle_done(0);
    assert_eq!(body(&editing), "- [x] un **mot**\n  - [ ] deux\n");
    editing.toggle_done(0);
    assert_eq!(body(&editing), before);
    editing.undo();
    editing.undo();
    editing.redo();
    assert!(body(&editing).starts_with("- [x]"));
}

// RG-327, RG-328 : une copie mixte garde ses types, à la place d'une ligne vide comme dans un texte.
#[test]
fn a_mixed_selection_is_pasted_with_its_kinds() {
    let copied = lines("- [ ] un\n  - deux\n```\ncode\n```\n");
    let mut editing = note_at(&format!("{OPEN}\n{END}"), 1);
    editing.paste(copied.clone());
    let expected = format!("{OPEN}- [ ] un\n  - deux\n```\ncode\n```\n{END}");
    assert_eq!(body(&editing), expected);
    // Au milieu d'un texte : sa fin n'entre pas dans le code.
    let mut editing = Editing::new(lines("avant après\n"));
    editing.move_to(Place::new(0, 6), false);
    editing.paste(copied);
    assert_eq!(body(&editing), "avant un\n- deux\n```\ncode\n```\naprès\n");
    // Sous une tâche qui a des sous-tâches : elle les garde.
    let mut editing = note_at("- [ ] a\n  - b\n", 0);
    editing.paste(CopiedText::default().paste("1\n2", false));
    assert_eq!(body(&editing), "- [ ] a1\n  2\n  - b\n");
}
