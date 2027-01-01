use super::*;
use Ecosystem::{CocoaPods, Java, Npm, Python};

fn assert_sorted(ecosystem: Ecosystem, versions: &[&str]) {
    for (index, a) in versions.iter().enumerate() {
        for (other, b) in versions.iter().enumerate() {
            let expected = index.cmp(&other);
            assert_eq!(ecosystem.compare(a, b), expected, "{a} {b}");
        }
    }
}

// RG-271 : 10.1.9 avant 10.1.10, et l'ordre des mots de Maven.
#[test]
fn java_versions_are_sorted_like_maven() {
    assert_sorted(Java, &["9.0.107", "10.1.9", "10.1.10", "10.1.42"]);
    assert_sorted(
        Java,
        &[
            "2.0-alpha1",
            "2.0-beta9",
            "2.0-M2",
            "2.0.0-rc1",
            "2.0-rc2",
            "2.0-SNAPSHOT",
            "2.0",
            "2.0-jre",
            "2.0.1",
            "20201212113344556677889900",
        ],
    );
    for (a, b) in [
        ("5.3.18.RELEASE", "5.3.18"),
        ("1.0", "1.0.0"),
        ("v1.2", "1.2"),
        ("1.01", "1.1"),
    ] {
        assert_eq!(Java.compare(a, b), Ordering::Equal, "{a} {b}");
    }
}

// L'exemple donné par semver.org.
#[test]
fn npm_versions_are_sorted_like_semver() {
    assert_sorted(
        Npm,
        &[
            "1.0.0-1",
            "1.0.0-alpha",
            "1.0.0-alpha.1",
            "1.0.0-alpha.beta",
            "1.0.0-beta",
            "1.0.0-beta.2",
            "1.0.0-beta.11",
            "1.0.0-rc.1",
            "1.0.0",
            "1.0.1",
        ],
    );
    assert_eq!(Npm.compare("1.0.0+7", "1.0.0"), Ordering::Equal);
    // Un mot inconnu est une version d'essai pour npm, pas pour Maven.
    assert!(Npm.compare("1.0.0-jre", "1.0.0").is_lt());
}

// RG-271 : plusieurs branches corrigées, 10.1.9 et 10.1.10, et sans correctif.
#[test]
fn the_smallest_higher_fix_is_proposed() {
    let proposed = |installed, fixed| proposed(Java, installed, fixed);
    let some = |version: &str| Some(version.to_owned());
    let fixed = "2.15.0, 2.3.1, 2.12.2";
    assert_eq!(proposed("2.14.1", fixed), some("2.15.0"));
    assert_eq!(proposed("2.11.0", fixed), some("2.12.2"));
    assert_eq!(proposed("2.0", fixed), some("2.3.1"));
    assert_eq!(proposed("10.1.8", "10.1.10, 10.1.9"), some("10.1.9"));
    assert_eq!(proposed("10.1.9", "10.1.10, 9.0.1"), some("10.1.10"));
    assert_eq!(proposed("1.0", ""), None);
    // Jamais un retour en arrière.
    assert_eq!(proposed("3.0", "2.9"), None);
}

// RG-271, RG-311 : celle qui corrige tout, sans compter celles qui n'ont pas de correctif.
#[test]
fn one_version_fixes_everything() {
    let proposed = |installed, fixed: &[&str]| proposed_for_all(Java, installed, fixed);
    let some = |version: &str| Some(version.to_owned());
    let all = ["10.1.9", "10.1.10, 11.0.2", ""];
    assert_eq!(proposed("10.1.1", &all), some("10.1.10"));
    // 2.12.4 corrige aussi la première, qui est dans la même branche.
    let same_branch = ["2.12.2, 2.15.0", "2.12.4, 2.17.0"];
    assert_eq!(proposed("2.12.1", &same_branch), some("2.12.4"));
    // 2.13.0 est après 2.12.2, mais dans une branche corrigée plus tard.
    let other_branch = ["2.12.2, 2.15.0", "2.13.0"];
    assert_eq!(proposed("2.12.1", &other_branch), some("2.15.0"));
    assert_eq!(proposed("1.0", &["", ""]), None);
    assert_eq!(proposed("1.0", &[]), None);
}

// RG-642 : chaque langage a sa règle. Go écrit « v » devant la version installée, pas devant la corrigée.
#[test]
fn the_fix_follows_the_rules_of_the_language() {
    let some = |version: &str| Some(version.to_owned());
    assert_eq!(proposed(Npm, "v0.3.0", "0.3.3, 0.2.9"), some("0.3.3"));
    let date = "0.0.0-20210520170846-37e1c6afe023";
    let installed = "v0.0.0-20210226172049-e18ecbb05110";
    assert_eq!(proposed(Npm, installed, date), some(date));
    assert_eq!(proposed(Npm, "v2.0.0+incompatible", "2.0.0"), None);
    // Une version d'essai est avant la version, et « .post1 » après.
    assert_eq!(proposed(Python, "1.0rc1", "1.0, 1.0.post1"), some("1.0"));
    assert_eq!(proposed(Python, "1.0.dev1", "1.0a1"), some("1.0a1"));
    assert_eq!(
        proposed(Python, "1.0", "1.0rc2, 1.0.post1"),
        some("1.0.post1")
    );
    assert_eq!(proposed(CocoaPods, "1.0.beta.2", "1.0"), some("1.0"));
    assert_eq!(proposed(CocoaPods, "1.0", "1.0.rc.1"), None);
    let all = ["2.1.11, 2.2.4", "2.2.9, 3.0.1"];
    assert_eq!(proposed_for_all(Python, "2.2", &all), some("2.2.9"));
}

// RG-271 : d'anciennes fiches de npm donnent une condition. Seule la version à installer est affichée.
#[test]
fn a_condition_is_read_as_a_version() {
    let proposed = |installed, fixed| proposed(Npm, installed, fixed);
    let some = |version: &str| Some(version.to_owned());
    assert_eq!(proposed("4.17.4", ">=4.17.19"), some("4.17.19"));
    assert_eq!(proposed("0.3.0", ">= 0.5.0"), some("0.5.0"));
    assert_eq!(proposed("0.2.0", "~0.2.2, >=0.3.2"), some("0.2.2"));
    assert_eq!(proposed("3.10.0", "=3.10.1, >=3.10.3"), some("3.10.1"));
    // La limite haute n'est ni affichée, ni proposée.
    assert_eq!(proposed("3.0.0", ">=3.11 <4, >=4.5"), some("3.11"));
    assert_eq!(proposed("4.1.0", ">=3.1.3 < 4.0.0, >=4.1.1"), some("4.1.1"));
    assert_eq!(
        proposed("3.5.0", ">= 3.4.5, < 4.0.0, >= 4.4.8"),
        some("4.4.8")
    );
    let all = [">=4.17.19", "4.17.21", ">=4.17.5 <5.0.0"];
    assert_eq!(proposed_for_all(Npm, "4.17.4", &all), some("4.17.21"));
}

// RG-263, RG-271 : « <0.0.0 » veut dire qu'aucune version n'est corrigée.
#[test]
fn a_library_never_fixed_has_no_version() {
    assert_eq!(proposed(Npm, "1.0.0", "<0.0.0"), None);
    assert_eq!(proposed_for_all(Npm, "1.0.0", &["<0.0.0"]), None);
    for (fixed, expected) in [
        ("<0.0.0", false),
        ("", false),
        (">=", false),
        ("1.2", true),
        (">1.2", true),
    ] {
        assert_eq!(is_fixable(fixed), expected, "{fixed}");
    }
}

// RG-271 : la version qui suit 1.10.8 n'est pas nommée. 1.10.8 elle-même ne corrige rien.
#[test]
fn a_fix_after_a_version_is_said_as_such() {
    let some = |version: &str| Some(version.to_owned());
    assert_eq!(proposed(Npm, "1.10.8", ">1.10.8"), some("> 1.10.8"));
    assert_eq!(proposed(Npm, "1.10.9", "> 1.10.8"), None);
    let all = ["1.10.8", ">1.10.8"];
    assert_eq!(proposed_for_all(Npm, "1.10.0", &all), some("> 1.10.8"));
    let all = [">1.10.8", "1.11.0"];
    assert_eq!(proposed_for_all(Npm, "1.10.0", &all), some("1.11.0"));
}
