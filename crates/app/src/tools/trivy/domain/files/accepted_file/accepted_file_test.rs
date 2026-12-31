use super::*;

// RG-241
#[test]
fn only_the_four_kinds_are_accepted() {
    let kind = |name: &str| FileKind::of(&Path::new("dossier").join(name));
    assert_eq!(kind("package-lock.json"), Some(FileKind::PackageLock));
    assert_eq!(kind("gradle.lockfile"), Some(FileKind::GradleLock));
    assert_eq!(kind("pom.xml"), Some(FileKind::Pom));
    assert_eq!(kind("api-1.0.jar"), Some(FileKind::Jar));
    assert_eq!(kind("API.JAR"), Some(FileKind::Jar));
    for name in [
        "package.json",
        "yarn.lock",
        "build.gradle",
        "api.war",
        "jar",
    ] {
        assert_eq!(kind(name), None, "{name}");
    }
}
