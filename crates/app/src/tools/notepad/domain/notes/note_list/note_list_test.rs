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
    list.ids(Group::Open)
}

fn day(day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2027, 1, day).expect("a valid date")
}

fn written(modified: i64) -> FileState {
    FileState { modified, bytes: 5 }
}

// RG-415, RG-578 : les épinglées en haut, dans l'ordre d'épinglage. Le reste garde son ordre.
#[test]
fn the_pinned_notes_come_first() {
    let mut list = list();
    assert_eq!(order(&list), [4, 3, 2, 1]);
    for id in 1..=4 {
        list.show(id);
    }
    list.set_pinned(3, true);
    list.set_pinned(1, true);
    assert_eq!(
        (order(&list), tabs(&list)),
        (vec![3, 1, 4, 2], vec![3, 1, 4, 2])
    );
    // RG-578 : enregistrer une note ne la déplace plus.
    list.saved(1, written(99));
    list.saved(2, written(99));
    assert_eq!(order(&list), [3, 1, 4, 2]);
}

// RG-578 : sans son épingle, une note retrouve la place qu'elle avait, dans les deux groupes, même si la
// liste a changé entre-temps ou si l'appli a redémarré.
#[test]
fn an_unpinned_note_returns_to_its_place() {
    let mut list = list();
    for id in 1..=4 {
        list.show(id);
    }
    list.move_to(Group::Open, 2, 3);
    assert_eq!(
        (order(&list), tabs(&list)),
        (vec![4, 3, 2, 1], vec![4, 3, 1, 2])
    );
    for id in [2, 1] {
        list.set_pinned(id, true);
    }
    list.move_to(Group::All, 1, 0);
    list.set_pinned(2, false);
    assert_eq!(
        (order(&list), tabs(&list)),
        (vec![1, 4, 3, 2], vec![1, 4, 3, 2])
    );
    // Une nouvelle note, et une autre déplacée.
    let new = list.create("Note 5".to_owned(), 60);
    list.saved(new, written(60));
    list.move_to(Group::All, 4, 3);
    assert_eq!(order(&list), [1, 5, 3, 4, 2]);
    let entries = (1..=5).map(|id| entry(id, 0)).collect();
    let mut again = NoteList::new(entries, Vec::new(), &list.index());
    assert_eq!(order(&again), [1, 5, 3, 4, 2]);
    again.set_pinned(1, false);
    assert_eq!(order(&again), [5, 3, 4, 2, 1]);
}

// RG-351, RG-419
#[test]
fn a_closed_note_gives_way_to_its_neighbour() {
    let mut list = list();
    for id in [1, 2, 3, 1] {
        list.show(id);
    }
    assert_eq!((tabs(&list), list.shown()), (vec![3, 2, 1], Some(1)));
    list.show(2);
    list.close_tab(2);
    assert_eq!((tabs(&list), list.shown()), (vec![3, 1], Some(1)));
    list.close_tab(1);
    assert_eq!(list.shown(), Some(3));
    list.close_tab(3);
    assert_eq!((tabs(&list), list.shown()), (vec![], None));
    // La note reste dans la liste.
    assert_eq!(order(&list).len(), 4);
}

// RG-578 : chaque groupe a son ordre.
#[test]
fn a_note_moves_inside_its_group_only() {
    let mut list = list();
    for id in 1..=3 {
        list.show(id);
    }
    assert_eq!(tabs(&list), [3, 2, 1]);
    list.move_to(Group::Open, 3, 2);
    assert_eq!(
        (tabs(&list), order(&list)),
        (vec![2, 1, 3], vec![4, 3, 2, 1])
    );
    list.move_to(Group::All, 1, 0);
    assert_eq!(
        (tabs(&list), order(&list)),
        (vec![2, 1, 3], vec![1, 4, 3, 2])
    );
    // Trop loin : au bout. Une note fermée n'est pas dans « Ouvertes ».
    list.move_to(Group::Open, 2, 99);
    list.move_to(Group::Open, 4, 0);
    assert_eq!(tabs(&list), [1, 3, 2]);
}

// RG-578 : une note lâchée du mauvais côté des épinglées se place à la limite.
#[test]
fn a_moved_note_stays_on_its_side_of_the_pins() {
    let mut list = list();
    for id in 1..=4 {
        list.show(id);
    }
    list.set_pinned(1, true);
    list.set_pinned(2, true);
    for group in Group::BOTH {
        assert_eq!(list.ids(group), [1, 2, 4, 3]);
        list.move_to(group, 3, 0);
        assert_eq!(list.ids(group), [1, 2, 3, 4]);
        list.move_to(group, 1, 3);
        assert_eq!(list.ids(group), [2, 1, 3, 4]);
    }
}

// RG-579 : fermée puis rouverte, elle est en haut d'« Ouvertes », et n'a pas bougé dans « Toutes ».
#[test]
fn an_opened_note_goes_to_the_top() {
    let mut list = list();
    for id in 1..=4 {
        list.show(id);
    }
    list.set_pinned(4, true);
    list.close_tab(1);
    list.show(1);
    assert_eq!(
        (tabs(&list), order(&list)),
        (vec![4, 1, 3, 2], vec![4, 3, 2, 1])
    );
    let new = list.create("Note 5".to_owned(), 0);
    list.show(new);
    assert_eq!((tabs(&list)[1], order(&list)[1]), (new, new));
}

// RG-578 : « Toutes » garde son ordre. « Ouvertes » le reprend au démarrage suivant.
#[test]
fn only_the_order_of_all_notes_is_kept() {
    let mut list = list();
    for id in 1..=3 {
        list.show(id);
    }
    list.move_to(Group::All, 1, 0);
    list.move_to(Group::Open, 3, 2);
    let index = list.index();
    assert_eq!(index.order, [1, 4, 3, 2]);
    let entries = || (1..=4).map(|id| entry(id, 0)).collect::<Vec<_>>();
    let again = NoteList::new(entries(), Vec::new(), &index);
    assert_eq!(
        (order(&again), tabs(&again)),
        (vec![1, 4, 3, 2], vec![1, 3, 2])
    );
    assert_eq!(again.shown(), list.shown());
    // Une note que l'index ne connaît pas encore passe devant.
    let entries = entries().into_iter().chain([entry(9, 0)]).collect();
    let again = NoteList::new(entries, Vec::new(), &index);
    assert_eq!(order(&again), [9, 1, 4, 3, 2]);
}

// RG-355, RG-578 : jusqu'à la version 0.32.1, l'index n'avait pas d'ordre. Rien n'est perdu.
#[test]
fn an_older_index_keeps_its_pins_and_open_notes() {
    let index = r#"{"shown":2,"tabs":[{"id":1},{"id":2},{"id":4}],"pins":[2,1],"panel_size":250}"#;
    let index = Index::read(Some(index.as_bytes().to_vec()));
    assert_eq!((index.panel_size, index.panel_width), (Some(250), None));
    let entries = (1..=4).map(|id| entry(id, i64::from(id))).collect();
    let list = NoteList::new(entries, Vec::new(), &index);
    assert_eq!(
        (order(&list), tabs(&list)),
        (vec![2, 1, 4, 3], vec![2, 1, 4])
    );
    assert_eq!(list.shown(), Some(2));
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

// RG-361 : « Annuler » remet la note et son épingle à leur place, dans les deux groupes.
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
    list.move_to(Group::All, 3, 0);
    list.move_to(Group::Open, 2, 0);
    let before = (order(&list), tabs(&list), list.index());

    let taken = list.take(2).expect("a note");
    assert!(taken.was_shown);
    list.throw_away(taken.entry.clone(), day(1));
    assert_eq!((order(&list), tabs(&list)), (vec![3, 1, 4], vec![1, 3]));
    assert_eq!(list.index().removed.get(&2), Some(&day(1)));

    list.put_back(taken);
    list.show(2);
    assert_eq!((order(&list), tabs(&list), list.index()), before);
}

// RG-362, RG-414 : la dernière supprimée en haut. Restaurée, elle est fermée, sans épingle, et en haut.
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
    assert_eq!(order(&list), [1, 4, 3]);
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
    assert_eq!((tabs(&list), list.shown()), (vec![1, 2], Some(1)));
    assert_eq!(order(&list), [1, 2]);
}
