use super::*;

fn names(column: Column) -> &'static str {
    match column {
        Column::Id => "Identifiant",
        Column::Severity => "Gravité",
        Column::Title => "Titre",
        _ => "Autre",
    }
}

fn severity(_: Severity) -> &'static str {
    "Élevée"
}

fn export(found: &[Vulnerability], columns: &[Column], separator: Separator) -> String {
    let names = Names {
        column: &names,
        severity: &severity,
    };
    let text = write(found, Ecosystem::Npm, columns, separator, &names);
    // RG-275 : le BOM, une seule fois, au début.
    let text = text.strip_prefix(BYTE_ORDER_MARK).expect("a BOM");
    assert!(!text.contains(BYTE_ORDER_MARK));
    text.to_owned()
}

fn titled(title: &str) -> Vulnerability {
    Vulnerability {
        title: title.to_owned(),
        ..Vulnerability::new("CVE-1", Severity::High)
    }
}

// RG-274 : les deux séparateurs, dans l'ordre reçu. L'ordre des colonnes ne dépend pas de mes clics.
#[test]
fn lines_follow_the_given_order() {
    let found = [titled("b, c"), titled("a; d")];
    let columns = [Column::Title, Column::Severity, Column::Id];
    assert_eq!(
        export(&found, &columns, Separator::Semicolon),
        "Identifiant;Gravité;Titre\r\nCVE-1;Élevée;b, c\r\nCVE-1;Élevée;\"a; d\"\r\n"
    );
    assert_eq!(
        export(&found, &columns, Separator::Comma),
        "Identifiant,Gravité,Titre\r\nCVE-1,Élevée,\"b, c\"\r\nCVE-1,Élevée,a; d\r\n"
    );
}

// RG-275 : accents, guillemets, retour à la ligne et formule.
#[test]
fn special_values_are_escaped() {
    for (title, expected) in [
        ("déjà vu", "déjà vu"),
        ("un \"mot\"", "\"un \"\"mot\"\"\""),
        ("deux\nlignes", "\"deux\nlignes\""),
        ("=1+1", "'=1+1"),
        ("+1", "'+1"),
        ("-1", "'-1"),
        ("@babel/core", "'@babel/core"),
        ("=A1;\"b\"", "\"'=A1;\"\"b\"\"\""),
        ("a=1", "a=1"),
    ] {
        let text = export(&[titled(title)], &[Column::Title], Separator::Semicolon);
        assert_eq!(text, format!("Titre\r\n{expected}\r\n"));
    }
}

// RG-274 : chaque colonne a sa valeur, avec une vraie réponse de Trivy.
#[test]
fn every_column_has_its_value() {
    let source = include_str!("../../../test_trivy/npm.json");
    let document: serde_json::Value = serde_json::from_str(source).expect("valid");
    let found = document["Results"][0]["Vulnerabilities"][0].clone();
    let mut found: Vulnerability = serde_json::from_value(found).expect("valid");
    found.path = "app.jar/lib.jar".to_owned();
    for column in Column::ALL {
        let text = export(&[found.clone()], &[column], Separator::Semicolon);
        let value = text.split_once("\r\n").expect("two lines").1.trim_end();
        let expected = match column {
            Column::Id => "CVE-2020-8203",
            Column::Severity => "Élevée",
            Column::Library => "lodash",
            Column::Installed => "4.17.15",
            Column::Proposed | Column::FixedVersions => "4.17.19",
            Column::Title => "nodejs-lodash: prototype pollution in zipObjectDeep function",
            Column::Link => "https://avd.aquasec.com/nvd/cve-2020-8203",
            Column::Status => "fixed",
            Column::Description => {
                "Prototype pollution attack when using _.zipObjectDeep in lodash before 4.17.20."
            }
            Column::CvssScore => "7.4",
            Column::CvssVector => "CVSS:3.1/AV:N/AC:H/PR:N/UI:N/S:U/C:N/I:H/A:H",
            Column::SeveritySource => "ghsa",
            Column::Cwe => "CWE-770, CWE-1321",
            Column::Published => "2020-07-15",
            Column::Modified => "2026-11-02",
            Column::Path => "app.jar/lib.jar",
            Column::References => {
                assert!(value.starts_with("https://access.redhat.com/"));
                continue;
            }
        };
        assert_eq!(value, expected, "{column:?}");
    }
}
