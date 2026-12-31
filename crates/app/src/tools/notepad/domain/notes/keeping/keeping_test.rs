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

fn manual(has_file: bool) -> Keeping {
    let mut keeping = Keeping::new(has_file);
    keeping.set_manual(true);
    keeping
}

const WAITING: SaveState = SaveState::Waiting {
    has_failed_backup: false,
};

// RG-450, RG-451 : rien ne s'enregistre tant que je ne le demande pas. RG-458 : la copie, si.
#[test]
fn a_manual_note_waits_for_me() {
    let mut keeping = manual(true);
    assert!(!keeping.can_be_asked());
    keeping.changed(100.0);
    assert_eq!((keeping.due(10), keeping.state()), (None, WAITING));
    assert_eq!(keeping.backup_due(LARGE), Some(102.0));
    assert_eq!(keeping.backup_due(LARGE + 1), Some(130.0));
    keeping.backup_started();
    assert!(!keeping.is_backed_up());
    keeping.backup_finished(true);
    assert!(keeping.is_backed_up() && keeping.is_waiting_for_me());
    assert_eq!(keeping.backup_due(10), None);

    keeping.ask();
    assert!(!keeping.is_waiting_for_me());
    assert_eq!(keeping.due(10), Some(0.0));
    keeping.started();
    keeping.finished(Ok(()));
    assert_eq!(keeping.state(), SaveState::Saved);
    assert!(!keeping.is_backed_up());
}

// RG-456 : demandé pendant un enregistrement, ce que j'ai tapé entre-temps part ensuite, et rien d'autre.
#[test]
fn asking_while_saving_saves_what_came_after() {
    let mut keeping = manual(true);
    keeping.changed(1.0);
    keeping.started();
    keeping.changed(2.0);
    keeping.ask();
    keeping.finished(Ok(()));
    assert_eq!(keeping.due(10), Some(0.0));
    keeping.started();
    keeping.ask();
    keeping.finished(Ok(()));
    keeping.changed(3.0);
    assert_eq!(keeping.due(10), None);
}

// RG-357, RG-458 : un échec attend ma demande, et le texte va dans la copie de secours.
#[test]
fn a_failed_manual_save_goes_to_the_backup() {
    let mut keeping = manual(true);
    keeping.changed(1.0);
    keeping.ask();
    keeping.started();
    keeping.finished(Err(Failure::DiskFull));
    assert_eq!(keeping.state(), SaveState::NotSaved(Failure::DiskFull));
    assert_eq!(keeping.due(10), None);
    assert!(keeping.is_waiting_for_me());
    assert_eq!(keeping.backup_due(10), Some(DELAY));
    keeping.backup_started();
    keeping.backup_finished(false);
    assert!(keeping.has_failed_backup() && !keeping.is_backed_up());
    assert_eq!(keeping.backup_due(10), None);
    keeping.changed(5.0);
    assert_eq!(keeping.backup_due(10), Some(5.0 + DELAY));
}

// RG-450 : réactivé, l'enregistrement automatique reprend. RG-458 : il ne fait jamais de copie.
#[test]
fn the_setting_applies_at_once() {
    let mut keeping = Keeping::loaded(None, true);
    keeping.set_manual(true);
    assert_eq!((keeping.due(10), keeping.state()), (None, WAITING));
    keeping.set_manual(false);
    assert_eq!(keeping.due(10), Some(DELAY));
    keeping.changed(1.0);
    assert_eq!(keeping.backup_due(10), None);
}
