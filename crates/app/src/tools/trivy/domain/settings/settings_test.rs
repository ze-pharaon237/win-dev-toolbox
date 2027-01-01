use super::*;

// RG-36, RG-290 : les valeurs par défaut de la fiche, et un réglage absent garde la sienne.
#[test]
fn a_missing_setting_has_its_default_value() {
    let settings: TrivySettings = toml::from_str("maven_access = \"never\"").expect("valid");
    let expected = TrivySettings {
        free_space_gb: 5,
        base_updates: BaseUpdates::WithScan,
        maven_access: MavenAccess::Never,
        dev_dependencies: true,
        gradle_test_dependencies: true,
        // RG-309, RG-67, RG-274, RG-308
        proposed_version: FixScope::Visible,
        notifications: true,
        export_columns: Column::DEFAULT.to_vec(),
        export_separator: Separator::Semicolon,
    };
    assert_eq!(settings, expected);
}

#[test]
fn settings_survive_a_round_trip() {
    let settings = TrivySettings {
        free_space_gb: 20,
        base_updates: BaseUpdates::ByHand,
        maven_access: MavenAccess::Allow,
        dev_dependencies: false,
        gradle_test_dependencies: true,
        proposed_version: FixScope::All,
        notifications: false,
        export_columns: vec![Column::Id, Column::CvssScore],
        export_separator: Separator::Comma,
    };
    let text = toml::to_string(&settings).expect("written");
    assert_eq!(toml::from_str(&text), Ok(settings));
}

// RG-291 : jamais moins de 5 Go, même écrit à la main.
#[test]
fn the_free_space_is_never_below_five_gigabytes() {
    let space = |free_space_gb| {
        TrivySettings {
            free_space_gb,
            ..TrivySettings::default()
        }
        .free_space()
    };
    assert_eq!(space(0), 5 * GIGABYTE);
    assert_eq!(space(20), 20 * GIGABYTE);
}

// RG-290, RG-298, RG-638 : chaque réglage ne concerne que ses fichiers.
#[test]
fn each_file_follows_its_own_setting() {
    for (npm, gradle) in [(true, false), (false, true)] {
        let settings = TrivySettings {
            dev_dependencies: npm,
            gradle_test_dependencies: gradle,
            ..TrivySettings::default()
        };
        let includes = |kind| settings.includes_dev_dependencies(kind);
        for kind in [
            FileKind::PackageLock,
            FileKind::PnpmLock,
            FileKind::BunLock,
            FileKind::ComposerLock,
            FileKind::UvLock,
            FileKind::PipfileLock,
        ] {
            assert_eq!(includes(kind), npm, "{kind:?}");
        }
        assert_eq!(includes(FileKind::GradleLock), gradle);
        // Jamais écartées sans le dire : Trivy les reconnaît dans certains `poetry.lock` seulement.
        for kind in [
            FileKind::YarnLock,
            FileKind::GoMod,
            FileKind::CargoLock,
            FileKind::PubspecLock,
            FileKind::PackageResolved,
            FileKind::PodfileLock,
            FileKind::JuliaManifest,
            FileKind::Requirements,
            FileKind::PoetryLock,
            FileKind::Pylock,
        ] {
            assert!(includes(kind), "{kind:?}");
        }
        for kind in [FileKind::Pom, FileKind::Jar] {
            assert!(!includes(kind), "{kind:?}");
        }
    }
}
