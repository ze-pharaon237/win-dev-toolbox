use super::*;

// RG-363, RG-369, RG-388, RG-395, RG-434 : les valeurs de départ, puis chaque choix relu.
#[test]
fn every_choice_is_read_back() {
    let settings: NotepadSettings = toml::from_str("").expect("the defaults");
    assert_eq!(settings, NotepadSettings::default());
    assert!(settings.converts_markdown);
    assert_eq!(settings.size_limit.bytes(), None);
    assert_eq!(settings.trash_kept.days(), Some(30));
    assert_eq!(settings.short_block.lines(), Some(20));

    let limits = SizeLimit::ALL.into_iter();
    let kept = Kept::ALL.into_iter().cycle();
    let blocks = ShortBlock::ALL.into_iter().cycle();
    let languages = CodeLanguage::ALL.into_iter().cycle();
    let choices = limits.zip(kept).zip(languages).zip(blocks);
    for (((size_limit, trash_kept), last_language), short_block) in choices {
        let settings = NotepadSettings {
            size_limit,
            trash_kept,
            last_language,
            short_block,
            converts_markdown: false,
            ..NotepadSettings::default()
        };
        let written = toml::to_string(&settings).expect("a TOML");
        assert_eq!(toml::from_str(&written), Ok(settings), "{written}");
    }
}
