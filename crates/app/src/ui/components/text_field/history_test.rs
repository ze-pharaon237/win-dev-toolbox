use super::*;
use crate::test_bench::{PIECES, Random};

fn at(place: usize) -> Selection {
    Selection {
        origin: place,
        cursor: place,
    }
}

/// Annule ou rétablit, et rend la sélection remise.
fn go(history: &mut History, way: Way, text: &mut String) -> Option<Selection> {
    let old = text.clone();
    let (selection, changed) = history.go(way, text)?;
    // Le reste du texte n'a pas bougé.
    assert_eq!(old[..changed.start], text[..changed.start]);
    let [old_end, end] = [changed.removed, changed.added].map(|length| changed.start + length);
    assert_eq!(old[old_end..], text[end..]);
    Some(selection)
}

/// Remplace une partie du texte, comme le champ.
fn change(history: &mut History, text: &mut String, part: Range<usize>, new: &str, now: f64) {
    let cursors = [at(part.start), at(part.start + new.len())];
    let edit = Edit {
        start: part.start,
        added: new.len(),
        removed: text[part.clone()].to_owned(),
    };
    text.replace_range(part, new);
    history.record(edit, cursors, now);
}

/// L'outil écrit lui-même.
fn write(history: &mut History, old: &str, new: &str) {
    history.changed_outside(Edit::between(old, new), old);
}

fn started() -> History {
    let mut history = History::default();
    history.start(at(0), 0.0);
    history
}

// RG-629 : une suite sans pause est une seule action. Le curseur revient avec le texte.
#[test]
fn a_pause_starts_another_action() {
    let (mut history, mut text) = (started(), String::new());
    for (index, now) in [0.0, 0.5, 1.4, 2.5, 2.6].into_iter().enumerate() {
        change(&mut history, &mut text, index..index, "a", now);
    }
    assert_eq!(go(&mut history, Way::Undo, &mut text), Some(at(3)));
    assert_eq!(text, "aaa");
    assert_eq!(go(&mut history, Way::Undo, &mut text), Some(at(0)));
    assert_eq!(text, "");
    assert_eq!(go(&mut history, Way::Undo, &mut text), None);
    assert_eq!(go(&mut history, Way::Redo, &mut text), Some(at(3)));
    // Après une annulation, une frappe est toujours une autre action, et il n'y a plus rien à rétablir.
    change(&mut history, &mut text, 3..3, "b", 2.7);
    assert_eq!(go(&mut history, Way::Redo, &mut text), None);
    go(&mut history, Way::Undo, &mut text);
    assert_eq!(text, "aaa");

    // Sans aucune pause, une autre action commence au bout de trente secondes.
    let (mut history, mut text) = (started(), String::new());
    for index in 0..80 {
        change(
            &mut history,
            &mut text,
            index..index,
            "a",
            index as f64 / 2.0,
        );
    }
    go(&mut history, Way::Undo, &mut text);
    assert_eq!(text.len(), 60);
}

// RG-629 : seul le morceau changé est retenu, 10 Mo au plus. La dernière action reste toujours.
#[test]
fn only_the_changed_part_is_kept() {
    let mut history = started();
    let mut text = "a".repeat(1024 * 1024);
    for index in 0..100 {
        change(
            &mut history,
            &mut text,
            500..501,
            "b",
            f64::from(index) * 2.0,
        );
    }
    assert!(
        (100..20_000).contains(&history.memory()),
        "{}",
        history.memory()
    );

    let half = LIMIT / 2;
    let mut text = "a".repeat(half);
    for index in 0..5 {
        let whole = 0..text.len();
        let new = ["b", "c"][index % 2].repeat(half);
        change(
            &mut history,
            &mut text,
            whole,
            &new,
            1000.0 * (index + 1) as f64,
        );
    }
    assert!(history.memory() <= LIMIT);
    let mut huge = "a".repeat(LIMIT + 1);
    change(&mut history, &mut huge, 0..LIMIT + 1, "", 9000.0);
    assert_eq!(history.undo.len(), 1);
    go(&mut history, Way::Undo, &mut huge);
    assert_eq!(huge.len(), LIMIT + 1);
}

// RG-629 : ce que l'outil écrit seul s'annule en une fois, et ne garde pas chaque version.
#[test]
fn what_the_tool_writes_is_one_action() {
    let mut history = History::default();
    // Avant que le clavier soit entré dans le champ : rien à annuler.
    write(&mut history, "", "départ");
    history.start(at(0), 0.0);
    assert_eq!(history.memory(), 0);
    let mut text = "début, é, fin".to_owned();
    for new in [
        "début, è, fin",
        "Début, è, fin",
        "Début, è, fin.",
        "tout autre",
        "x",
    ] {
        write(&mut history, &text, new);
        text = new.to_owned();
    }
    write(&mut history, &text, "yyy");
    text = "yyy".to_owned();
    assert!(history.memory() <= "début, é, fin".len());
    history.start(at(0), 100.0);
    assert_eq!(history.undo.len(), 1);
    go(&mut history, Way::Undo, &mut text);
    assert_eq!(text, "début, é, fin");
    go(&mut history, Way::Redo, &mut text);
    assert_eq!(text, "yyy");
}

// Des actions au hasard, comparées à des copies entières du texte.
#[test]
fn random_actions_are_undone_exactly() {
    let mut random = Random::new();
    for round in 0..200 {
        let mut history = started();
        let mut text = "é1\nb".to_owned();
        let mut copies = vec![text.clone()];
        let mut now = 0.0;
        for _ in 0..30 {
            // Une image : un ou plusieurs changements, par le champ ou par l'outil.
            now += 2.0;
            history.start(at(0), now);
            let before = text.clone();
            for _ in 0..random.below(3) + 1 {
                let [a, b] = [random.place(&text), random.place(&text)];
                let range = a.min(b)..a.max(b);
                let new = random.pick(&PIECES);
                if random.below(3) == 0 {
                    let old = text.clone();
                    text.replace_range(range, "");
                    write(&mut history, &old, &text);
                    history.start(at(0), now);
                } else {
                    change(&mut history, &mut text, range, new, now);
                }
            }
            if text != before {
                copies.push(text.clone());
            }
        }
        let last = text.clone();
        let mut seen = vec![text.clone()];
        while go(&mut history, Way::Undo, &mut text).is_some() {
            seen.push(text.clone());
        }
        assert_eq!(text, copies[0], "{round}");
        for copy in &copies {
            assert!(seen.contains(copy), "{round}: {copy:?}");
        }
        while go(&mut history, Way::Redo, &mut text).is_some() {}
        assert_eq!(text, last, "{round}");
    }
}
