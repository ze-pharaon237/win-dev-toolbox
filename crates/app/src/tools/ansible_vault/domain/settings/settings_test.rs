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

// RG-234 : « Chiffré » accepte un vault du plus gros texte permis.
#[test]
fn the_encrypted_text_has_its_own_limit() {
    let with = |max_text_kb| VaultSettings {
        max_text_kb,
        ..VaultSettings::default()
    };
    assert_eq!(with(25).encrypted_limit(), 125 * 1024);
    assert_eq!(with(0).encrypted_limit(), usize::MAX);
}
