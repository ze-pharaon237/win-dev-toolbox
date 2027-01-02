use chrono::NaiveDate;

use super::*;

const CLOSED: &str = "<details><summary>a</summary>\nb\n</details>\n";

fn body(editing: &Editing) -> String {
    written(editing.text().lines())
}

fn day(day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, day).expect("a valid date")
}

// RG-337, RG-412
#[test]
fn folding_moves_the_cursor_out_and_is_not_undone() {
    let mut editing = Editing::new(lines(
        "x\n<details open><summary>a</summary>\nb\n</details>\n",
    ));
    editing.type_text("y");
    editing.move_to(Place::new(2, 1), false);
    editing.toggle_fold(1);
    assert_eq!(editing.selection(), Selection::at(Place::new(1, 1)));
    editing.undo();
    assert_eq!(body(&editing), format!("x\n{CLOSED}"));
    // Le curseur saute ce qui est caché.
    editing.move_to(Place::new(1, 1), false);
    editing.step(Reach::NextLetter, false);
    assert_eq!(editing.selection().cursor, Place::new(1, 1));
    // Annuler dans un accordéon replié l'ouvre.
    editing.toggle_fold(1);
    editing.move_to(Place::new(2, 1), false);
    editing.type_text("c");
    editing.toggle_fold(1);
    editing.undo();
    assert!(editing.text().line(1).kind() == &LineKind::ACCORDION);
}

// RG-338, RG-411 : tout le contenu caché, ou le titre seul.
#[test]
fn a_selection_over_a_closed_accordion_takes_its_content() {
    let note = format!("x\n{CLOSED}y\n");
    let mut editing = Editing::new(lines(&note));
    select(&mut editing, (0, 1), (1, 1));
    assert_eq!(editing.selected_lines().len(), 3);
    editing.erase(Reach::PreviousLetter);
    assert_eq!(body(&editing), "x\ny\n");
    editing.undo();
    assert_eq!(body(&editing), note);
    editing.select_line(1);
    editing.type_text("titre");
    assert_eq!(body(&editing), note.replace(">a<", ">titre<"));
    // Toute la note, même si elle finit par un accordéon replié.
    let mut editing = Editing::new(lines(CLOSED));
    editing.select_all();
    assert_eq!(editing.selected_lines().len(), 2);
    editing.erase(Reach::NextLetter);
    assert!(editing.text().is_empty());
}

// RG-338 : effacer au bord l'ouvre, de chaque côté.
#[test]
fn erasing_at_the_edge_of_a_closed_accordion_opens_it() {
    let note = format!("x\n{CLOSED}y\n");
    for (place, reach) in [
        ((0, 1), Reach::NextLetter),
        ((1, 1), Reach::NextLetter),
        ((3, 0), Reach::PreviousLetter),
        ((3, 0), Reach::PreviousWord),
    ] {
        let mut editing = Editing::new(lines(&note));
        editing.move_to(Place::new(place.0, place.1), false);
        editing.erase(reach);
        assert_eq!(body(&editing), note.replace("<details>", "<details open>"));
    }
}

// RG-382 : depuis une ligne vide, un texte, une tâche, un titre ouvert et un titre replié.
#[test]
fn a_new_accordion_is_placed_from_the_cursor() {
    let new = "<details open><summary>X</summary>\n</details>\n";
    let open = CLOSED.replace("<details>", "<details open>");
    for (before, line, after) in [
        ("\nz\n".to_owned(), 0, format!("{new}z\n")),
        ("a\nz\n".to_owned(), 0, format!("a\n{new}z\n")),
        ("- a\n  - b\n".to_owned(), 0, format!("- a\n  - b\n{new}")),
        (format!("{open}z\n"), 0, format!("{open}{new}z\n")),
        (format!("{CLOSED}z\n"), 0, format!("{CLOSED}{new}z\n")),
        (
            "```\nun\ndeux\n```\n".to_owned(),
            0,
            format!("```\nun\ndeux\n```\n{new}"),
        ),
    ] {
        let mut editing = Editing::new(lines(&before));
        editing.move_to(Place::new(line, 0), false);
        editing.add_accordion();
        editing.type_text("X");
        assert_eq!(body(&editing), after);
        editing.undo();
        editing.undo();
        assert_eq!(body(&editing), before);
    }
}

// RG-383 : une seule ligne vide, même en cliquant deux fois.
#[test]
fn writing_below_adds_one_line() {
    for before in [CLOSED, "- a\n", "a\n"] {
        let mut editing = Editing::new(lines(before));
        editing.write_below();
        editing.write_below();
        assert_eq!(body(&editing), format!("{before}\n"));
        assert_eq!(editing.selection().cursor, editing.text().end());
    }
}

// RG-385, RG-396 : trois fois de suite, puis au bout. Le curseur suit.
#[test]
fn an_element_moves_among_its_neighbors() {
    let before = format!("{CLOSED}- 1\n  - 2\n```\nc\n```\n```\nd\n```\n");
    let mut editing = Editing::new(lines(&before));
    editing.move_to(Place::new(3, 1), false);
    // La sous-tâche est seule dans sa tâche.
    assert!(!editing.can_move(3, Direction::Up) && !editing.can_move(3, Direction::Down));
    assert_eq!(editing.move_element(3, Direction::Up), None);
    editing.move_to(Place::new(0, 1), false);
    let mut line = 0;
    for expected in [2, 3, 4] {
        line = editing
            .move_element(line, Direction::Down)
            .expect("a neighbor");
        assert_eq!(line, expected);
        assert_eq!(editing.selection().cursor, Place::new(line, 1));
    }
    let after = format!("- 1\n  - 2\n```\nc\n```\n```\nd\n```\n{CLOSED}");
    assert_eq!(body(&editing), after);
    assert_eq!(editing.move_element(line, Direction::Down), None);
    // Deux blocs de code échangés restent deux blocs.
    editing.move_element(2, Direction::Down);
    assert!(body(&editing).contains("```\nd\n```\n```\nc\n```\n"));
    for _ in 0..4 {
        editing.undo();
    }
    assert_eq!(body(&editing), before);
}

// RG-386
#[test]
fn a_whole_accordion_is_removed_then_restored() {
    for before in [format!("x\n{CLOSED}y\n"), format!("x\n{CLOSED}")] {
        let mut editing = Editing::new(lines(&before));
        editing.remove_element(1);
        assert_eq!(body(&editing), before.replace(CLOSED, ""));
        editing.undo();
        assert_eq!(body(&editing), before);
    }
    let mut editing = Editing::new(lines(CLOSED));
    editing.remove_element(0);
    assert!(editing.text().is_empty());
}

// RG-340, RG-341 : deux fois, avec un titre renommé, puis le lendemain.
#[test]
fn today_is_created_once_then_found_by_its_date() {
    let mut editing = Editing::new(lines("a\n"));
    editing.open_day(day(23), "Mercredi");
    editing.type_text("un");
    let first =
        "a\n<details open date=2026-12-23><summary><s:h3>Mercredi</s></summary>\nun\n</details>\n";
    assert_eq!(body(&editing), first);
    editing.select_line(1);
    editing.type_text("Renommé");
    editing.toggle_fold(1);
    editing.move_to(Place::new(0, 0), false);
    editing.open_day(day(23), "Mercredi");
    assert_eq!(editing.selection().cursor, Place::new(2, 2));
    assert_eq!(body(&editing), first.replace("Mercredi", "Renommé"));
    editing.open_day(day(24), "Jeudi");
    assert!(body(&editing).contains("</details>\n<details open date=2026-12-24>"));
    // Vidé, il reçoit une ligne où écrire.
    let mut editing = Editing::new(lines(
        "<details date=2026-12-23><summary>a</summary>\n</details>\n",
    ));
    editing.open_day(day(23), "Mercredi");
    editing.type_text("X");
    assert!(body(&editing).contains("</summary>\nX\n</details>"));
}

const NEW_DAY: &str =
    "<details open date=2026-12-23><summary><s:h3>jour</s></summary>\n\n</details>\n";

/// La note après la création d'un jour, curseur à la fin de cette ligne. Sans ligne : jamais placé. `NEW` :
/// le nouveau jour.
fn assert_new_day(source: &str, cursor: Option<usize>, expected: &str) {
    let mut editing = Editing::new(lines(source));
    // Là où il était la dernière fois : cela ne compte pas (RG-756).
    editing.restore_cursor(Place::default());
    if let Some(line) = cursor {
        editing.select(Selection::at(Place::new(
            line,
            editing.text().line(line).text().len(),
        )));
    }
    let before = body(&editing);
    let created = editing.open_day(day(23), "jour").expect("a new day");
    let message = format!("{cursor:?} in\n{source}");
    assert_eq!(
        body(&editing),
        expected.replace("NEW\n", NEW_DAY),
        "{message}"
    );
    let after = Selection::at(Place::new(created + 1, 0));
    assert_eq!(editing.selection(), after, "{message}");
    assert_eq!(editing.text().line(created).level(), 0, "{message}");
    editing.undo();
    assert_eq!(body(&editing), before, "{message}");
}

// RG-755 : au curseur, et toujours au premier niveau.
#[test]
fn a_day_is_created_at_the_cursor() {
    for (source, line, expected) in [
        ("a\n\nb\n", 1, "a\nNEW\nb\n"),
        ("a\n\nb\n", 0, "a\nNEW\n\nb\n"),
        ("- [ ] a\n  - b\n- c\n", 0, "- [ ] a\n  - b\nNEW\n- c\n"),
        ("- [ ] a\n  - b\n- c\n", 1, "- [ ] a\n  - b\nNEW\n- c\n"),
        ("```\na\nb\n```\nc\n", 0, "```\na\nb\n```\nNEW\nc\n"),
    ] {
        assert_new_day(source, Some(line), expected);
    }
    // Un titre ouvert ou replié, puis l'intérieur, sur une ligne vide ou dans un accordéon imbriqué.
    let inner = "<details open><summary>c</summary>\nd\n</details>";
    let open =
        format!("<details open date=2026-12-22><summary>a</summary>\nb\n\n{inner}\n</details>\n");
    for line in 0..=4 {
        assert_new_day(
            &format!("{open}e\n"),
            Some(line),
            &format!("{open}NEW\ne\n"),
        );
    }
    assert_new_day(
        &format!("{CLOSED}e\n"),
        Some(0),
        &format!("{CLOSED}NEW\ne\n"),
    );
}

// RG-756 : à la fin tant que le curseur n'a pas été placé.
#[test]
fn a_day_is_created_at_the_end_without_a_cursor() {
    for (source, expected) in [
        ("\n", "NEW\n"),
        ("a\nb\n", "a\nb\nNEW\n"),
        ("a\n\n", "a\nNEW\n"),
        (CLOSED, &format!("{CLOSED}NEW\n")),
    ] {
        assert_new_day(source, None, expected);
    }
    let mut editing = Editing::new(lines(&format!("- [ ] a\n{CLOSED}b\n")));
    // Ni l'un ni l'autre ne place le curseur.
    editing.toggle_done(0);
    editing.toggle_fold(1);
    assert_eq!(editing.open_day(day(23), "jour"), Some(4));
    // Le même endroit, mais choisi.
    let mut editing = Editing::new(lines("a\nb\n"));
    editing.move_to(Place::default(), false);
    assert_eq!(editing.open_day(day(23), "jour"), Some(1));
}

// RG-755 : aucun tri par date.
#[test]
fn days_are_not_sorted() {
    let mut editing = Editing::new(lines("haut\n"));
    for number in [20, 19, 21, 10, 15] {
        editing.open_day(day(number), &number.to_string());
    }
    let lines = editing.text().lines().iter();
    let titles = lines.filter(|line| matches!(line.kind(), LineKind::Accordion(_)));
    let titles: Vec<&str> = titles.map(|line| line.text()).collect();
    assert_eq!(titles, ["20", "19", "21", "10", "15"]);
}

// RG-375
#[test]
fn going_to_a_hidden_line_opens_what_hides_it() {
    let mut editing = Editing::new(lines(
        "<details><summary>a</summary>\n<details><summary>b</summary>\n- [ ] c\n</details>\n</details>\n",
    ));
    editing.go_to(2);
    assert_eq!(editing.selection().cursor, Place::new(2, 1));
    assert_eq!(body(&editing).matches("<details open>").count(), 2);
}
