use super::*;

// ADR 0014 : un réglage absent prend sa valeur par défaut, un réglage inconnu est ignoré.
#[test]
fn a_missing_setting_has_its_default() {
    let settings: JwtSettings = toml::from_str("history = false\nfuture = 1").expect("valid");
    let expected = JwtSettings {
        has_history: false,
        ..JwtSettings::default()
    };
    assert_eq!(settings, expected);
    assert_eq!(JwtSettings::default().on_close, OnClose::Ask);
    assert!(toml::from_str::<JwtSettings>("on_close = \"maybe\"").is_err());
}

// Le fichier est modifiable à la main : ces noms ne doivent plus changer.
#[test]
fn the_file_format_is_stable() {
    let text = "history = true\non_close = \"ask\"\nkeep_secrets = true\n\
                update_delay_ms = 300\nmax_text_kb = 1024\npages_panel = true\n\n\
                [sizes]\n";
    assert_eq!(
        toml::to_string(&JwtSettings::default()).expect("valid"),
        text
    );
}
