use super::*;

fn kind(name: &str) -> Option<FileKind> {
    FileKind::of(&Path::new("dossier").join(name))
}

// RG-636 : chaque fichier du tableau, avec et sans ses majuscules.
#[test]
fn only_the_known_files_are_accepted() {
    for (name, expected) in NAMES {
        assert_eq!(kind(name), Some(expected), "{name}");
        assert_eq!(kind(&name.to_uppercase()), Some(expected), "{name}");
        assert_eq!(expected.known_name(), Some(name));
    }
    assert_eq!(kind("api-1.0.jar"), Some(FileKind::Jar));
    assert_eq!(kind("API.JAR"), Some(FileKind::Jar));
    for name in [
        "package.json",
        "Cargo.toml",
        "Project.toml",
        "requirements-dev.txt",
        "build.gradle",
        "api.war",
        "api.exe",
        "jar",
    ] {
        assert_eq!(kind(name), None, "{name}");
    }
}

// RG-277 : les noms d'une liste gardée par la 0.36.0.
#[test]
fn the_first_names_of_the_list_do_not_change() {
    for (kind, name) in [
        (FileKind::PackageLock, "\"package_lock\""),
        (FileKind::GradleLock, "\"gradle_lock\""),
        (FileKind::Pom, "\"pom\""),
        (FileKind::Jar, "\"jar\""),
    ] {
        assert_eq!(serde_json::to_string(&kind).expect("written"), name);
    }
}
