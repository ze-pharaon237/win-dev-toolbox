use super::*;
use crate::tools::notepad::domain::{settings::NotepadSettings, text::style::TextColor};

fn settings(written: &str) -> NotepadSettings {
    toml::from_str(written).expect("readable settings")
}

// RG-678, RG-690 : ce qui est affiché tant que rien n'est réglé.
#[test]
fn the_defaults_are_known() {
    let NotepadSettings {
        default_styles,
        titles,
        ..
    } = settings("");
    assert_eq!(default_styles.accordion.style(), Style::default());
    assert_eq!(default_styles.quote.style(), Style::default());
    let day = Style {
        size: Size::H3,
        ..Style::default()
    };
    assert_eq!(default_styles.day.style(), day);
    let looks = [
        titles.h1, titles.h2, titles.h3, titles.h4, titles.h5, titles.h6,
    ];
    assert!(looks.iter().all(|look| look.bold));
    assert_eq!(
        looks.map(|look| look.bar),
        [true, true, false, false, false, false]
    );
}

// RG-677, RG-687, RG-690 : ce que je choisis est relu.
#[test]
fn every_look_is_read_back() {
    for size in Size::ALL {
        let mut chosen = settings("");
        chosen.zoom = 250;
        chosen.default_styles.quote = DefaultStyle {
            size,
            bold: true,
            italic: true,
            underline: true,
            strike: true,
        };
        chosen.default_styles.day.size = size;
        for look in chosen.titles.all_mut() {
            look.bold = !look.bold;
            look.bar = !look.bar;
        }
        let written = toml::to_string(&chosen).expect("a TOML");
        assert_eq!(settings(&written), chosen, "{written}");
    }
}

// Une valeur abîmée reprend celle de départ, sans perdre les autres réglages.
#[test]
fn a_damaged_value_keeps_the_others() {
    let start = settings("");
    let read = settings(
        "zoom = 30\nkeeps_unsaved = false\n\
        [default_styles.accordion]\nbold = true\n\
        [default_styles.day]\nsize = \"h9\"\n\
        [titles.h1]\nbold = \"oui\"\n\
        [titles.h2]\nbold = false\nbar = false\n",
    );
    assert!(!read.keeps_unsaved && read.default_styles.accordion.bold);
    assert_eq!(read.default_styles.day, start.default_styles.day);
    assert_eq!((read.zoom, read.titles.h1), (100, start.titles.h1));
    assert_eq!(read.titles.h2, TitleLook::default());
    for written in [
        "zoom = \"grand\"",
        "zoom = 260",
        "zoom = -1",
        "default_styles = 3",
        "titles = \"gras\"",
    ] {
        assert_eq!(settings(written), start, "{written}");
    }
}

// RG-679 : rien n'est enlevé, et une taille déjà choisie reste.
#[test]
fn a_default_style_is_added() {
    let default = DefaultStyle {
        size: Size::H2,
        underline: true,
        ..DefaultStyle::default()
    };
    let before = Style {
        bold: true,
        color: Some(TextColor::Red),
        size: Size::Small,
        ..Style::default()
    };
    let after = Style {
        underline: true,
        ..before
    };
    assert_eq!(default.add_to(before), after);
    assert_eq!(default.style().size, Size::H2);
}
