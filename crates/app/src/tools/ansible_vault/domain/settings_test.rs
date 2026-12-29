use super::*;

// Le fichier est modifiable à la main : ces noms ne doivent plus changer.
#[test]
fn the_file_format_is_stable() {
    let text = "on_close = \"ask\"\nkeep_password = true\nencrypt_password = true\nupdate_delay_ms = 300\nmax_text_kb = 1024\nview = \"list\"\n\n[sizes]\n";
    let settings = VaultSettings::default();
    assert_eq!(toml::to_string(&settings).expect("valid"), text);
    // Celui de la version 0.12.0 n'a que les tailles.
    let old = toml::from_str::<VaultSettings>("[sizes]\n").expect("valid");
    assert_eq!(old, settings);
}

// RG-234 : les bornes, et une valeur démesurée écrite à la main.
#[test]
fn limits_and_delays_are_converted() {
    let with = |update_delay_ms, max_text_kb| VaultSettings {
        update_delay_ms,
        max_text_kb,
        ..VaultSettings::default()
    };
    assert_eq!(with(0, 25).text_limit(), 25 * 1024);
    assert_eq!(with(0, 25).encrypted_limit(), 125 * 1024);
    assert_eq!(with(0, 0).text_limit(), usize::MAX);
    assert_eq!(with(0, 0).encrypted_limit(), usize::MAX);
    assert_eq!(with(0, 1).update_delay(), Duration::ZERO);
    assert_eq!(with(u32::MAX, 1).update_delay(), Duration::from_secs(10));
}
