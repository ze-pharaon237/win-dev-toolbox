use super::*;

const MAIN: Screen = Screen {
    position: [0.0, 0.0],
    size: [1920.0, 1080.0],
    scale: 1.0,
};
/// À gauche de l'écran principal, avec un zoom de 150 %.
const LEFT: Screen = Screen {
    position: [-2880.0, 0.0],
    size: [2880.0, 1800.0],
    scale: 1.5,
};

fn place(x: f32, y: f32, width: f32, height: f32) -> WindowPlace {
    WindowPlace {
        x,
        y,
        width,
        height,
        maximized: false,
    }
}

// RG-486 : sur un écran présent, rien ne change, même avec une position négative.
#[test]
fn a_visible_window_keeps_its_place() {
    for kept in [
        place(100.0, 50.0, 1100.0, 720.0),
        place(-2000.0, 300.0, 1000.0, 700.0),
        // En partie hors de l'écran, mais sa barre de titre s'attrape.
        place(1800.0, 1000.0, 1100.0, 720.0),
        place(-900.0, 50.0, 1100.0, 720.0),
        // Un peu au-dessus de l'écran, comme une fenêtre collée au bord.
        place(100.0, -8.0, 1100.0, 720.0),
        // Exactement tout l'écran.
        place(0.0, 0.0, 1920.0, 1080.0),
    ] {
        assert_eq!(kept.fitted(&[MAIN, LEFT]), Some(kept));
    }
}

// RG-488 : à cheval sur deux écrans, la fenêtre reste où elle est.
#[test]
fn a_window_across_two_screens_stays() {
    let across = place(-400.0, 100.0, 1100.0, 720.0);
    assert_eq!(across.fitted(&[MAIN, LEFT]), Some(across));
}

// RG-488 : son écran est débranché, ou sa barre de titre est hors de portée.
#[test]
fn a_lost_window_opens_at_the_center_of_the_main_screen() {
    let centered = place(410.0, 180.0, 1100.0, 720.0);
    for (x, y) in [
        (-2000.0, 300.0),
        (5000.0, 100.0),
        (100.0, 1075.0),
        (100.0, -300.0),
        (1850.0, 100.0),
        // Une fenêtre réduite, telle que Windows la range.
        (-32000.0, -32000.0),
    ] {
        let lost = place(x, y, 1100.0, 720.0);
        assert_eq!(lost.fitted(&[MAIN]), Some(centered), "{x}, {y}");
    }
}

// RG-488 : le centre tient compte du zoom et de la position de l'écran principal.
#[test]
fn the_center_follows_the_zoom_of_the_screen() {
    let lost = place(9000.0, 0.0, 1000.0, 800.0);
    let centered = place(-2190.0, 300.0, 1000.0, 800.0);
    assert_eq!(lost.fitted(&[LEFT, MAIN]), Some(centered));
}

// RG-488 : plus grande que l'écran, elle est ramenée à sa taille. RG-04 : jamais sous 900 × 600.
#[test]
fn a_window_larger_than_its_screen_is_reduced() {
    let large = place(-50.0, 40.0, 2500.0, 1000.0);
    assert_eq!(
        large.fitted(&[MAIN]),
        Some(place(0.0, 40.0, 1920.0, 1000.0))
    );
    let lost = place(9000.0, 0.0, 2500.0, 1400.0);
    assert_eq!(lost.fitted(&[MAIN]), Some(place(0.0, 0.0, 1920.0, 1080.0)));

    let tiny = Screen {
        size: [800.0, 500.0],
        ..MAIN
    };
    let small = place(0.0, 0.0, 200.0, 100.0);
    assert_eq!(small.fitted(&[tiny]), Some(place(0.0, 0.0, 900.0, 600.0)));
}

// RG-487 : l'agrandissement est gardé, même si l'écran a changé.
#[test]
fn a_maximized_window_stays_maximized() {
    let lost = WindowPlace {
        maximized: true,
        ..place(9000.0, 0.0, 1100.0, 720.0)
    };
    assert!(lost.fitted(&[MAIN]).is_some_and(|place| place.maximized));
}

// RG-489 : sans écran connu, la fenêtre s'ouvre comme la première fois.
#[test]
fn no_screen_gives_no_place() {
    assert_eq!(place(0.0, 0.0, 1100.0, 720.0).fitted(&[]), None);
}
