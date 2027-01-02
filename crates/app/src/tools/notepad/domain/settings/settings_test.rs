use super::*;

// RG-363, RG-369, RG-388, RG-395, RG-434, RG-450, RG-459, RG-461, RG-567 : les valeurs de départ, puis chaque choix relu.
#[test]
fn every_choice_is_read_back() {
    let settings: NotepadSettings = toml::from_str("").expect("the defaults");
    assert_eq!(settings, NotepadSettings::default());
    assert!(settings.converts_markdown);
    assert_eq!(settings.size_limit.bytes(), None);
    assert_eq!(settings.trash_kept.days(), Some(30));
    assert_eq!(settings.short_block.lines(), 20);
    assert!(settings.saves_notes && settings.saves_files && settings.keeps_unsaved);
    assert_eq!(settings.memory_limit.megabytes(), Some(20));
    assert_eq!(MemoryLimit::None.bytes(), None);
    let limits = [
        SizeLimit::One,
        SizeLimit::Five,
        SizeLimit::Ten,
        SizeLimit::Fifty,
    ];
    let megabytes = limits.map(|limit| limit.bytes().map(|bytes| bytes / MEGABYTE));
    assert_eq!(megabytes, [1, 5, 10, 50].map(Some));
    assert_eq!(settings.pin_delay.hours(), 24);
    for pin_delay in PinDelay::ALL {
        let settings = NotepadSettings {
            pin_delay,
            ..NotepadSettings::default()
        };
        let written = toml::to_string(&settings).expect("a TOML");
        assert_eq!(toml::from_str(&written), Ok(settings), "{written}");
    }

    let limits = SizeLimit::ALL.into_iter().zip(MemoryLimit::ALL);
    let kept = Kept::ALL.into_iter().cycle();
    let blocks = BlockHeight::ALL.into_iter().cycle();
    let languages = CodeLanguage::ALL.into_iter().cycle();
    let choices = limits.zip(kept).zip(languages).zip(blocks);
    for ((((size_limit, memory_limit), trash_kept), last_language), short_block) in choices {
        let settings = NotepadSettings {
            size_limit,
            trash_kept,
            last_language,
            short_block,
            converts_markdown: false,
            memory_limit,
            saves_notes: false,
            saves_files: false,
            keeps_unsaved: false,
            ..NotepadSettings::default()
        };
        let written = toml::to_string(&settings).expect("a TOML");
        assert_eq!(toml::from_str(&written), Ok(settings), "{written}");
    }
}

// RG-747 : un nombre libre. « Toutes » n'existe plus. Un ancien fichier se lit quand même.
#[test]
fn an_old_block_height_is_still_read() {
    for (written, lines) in [
        ("all", 100),
        ("10_lines", 10),
        ("12_lines", 12),
        ("50_lines", 50),
    ] {
        let settings: NotepadSettings =
            toml::from_str(&format!("short_block = \"{written}\"")).expect("a TOML");
        assert_eq!(settings.short_block.lines(), lines);
    }
}
