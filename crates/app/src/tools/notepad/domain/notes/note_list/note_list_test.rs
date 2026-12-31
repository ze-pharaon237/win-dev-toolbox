use super::*;

fn entry(id: NoteId, modified: i64) -> Entry {
    Entry {
        id,
        name: format!("Note {id}"),
        modified,
        has_file: true,
        is_readable: true,
        ..Entry::default()
    }
}

/// Les notes 1 à 4, la 4 étant la plus récente.
fn list() -> NoteList {
    let entries = (1..=4).map(|id| entry(id, i64::from(id) * 10)).collect();
    NoteList::new(entries, Vec::new(), &Index::default())
}

fn order(list: &NoteList) -> Vec<NoteId> {
    list.iter().map(|entry| entry.id).collect()
}

fn tabs(list: &NoteList) -> Vec<NoteId> {
    list.tabs().iter().map(|tab| tab.id).collect()
}

fn day(day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2027, 1, day).expect("a valid date")
}

// RG-350, RG-415 : les épinglées en haut, dans l'ordre d'épinglage, puis la plus récente.
#[test]
fn the_pinned_notes_come_first() {
    let mut list = list();
    assert_eq!(order(&list), [4, 3, 2, 1]);
    list.set_pinned(3, true);
    list.set_pinned(1, true);
    assert_eq!(order(&list), [3, 1, 4, 2]);
    // Modifier une épinglée ne la déplace pas. Une autre passe en tête des siennes.
    list.saved(1, 99);
    list.saved(2, 99);
    assert_eq!(order(&list), [3, 1, 2, 4]);
    list.set_pinned(3, false);
    assert_eq!(order(&list), [1, 2, 4, 3]);
}

// RG-351, RG-419
#[test]
fn a_closed_tab_gives_way_to_its_neighbour() {
    let mut list = list();
    for id in [1, 2, 3, 1] {
        list.show(id);
    }
    assert_eq!((tabs(&list), list.shown()), (vec![1, 2, 3], Some(1)));
    list.show(2);
    list.close_tab(2);
    assert_eq!((tabs(&list), list.shown()), (vec![1, 3], Some(3)));
    list.close_tab(1);
    assert_eq!(list.shown(), Some(3));
    list.close_tab(3);
    assert_eq!((tabs(&list), list.shown()), (vec![], None));
    // La note reste dans la liste.
    assert_eq!(order(&list).len(), 4);
}

#[test]
fn a_tab_moves_to_any_rank() {
    let mut list = list();
    for id in 1..=3 {
        list.show(id);
    }
    list.move_tab(1, 2);
    assert_eq!(tabs(&list), [2, 3, 1]);
    list.move_tab(1, 0);
    assert_eq!(tabs(&list), [1, 2, 3]);
    list.move_tab(2, 99);
    assert_eq!(tabs(&list), [1, 3, 2]);
}

// RG-352 : après le plus grand numéro, et un numéro de fichier ne sert qu'une fois.
#[test]
fn a_new_note_never_reuses_a_number() {
    let mut list = list();
    let number = |name: &str| name.strip_prefix("Note ")?.parse().ok();
    list.rename(4, "Courses");
    assert_eq!(list.next_number(number), 4);
    let taken = list.take(4).expect("a note");
    list.throw_away(taken.entry, day(1));
    assert_eq!(list.create("Note 4".to_owned(), 50), 5);

    let trash = vec![RemovedNote {
        entry: entry(9, 0),
        removed_on: day(1),
    }];
    let mut list = NoteList::new(vec![entry(2, 0)], trash, &Index::default());
    assert_eq!(list.new_id(), 10);
}

// Le nom est aussi une ligne du fichier.
#[test]
fn a_name_stays_on_one_line() {
    let mut list = list();
    assert_eq!(list.rename(1, "un\ndeux\r").as_deref(), Some("Note 1"));
    assert_eq!(list.name(1), "undeux");
}

// RG-361 : « Annuler » remet la note, son onglet et son épingle à leur place.
#[test]
fn an_undone_removal_changes_nothing() {
    let mut list = list();
    for id in 1..=3 {
        list.show(id);
        list.set_pinned(id, true);
    }
    list.show(2);
    let position = Position {
        cursor_line: 3,
        ..Position::default()
    };
    list.set_position(2, position);
    let before = (order(&list), list.index());

    let taken = list.take(2).expect("a note");
    assert!(taken.was_shown);
    list.throw_away(taken.entry.clone(), day(1));
    assert_eq!((order(&list), tabs(&list)), (vec![1, 3, 4], vec![1, 3]));
    assert_eq!(list.index().removed.get(&2), Some(&day(1)));

    list.put_back(taken);
    list.show(2);
    assert_eq!((order(&list), list.index()), before);
}

// RG-362, RG-414 : la dernière supprimée en haut. Restaurée, elle n'a ni onglet ni épingle.
#[test]
fn a_restored_note_returns_to_the_list() {
    let mut list = list();
    list.show(1);
    list.set_pinned(1, true);
    for (id, on) in [(1, 1), (2, 2)] {
        let taken = list.take(id).expect("a note");
        list.throw_away(taken.entry, day(on));
    }
    let trash: Vec<_> = list.trash().iter().map(|each| each.entry.id).collect();
    assert_eq!(trash, [2, 1]);
    list.restore(1);
    assert_eq!(order(&list), [4, 3, 1]);
    assert!(!list.is_pinned(1) && !list.has_tab(1));
    list.erase(2);
    assert!(list.trash().is_empty());
}

// RG-354, RG-355 : l'index ne cite que ce qui existe, à l'écriture comme à la lecture.
#[test]
fn the_index_only_names_real_notes() {
    let mut list = list();
    list.show(1);
    let new = list.create("Note 5".to_owned(), 60);
    list.show(new);
    list.set_pinned(new, true);
    let index = list.index();
    assert_eq!((index.shown, index.tabs.len()), (None, 1));
    assert!(index.pins.is_empty());

    let index: Index =
        serde_json::from_str(r#"{"shown":8,"tabs":[{"id":8},{"id":2},{"id":1}],"pins":[8,1]}"#)
            .expect("a valid index");
    let list = NoteList::new(vec![entry(1, 0), entry(2, 0)], Vec::new(), &index);
    assert_eq!((tabs(&list), list.shown()), (vec![2, 1], Some(2)));
    assert_eq!(order(&list), [1, 2]);
}
