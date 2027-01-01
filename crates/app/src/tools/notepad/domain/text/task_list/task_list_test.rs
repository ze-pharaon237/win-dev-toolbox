use super::*;
use crate::tools::notepad::domain::written_test::lines;

const NOTE: &str = "\
- [ ] haut
<details><summary>Jour</summary>
- [x] parent
  - [ ] enfant
- [ ] suite
</details>
<details open><summary>Rien</summary>
- [x] fini
</details>
- [ ] bas
";

fn task(line: usize, is_done: bool) -> Row {
    Row::Task { line, is_done }
}

// RG-373, RG-374 : l'ordre de la note, un accordéon replié, une sous-tâche d'une tâche terminée.
#[test]
fn tasks_are_listed_with_their_place() {
    let lines = lines(NOTE);
    assert_eq!(left(&lines), 4);
    let to_do = [
        task(0, false),
        Row::Place(vec![1, 2]),
        task(3, false),
        Row::Place(vec![1]),
        task(4, false),
        Row::Place(Vec::new()),
        task(7, false),
    ];
    assert_eq!(rows(&lines, false, &BTreeSet::new()), to_do);
    let all = rows(&lines, true, &BTreeSet::new());
    let count = all.iter().filter(|row| matches!(row, Row::Task { .. }));
    assert_eq!(count.count(), 6);
}

// RG-376 : cochée dans la vue, elle y reste.
#[test]
fn a_task_done_here_stays_visible() {
    let lines = lines(NOTE);
    let rows = rows(&lines, false, &BTreeSet::from([6]));
    assert!(rows.contains(&task(6, true)) && !rows.contains(&task(2, true)));
}
