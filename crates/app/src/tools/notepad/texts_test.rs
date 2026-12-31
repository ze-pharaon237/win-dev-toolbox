use super::*;

fn placeholders(text: &str) -> Vec<&str> {
    let mut found: Vec<_> = text
        .split('{')
        .skip(1)
        .filter_map(|rest| rest.split('}').next())
        .collect();
    found.sort_unstable();
    found
}

// RG-60 : tous les textes attendus, aucun vide, et les mêmes mots à remplacer dans les deux langues.
#[test]
fn both_locale_files_are_complete() {
    let table = |source: &str| -> toml::Table { toml::from_str(source).expect("valid TOML") };
    let (french, english) = (table(FRENCH_SOURCE), table(ENGLISH_SOURCE));
    for (key, value) in &french {
        if let (Some(french), Some(english)) = (value.as_array(), english[key].as_array()) {
            assert_eq!(french.len(), english.len(), "{key}");
            for (french, english) in french.iter().zip(english) {
                let texts = [french, english].map(ToString::to_string);
                assert!(!texts.iter().any(|text| text.contains("\"\"")), "{key}");
                assert_eq!(placeholders(&texts[0]), placeholders(&texts[1]), "{key}");
            }
            continue;
        }
        let texts = [value, &english[key]].map(|value| value.as_str().expect("a text"));
        assert!(texts.iter().all(|text| !text.trim().is_empty()), "{key}");
        assert_eq!(placeholders(texts[0]), placeholders(texts[1]), "{key}");
    }
    let missing = ENGLISH_SOURCE.replace("saved = \"Saved\"\n", "");
    assert_ne!(missing, ENGLISH_SOURCE);
    assert!(parse(&missing).is_err());
}

// Chaque fichier annonce sa langue : les textes communs sont dans la même.
#[test]
fn each_file_has_its_own_language() {
    for language in Language::ALL {
        assert_eq!(Texts::of(language).language, language);
    }
}

// RG-340 : le titre d'« Aujourd'hui », dans la langue de l'interface.
#[test]
fn a_day_is_written_in_each_language() {
    let day = |day, month| NaiveDate::from_ymd_opt(2027, month, day).expect("a valid date");
    let [french, english] = [Language::French, Language::English].map(Texts::of);
    assert_eq!(french.day_title(day(1, 1)), "Vendredi 1er janvier 2027");
    assert_eq!(french.day_title(day(25, 8)), "Mercredi 25 août 2027");
    assert_eq!(english.day_title(day(1, 1)), "Friday, January 1, 2027");
    assert_eq!(english.month_title(day(5, 12)), "December 2027");
}

// RG-413 : la documentation cite les mêmes gestes que l'aide.
#[test]
fn the_documentation_lists_every_gesture() {
    let docs = include_str!("../../../../../docs/syntaxe-bloc-notes.md");
    let texts = Texts::of(Language::French);
    for (gesture, effect) in texts.gestures(&NotepadSettings::default()) {
        assert!(
            docs.contains(&format!("| {gesture} | {effect} |")),
            "{gesture}"
        );
    }
    for note in &texts.gesture_notes {
        assert!(docs.contains(note.as_str()), "{note}");
    }
}

// RG-397, RG-398, RG-413 : l'aide donne les touches choisies, et rien pour celles qui sont désactivées.
#[test]
fn the_gestures_follow_the_settings() {
    let texts = Texts::of(Language::French);
    let starts = |settings: &NotepadSettings, start: &str| {
        let gestures = texts.gestures(settings);
        gestures
            .iter()
            .filter(|(gesture, _)| gesture.starts_with(start))
            .count()
    };
    let mut settings = NotepadSettings::default();
    assert_eq!(starts(&settings, "Alt"), 4);
    settings.shortcut_key = HeldKey::Ctrl;
    assert_eq!(
        (starts(&settings, "Alt"), starts(&settings, "Ctrl")),
        (1, 5)
    );
    let all = texts.gestures(&settings).len();
    settings.shortcut_key = HeldKey::Off;
    settings.move_key = HeldKey::Off;
    assert_eq!(texts.gestures(&settings).len(), all - 4);
    assert!(
        texts
            .gestures(&settings)
            .iter()
            .all(|(gesture, _)| !gesture.contains('{'))
    );
}

// RG-370, RG-397 : l'info-bulle suit la touche choisie.
#[test]
fn a_tooltip_gives_the_shortcut() {
    let texts = Texts::of(Language::French);
    for (key, expected) in [
        (HeldKey::Alt, "Aide (Alt + Maj + J)"),
        (HeldKey::Ctrl, "Aide (Ctrl + Maj + J)"),
        (HeldKey::Off, "Aide"),
    ] {
        let found = texts.with_shortcut("Aide", key, Shortcut::DayMenu);
        assert_eq!(found, expected);
    }
}

// RG-518 : la documentation cite les mêmes titres que l'aide.
#[test]
fn the_documentation_lists_every_title() {
    let docs = include_str!("../../../../../docs/syntaxe-bloc-notes.md");
    let texts = Texts::of(Language::French);
    for (level, size) in (1..).zip(Size::TITLES) {
        let (marks, name) = ("#".repeat(level), texts.size_name(size));
        assert!(docs.contains(&format!("| `{marks} texte` | Titre `{name}` |")));
    }
}
