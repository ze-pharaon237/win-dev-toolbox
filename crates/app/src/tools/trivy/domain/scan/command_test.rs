use std::path::PathBuf;

use super::*;

fn folders() -> Folders {
    Folders::new(PathBuf::from("appli/.cache/trivy"))
}

fn texts(step: Step<'_>) -> Vec<String> {
    let arguments = arguments(step, &folders());
    let text = |argument: &OsString| argument.to_string_lossy().into_owned();
    arguments.iter().map(text).collect()
}

fn scan(kind: FileKind, uses_maven: bool, dev_dependencies: bool) -> Vec<String> {
    texts(Step::Scan {
        file: Path::new("copie/fichier"),
        kind,
        report: Path::new("copie/report.json"),
        uses_maven,
        dev_dependencies,
    })
}

fn has(arguments: &[String], option: &str) -> bool {
    arguments.iter().any(|argument| argument == option)
}

// RG-258 à RG-260 : pour chaque commande, sans exception.
#[test]
fn every_command_is_private_and_stays_in_the_app_folder() {
    let mut commands = Base::ALL.map(|base| texts(Step::Download(base))).to_vec();
    commands.push(scan(FileKind::Jar, true, true));
    commands.push(scan(FileKind::Pom, true, true));
    for command in commands {
        assert_eq!(command[1..3], ["--cache-dir", "appli/.cache/trivy"]);
        for option in [
            "--disable-telemetry",
            "--skip-version-check",
            "--config=",
            "--ignorefile=",
        ] {
            assert!(has(&command, option), "{option} {command:?}");
        }
    }
}

// RG-255 : « fs » n'analyse pas un `.jar`.
#[test]
fn a_jar_has_its_own_action() {
    assert_eq!(scan(FileKind::Jar, false, true)[0], "rootfs");
    assert_eq!(scan(FileKind::PackageLock, false, true)[0], "fs");
}

// RG-259, RG-285 : le réseau seulement pour un `pom.xml`, et avec mon accord.
#[test]
fn only_an_allowed_pom_uses_the_network() {
    for kind in [FileKind::PackageLock, FileKind::GradleLock, FileKind::Jar] {
        assert!(has(&scan(kind, true, true), "--offline-scan"));
    }
    assert!(has(&scan(FileKind::Pom, false, true), "--offline-scan"));
    assert!(!has(&scan(FileKind::Pom, true, true), "--offline-scan"));
}

// RG-290, RG-298
#[test]
fn development_dependencies_follow_the_setting() {
    let option = "--include-dev-deps";
    assert!(has(&scan(FileKind::PackageLock, false, true), option));
    assert!(!has(&scan(FileKind::PackageLock, false, false), option));
    assert!(has(&scan(FileKind::GradleLock, false, true), option));
    assert!(!has(&scan(FileKind::GradleLock, false, false), option));
}

// RG-260 : les variables `TRIVY_*` disparaissent, le proxy reste.
#[test]
fn the_environment_only_keeps_the_proxy() {
    let current = [
        ("TRIVY_SEVERITY", "LOW"),
        ("https_proxy", "http://proxy.exemple:8080"),
        ("SystemRoot", "Windows"),
        ("USERPROFILE", "personnel"),
        ("TEMP", "ailleurs"),
        ("PATH", "ailleurs"),
    ];
    let current = current.map(|(name, value)| (name.into(), value.into()));
    let found = environment(current, &folders());
    let value = |name: &str| {
        let mut values = found.iter().filter(|(found, _)| found == name);
        let value = values.next().map(|(_, value)| value.to_string_lossy());
        assert!(values.next().is_none(), "{name}");
        value.map(|value| value.into_owned())
    };
    assert_eq!(value("TRIVY_SEVERITY"), None);
    assert_eq!(value("PATH"), None);
    let proxy = value("https_proxy");
    assert_eq!(proxy.as_deref(), Some("http://proxy.exemple:8080"));
    assert_eq!(value("SystemRoot").as_deref(), Some("Windows"));
    let home = value("USERPROFILE");
    assert_eq!(home.as_deref(), Some("appli/.cache/trivy/home"));
    let temporary = value("TEMP");
    assert_eq!(temporary.as_deref(), Some("appli/.cache/trivy/tmp"));
}

// RG-649 : pour Julia, le dossier de la copie. Pour les autres, le fichier.
#[test]
fn julia_needs_the_whole_folder() {
    let last = |kind| scan(kind, false, true).pop();
    assert_eq!(last(FileKind::JuliaManifest).as_deref(), Some("copie"));
    assert_eq!(last(FileKind::GoMod).as_deref(), Some("copie/fichier"));
}
