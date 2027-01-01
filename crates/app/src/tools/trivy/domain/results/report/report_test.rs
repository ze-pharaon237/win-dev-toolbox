use super::*;

/// Les vraies réponses de Trivy 0.77.0 pour de faux projets.
const VULNERABLE: &str = include_str!("../../../test_trivy/npm.json");
const CLEAN: &str = include_str!("../../../test_trivy/clean.json");
const DAMAGED: &str = include_str!("../../../test_trivy/damaged.json");
const EMPTY: &str = include_str!("../../../test_trivy/empty.json");
const NO_VERSION: &str = include_str!("../../../test_trivy/pom_no_version.json");
const NO_VERSION_MESSAGES: &str = include_str!("../../../test_trivy/pom_no_version.err");
const NO_MAVEN_MESSAGES: &str = include_str!("../../../test_trivy/pom_no_maven.err");

fn report(text: &str, not_found: &[&str]) -> Report {
    let document = serde_json::from_str(text).expect("valid report");
    let not_found = not_found.iter().map(|name| (*name).to_owned());
    sort_out(document, not_found.collect())
}

fn missing(messages: &str) -> BTreeSet<&str> {
    messages.lines().filter_map(missing_library).collect()
}

// RG-255 : sain, abîmé et sans bibliothèque. Trivy annonce un succès dans les trois cas.
#[test]
fn only_a_healthy_file_is_analyzed() {
    let state = |text| {
        let report = report(text, &[]);
        assert!(report.vulnerabilities.is_empty());
        report.is_analyzed
    };
    assert!(state(CLEAN));
    assert!(!state(DAMAGED));
    assert!(!state(EMPTY));
}

#[test]
fn vulnerabilities_are_sorted_from_the_worst() {
    let report = report(VULNERABLE, &[]);
    assert_eq!(report.vulnerabilities.len(), 8);
    assert!(
        report
            .vulnerabilities
            .is_sorted_by_key(|found| found.severity)
    );
    let counts = Severity::FROM_WORST.map(|severity| report.summary().count(severity));
    assert_eq!(counts.iter().sum::<usize>(), 8);
    let known = report
        .vulnerabilities
        .iter()
        .find(|v| v.id == "CVE-2020-8203");
    let known = known.expect("a known vulnerability");
    assert_eq!(known.severity, Severity::High);
    assert_eq!(known.library, "lodash");
    assert_eq!((&*known.installed, &*known.fixed), ("4.17.15", "4.17.19"));
    assert!(known.title.contains("zipObjectDeep"));
}

// RG-269 : une autre version de la même bibliothèque compte, elle.
#[test]
fn a_repeated_vulnerability_counts_once() {
    let found = |version: &str| {
        format!(
            "{{\"VulnerabilityID\":\"CVE-1\",\"PkgName\":\"a\",\"InstalledVersion\":\"{version}\",\
             \"Severity\":\"NOUVELLE\"}}"
        )
    };
    let (one, two) = (found("1"), found("2"));
    let text = format!(
        "{{\"Results\":[{{\"Vulnerabilities\":[{one},{one},{two}]}},{{\"Vulnerabilities\":[{one}]}}]}}"
    );
    let report = report(&text, &[]);
    assert_eq!(report.vulnerabilities.len(), 2);
    assert_eq!(report.summary().count(Severity::Unknown), 2);
}

// RG-283 : une version introuvable. Le parent absent est signalé aussi.
#[test]
fn a_library_without_version_makes_the_report_incomplete() {
    assert_eq!(report(NO_VERSION, &[]).incomplete, 1);
    assert_eq!(missing(NO_VERSION_MESSAGES), ["demo:parent"].into());
}

// RG-283 : dépôt Maven inaccessible.
#[test]
fn an_unreachable_maven_repository_is_noticed() {
    let names = missing(NO_MAVEN_MESSAGES);
    assert_eq!(names, ["org.apache.logging.log4j:log4j-core"].into());
    let name = "org.apache.logging.log4j:log4j-core";
    // La même bibliothèque, sans version en plus, ne compte qu'une fois.
    assert_eq!(report(NO_VERSION, &[name]).incomplete, 1);
    assert_eq!(report(CLEAN, &[name]).incomplete, 1);
    assert_eq!(
        missing_library("INFO [pom] Detecting vulnerabilities..."),
        None
    );
}

#[test]
fn an_unreadable_report_is_an_error() {
    assert!(read(Path::new("absent.json"), BTreeSet::new()).is_err());
}

// RG-273, RG-274 : ce que le détail et l'export montrent en plus.
#[test]
fn a_vulnerability_keeps_its_details() {
    let report = report(VULNERABLE, &[]);
    let mut known = report.vulnerabilities.iter();
    let known = known.find(|v| v.id == "CVE-2020-8203");
    let known = known.expect("a known vulnerability");
    assert!(known.description.starts_with("Prototype pollution"));
    assert_eq!(known.link, "https://avd.aquasec.com/nvd/cve-2020-8203");
    assert_eq!(known.source(), "GitHub Security Advisory npm");
    assert_eq!(known.cwe, ["CWE-770", "CWE-1321"]);
    assert!(known.published.starts_with("2020-07-15"));
    assert!(known.references.len() > 20);
    let (score, vector) = known.cvss().expect("a score");
    assert_eq!(score.to_string(), "7.4");
    assert!(vector.starts_with("CVSS:3.1/"));
}

// Le score de l'organisme qui a donné la gravité, sinon celui du NVD, sinon le premier.
#[test]
fn the_score_comes_from_the_source_of_the_severity() {
    let score = |source: &str, scores: &str| {
        let text = format!(
            "{{\"VulnerabilityID\":\"CVE-1\",\"SeveritySource\":\"{source}\",\"CVSS\":{{{scores}}}}}"
        );
        let found: Vulnerability = serde_json::from_str(&text).expect("valid");
        found.cvss().map(|(score, _)| score.to_string())
    };
    let all = r#""a":{"V3Score":1.5},"ghsa":{"V3Score":2.5},"nvd":{"V3Score":3.5}"#;
    assert_eq!(score("ghsa", all).as_deref(), Some("2.5"));
    assert_eq!(score("autre", all).as_deref(), Some("3.5"));
    let only_v2 = r#""a":{"V3Score":1.5},"nvd":{"V2Score":3.5}"#;
    assert_eq!(score("nvd", only_v2).as_deref(), Some("1.5"));
    assert_eq!(score("nvd", ""), None);
}
