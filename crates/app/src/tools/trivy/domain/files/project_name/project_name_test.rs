use super::*;

fn name(file: &str) -> String {
    let file = Path::new(file);
    name_of(module_of(file, FileKind::of(file).expect("accepted file")))
}

// RG-248 : un module, un `build/libs` et un `target`.
#[test]
fn the_name_comes_from_the_last_two_folders() {
    for file in [
        "/dev/common/common-test/gradle.lockfile",
        "/dev/common/common-test/build/libs/test.jar",
        "/dev/common/common-test/build/libs/plugins/test.jar",
        "/dev/common/common-test/target/test.jar",
        "/dev/common/common-test/test.jar",
    ] {
        assert_eq!(name(file), "common.common-test", "{file}");
    }
    // Seul un `.jar` est produit par une compilation.
    assert_eq!(name("/dev/api/target/pom.xml"), "api.target");
}

// RG-552 : les mêmes dossiers que le nom.
#[test]
fn the_folders_are_those_of_the_name() {
    let folders = folders_of(Path::new("/dev/common/common-test"));
    assert_eq!(folders, ["common", "common-test"]);
    assert_eq!(folders_of(Path::new("/demo")), ["demo"]);
}

#[test]
fn a_file_near_the_root_still_has_a_name() {
    assert_eq!(name("/demo/pom.xml"), "demo");
    assert_eq!(name("/pom.xml"), "/");
    assert_eq!(name("/target/a.jar"), "/");
}
