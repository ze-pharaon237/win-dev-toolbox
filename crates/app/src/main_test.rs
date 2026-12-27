use super::*;

// RG-04 : ouverture en 1100 × 720, redimensionnable, jamais sous 900 × 600.
#[test]
fn window_opens_at_1100x720_and_stops_at_900x600() {
    let viewport = viewport();
    assert_eq!(viewport.inner_size, Some(egui::vec2(1100.0, 720.0)));
    assert_eq!(viewport.min_inner_size, Some(egui::vec2(900.0, 600.0)));
    assert_ne!(viewport.resizable, Some(false));
    // RG-64 : la barre de Windows est remplacée par celle de l'appli.
    assert_eq!(viewport.decorations, Some(false));
}

// RG-17 : une erreur ou une panique au démarrage est signalée.
#[test]
fn a_startup_failure_is_reported() {
    let started = AtomicBool::new(false);
    assert!(!failed_to_start(&started, || Ok(())));
    assert!(failed_to_start(&started, || Err(
        eframe::Error::AppCreation("fake error".into())
    )));
    assert!(failed_to_start(&started, || panic!("fake startup panic")));
}

// RG-17 : une fois la fenêtre affichée, une panique n'est plus une erreur de démarrage.
#[test]
#[should_panic(expected = "fake later panic")]
fn a_later_panic_is_not_hidden() {
    let started = AtomicBool::new(true);
    failed_to_start(&started, || panic!("fake later panic"));
}
