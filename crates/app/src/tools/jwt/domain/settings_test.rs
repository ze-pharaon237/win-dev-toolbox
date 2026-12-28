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

// RG-100, RG-129 : les bornes, et une valeur démesurée écrite à la main.
#[test]
fn limits_and_delays_are_converted() {
    let with = |update_delay_ms, max_text_kb| JwtSettings {
        update_delay_ms,
        max_text_kb,
        ..JwtSettings::default()
    };
    assert_eq!(with(0, 25).text_limit(), 25 * 1024);
    assert_eq!(with(0, 0).text_limit(), usize::MAX);
    assert_eq!(with(0, 1).update_delay(), Duration::ZERO);
    assert_eq!(with(u32::MAX, 1).update_delay(), Duration::from_secs(10));
    assert!(SIZES.contains(&JwtSettings::default().max_text_kb));
    assert!(DELAYS.contains(&JwtSettings::default().update_delay_ms));
}
