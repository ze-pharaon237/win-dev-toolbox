use super::*;
use crate::tools::notepad::domain::written_test::{lines, written};

/// Un jour de décembre 2026 au premier niveau, avec une ligne dedans.
fn day(day: u32) -> String {
    format!(
        "<details open date=2026-12-{day:02}><summary>jour {day}</summary>\ndans {day}\n</details>\n"
    )
}

fn editing(parts: &[&str]) -> Editing {
    Editing::new(lines(&parts.concat()))
}

fn texts(editing: &Editing) -> Vec<&str> {
    let lines = editing.text.lines().iter();
    lines.map(|line| line.text()).collect()
}

/// Les titres du premier niveau et les textes entre eux.
fn first_level(editing: &Editing) -> Vec<&str> {
    let lines = editing.text.lines().iter();
    let lines = lines.filter(|line| line.level() == 0);
    lines.map(|line| line.text()).collect()
}

fn line_of(editing: &Editing, text: &str) -> usize {
    let found = texts(editing).iter().position(|line| *line == text);
    found.expect("the line")
}

fn put_cursor(editing: &mut Editing, text: &str) {
    let line = line_of(editing, text);
    editing.move_to(Place::new(line, 2), false);
}

fn date_of(day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, day).expect("a date")
}

// RG-785, RG-788 : l'exemple de la fiche, dans les deux ordres.
#[test]
fn days_swap_places_and_the_rest_stays() {
    let idea = "<details open><summary>Idées</summary>\n\nune\n\n</details>\n";
    let all = [&*day(23), "Un texte\n", &day(21), idea, &day(22)];
    let mut note = editing(&all);
    let before = written(note.text.lines());
    let mut sorted_before = texts(&note)
        .join("\n")
        .split('\n')
        .map(str::to_owned)
        .collect::<Vec<_>>();
    note.sort_days(DaysPart::Whole, DaysOrder::OldestFirst);
    assert_eq!(
        first_level(&note),
        ["jour 21", "Un texte", "jour 22", "Idées", "jour 23"]
    );
    let text = texts(&note).join("\n");
    assert!(
        text.contains("jour 21\n\ndans 21") || text.contains("jour 21\ndans 21"),
        "{text}"
    );
    // Aucune ligne perdue ni ajoutée.
    let mut sorted_after: Vec<_> = texts(&note).iter().map(|line| (*line).to_owned()).collect();
    sorted_before.sort();
    sorted_after.sort();
    assert_eq!(sorted_after, sorted_before);

    // RG-790 : une seule action, dans les deux sens.
    let after = written(note.text.lines());
    note.undo();
    assert_eq!(written(note.text.lines()), before);
    note.redo();
    assert_eq!(written(note.text.lines()), after);

    note.sort_days(DaysPart::Whole, DaysOrder::NewestFirst);
    assert_eq!(
        first_level(&note),
        ["jour 23", "Un texte", "jour 22", "Idées", "jour 21"]
    );
}

// RG-788 : la date compte, pas le titre. Deux fois la même date, et des années différentes.
#[test]
fn only_the_date_matters() {
    let titled = |date: &str, title: &str| {
        format!("<details date={date}><summary>{title}</summary>\n\n{title}.\n\n</details>\n")
    };
    let all = [
        titled("2027-01-01", "a"),
        titled("2026-12-31", "z"),
        titled("2026-12-31", "b"),
        titled("2025-06-01", "m"),
    ];
    let mut note = Editing::new(lines(&all.concat()));
    note.sort_days(DaysPart::Whole, DaysOrder::OldestFirst);
    assert_eq!(first_level(&note), ["m", "z", "b", "a"]);
    note.sort_days(DaysPart::Whole, DaysOrder::NewestFirst);
    assert_eq!(first_level(&note), ["a", "z", "b", "m"]);
    // Repliés avant, repliés après (RG-790).
    assert!(
        note.text
            .lines()
            .iter()
            .filter(|line| line.level() == 0)
            .all(|line| line.kind().is_closed())
    );
}

// RG-786 : le curseur dans un jour, entre deux, au début et à la fin. Son jour est compris des deux côtés.
#[test]
fn a_part_is_sorted_alone() {
    let all = [&*day(5), &day(4), "milieu\n", &day(3), &day(2)];
    let after = |cursor: &str, part| {
        let mut note = editing(&all);
        put_cursor(&mut note, cursor);
        let plan = note.days_plan(part, DaysOrder::OldestFirst);
        note.sort_days(part, DaysOrder::OldestFirst);
        let titles = first_level(&note).join(" ").replace("jour ", "");
        (plan.count(), titles)
    };
    for (cursor, part, count, expected) in [
        ("dans 4", DaysPart::AboveCursor, 2, "4 5 milieu 3 2"),
        ("dans 4", DaysPart::BelowCursor, 3, "5 2 milieu 3 4"),
        ("milieu", DaysPart::AboveCursor, 2, "4 5 milieu 3 2"),
        ("milieu", DaysPart::BelowCursor, 2, "5 4 milieu 2 3"),
        ("jour 5", DaysPart::AboveCursor, 1, "5 4 milieu 3 2"),
        ("jour 5", DaysPart::BelowCursor, 4, "2 3 milieu 4 5"),
        ("dans 2", DaysPart::AboveCursor, 4, "2 3 milieu 4 5"),
        ("dans 2", DaysPart::BelowCursor, 1, "5 4 milieu 3 2"),
    ] {
        let expected = (count, expected.to_owned());
        assert_eq!(after(cursor, part), expected, "{cursor} {part:?}");
    }
}

// RG-786 : les jours touchés par la sélection, dans un sens ou dans l'autre.
#[test]
fn a_selection_is_sorted_alone() {
    let all = [&*day(5), &day(4), &day(3), &day(2)];
    let mut note = editing(&all);
    let (from, to) = (line_of(&note, "dans 4"), line_of(&note, "jour 3"));
    for (anchor, cursor) in [
        (Place::new(from, 1), Place::new(to, 2)),
        (Place::new(to, 2), Place::new(from, 1)),
    ] {
        note.select(Selection { anchor, cursor });
        assert_eq!(
            note.days_plan(DaysPart::Selection, DaysOrder::OldestFirst)
                .count(),
            2
        );
    }
    // Arrêtée au début du titre suivant, elle n'en prend rien.
    note.select(Selection {
        anchor: Place::new(from, 1),
        cursor: Place::new(to, 0),
    });
    assert_eq!(
        note.days_plan(DaysPart::Selection, DaysOrder::OldestFirst)
            .count(),
        1
    );
    note.select(Selection {
        anchor: Place::new(from, 1),
        cursor: Place::new(to, 2),
    });
    note.sort_days(DaysPart::Selection, DaysOrder::OldestFirst);
    assert_eq!(first_level(&note), ["jour 5", "jour 3", "jour 4", "jour 2"]);
}

// RG-787, RG-789, RG-791 : ce que la fenêtre annonce.
#[test]
fn the_plan_says_what_will_move() {
    let nested = "<details open><summary>Idées</summary>\n<details date=2026-12-09><summary>rangé</summary>\nx\n</details>\n</details>\n";
    let all = [
        "avant\n",
        &*day(3),
        "Relire\n\n",
        &day(1),
        nested,
        &day(2),
        "après\n",
    ];
    let note = editing(&all);
    let plan = note.days_plan(DaysPart::Whole, DaysOrder::OldestFirst);
    assert_eq!((plan.count(), plan.moved(), plan.nested), (3, 3, 1));
    assert_eq!(plan.dates(), Some((date_of(1), date_of(3))));
    // Ni ce qui est avant ou après les jours, ni les lignes vides.
    let between = [line_of(&note, "Relire"), line_of(&note, "Idées")];
    assert_eq!(plan.between, between);
    // Du plus récent au plus ancien, le premier est déjà à sa place.
    let plan = note.days_plan(DaysPart::Whole, DaysOrder::NewestFirst);
    assert_eq!(plan.moved(), 2);

    let mut note = editing(&[&*day(1), &day(2)]);
    let plan = note.days_plan(DaysPart::Whole, DaysOrder::OldestFirst);
    assert!(plan.moved() == 0 && plan.between.is_empty());
    let revision = note.revision();
    note.sort_days(DaysPart::Whole, DaysOrder::OldestFirst);
    assert_eq!(note.revision(), revision);
}

// RG-790 : le curseur suit sa ligne, dans un jour ou entre deux.
#[test]
fn the_cursor_follows_its_line() {
    let long = format!(
        "{}un\ndeux\n",
        day(1).replace("</details>\n", "de plus\n\n</details>\n")
    );
    let all = [&*day(3), "milieu\n", &day(2), &*long];
    for text in [
        "jour 3", "dans 3", "milieu", "dans 2", "de plus", "un", "deux",
    ] {
        let mut note = editing(&all);
        let line = line_of(&note, text);
        note.restore_cursor(Place::new(line, 1));
        note.sort_days(DaysPart::Whole, DaysOrder::OldestFirst);
        let cursor = note.selection().cursor;
        assert_eq!((note.text.line(cursor.line).text(), cursor.at), (text, 1));
        // RG-756 : personne ne l'a encore placé.
        assert!(!note.is_cursor_placed, "{text}");
    }
}

// RG-784
#[test]
fn nested_days_do_not_light_the_button() {
    let nested = "<details open date=2026-12-01><summary>a</summary>\n<details date=2026-12-02><summary>b</summary>\nx\n</details>\n</details>\n";
    assert_eq!(count_days(&lines(nested)), 1);
    assert_eq!(count_days(&lines(&[day(1), day(2)].concat())), 2);
}
