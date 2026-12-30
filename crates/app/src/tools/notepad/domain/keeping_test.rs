use super::*;

// RG-356 : au plus tard deux secondes après le premier changement, même si la frappe continue.
#[test]
fn a_note_is_saved_soon_after_its_first_change() {
    let mut keeping = Keeping::new(false);
    assert_eq!(keeping.state(), SaveState::Untouched);
    assert_eq!(keeping.due(10), None);
    keeping.changed(100.0);
    keeping.changed(101.5);
    assert_eq!(keeping.due(LARGE), Some(102.0));
    assert_eq!(keeping.due(LARGE + 1), Some(130.0));
    assert_eq!(keeping.state(), SaveState::Saving);
    keeping.started();
    assert_eq!(keeping.due(10), None);
    keeping.finished(Ok(()));
    assert_eq!(keeping.state(), SaveState::Saved);
    assert!(!keeping.is_unsaved());
}

// Ce que je tape pendant l'enregistrement est enregistré ensuite.
#[test]
fn a_change_while_saving_is_saved_next() {
    let mut keeping = Keeping::new(true);
    keeping.changed(1.0);
    keeping.started();
    keeping.changed(3.0);
    assert_eq!(keeping.due(10), None);
    keeping.finished(Ok(()));
    assert_eq!(keeping.due(10), Some(5.0));
    assert!(keeping.is_unsaved());
}

// RG-357 : un échec se voit, et l'essai suivant attend un changement.
#[test]
fn a_failure_is_tried_again_at_the_next_change() {
    let mut keeping = Keeping::new(true);
    keeping.changed(1.0);
    keeping.started();
    keeping.finished(Err(Failure::DiskFull));
    assert_eq!(keeping.state(), SaveState::NotSaved(Failure::DiskFull));
    assert_eq!(keeping.due(10), None);
    assert!(keeping.is_unsaved());
    keeping.changed(10.0);
    assert_eq!(keeping.due(10), Some(12.0));
    keeping.started();
    keeping.finished(Ok(()));
    assert_eq!(keeping.state(), SaveState::Saved);
}

// RG-358 : rien n'est écrit tant que je n'ai pas choisi.
#[test]
fn a_file_changed_outside_waits_for_my_choice() {
    let mut keeping = Keeping::new(true);
    keeping.started();
    keeping.finished(Err(Failure::ChangedOutside));
    keeping.changed(10.0);
    assert_eq!(keeping.due(10), None);
}
