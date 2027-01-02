use super::*;
use crate::test_bench::TestFolder;

fn skipped(text: &str, kind: FileKind) -> Option<(SkipReason, usize)> {
    look_in(text, kind).map(|part| (part.reason, part.libraries))
}

// RG-639 : les lignes que le vrai Trivy a sautées, puis celles qu'il a gardées.
#[test]
fn inexact_requirements_are_counted() {
    for line in [
        "requests>=2.0",
        "flask",
        "django~=2.2",
        "pyyaml===5.1",
        "urllib3==1.24.*",
        "demo @ https://exemple.fr/demo-1.0.zip",
        "git+https://exemple.fr/demo.git@v1.0#egg=demo",
        "-r autre.txt",
        "--requirement autre.txt",
        "-e .",
        "./demo.whl",
        "django \\",
    ] {
        let expected = Some((SkipReason::InexactVersions, 1));
        assert_eq!(skipped(line, FileKind::Requirements), expected, "{line}");
    }
    for line in [
        "",
        "# requests>=2.0",
        "django==2.2.0",
        "django == 2.2.0  # raison",
        "jinja2==2.10 ; python_version >= \"3.6\"",
        "uvicorn[standard]==0.11.0 \\",
        "    --hash=sha256:00",
        "demo>=1.0,==1.2rc1",
        "--index-url https://exemple.fr/simple",
        "-c contraintes.txt",
        "-i https://exemple.fr/simple",
    ] {
        assert_eq!(skipped(line, FileKind::Requirements), None, "{line}");
    }
    let many = "a>=1\nb==1\nc\n";
    let expected = Some((SkipReason::InexactVersions, 2));
    assert_eq!(skipped(many, FileKind::Requirements), expected);
}

// Écrit par PowerShell, ou avec une marque au début.
#[test]
fn every_encoding_of_windows_is_read() {
    let text = "django==2.2\nflask\n";
    let wide = |write: fn(u16) -> [u8; 2]| text.encode_utf16().flat_map(write).collect::<Vec<_>>();
    for bytes in [
        text.as_bytes().to_vec(),
        [&b"\xEF\xBB\xBF"[..], text.as_bytes()].concat(),
        [&b"\xFF\xFE"[..], &wide(u16::to_le_bytes)].concat(),
        [&b"\xFE\xFF"[..], &wide(u16::to_be_bytes)].concat(),
    ] {
        assert_eq!(decoded(&bytes), text);
    }
}

// RG-640
#[test]
fn an_old_go_mod_is_noticed() {
    let old = Some((SkipReason::OldGoMod, 0));
    for (text, expected) in [
        ("module a\n\ngo 1.16\n", old),
        ("module a\n", old),
        ("module a\n\ngo 1.9 // note\n", old),
        ("module a\n\ngo 1.17\n", None),
        ("module a\n\ngo 1.21.3\n\ntoolchain go1.22.0\n", None),
        ("module a\n\ngo 1.21rc2\n", None),
        ("module a\n\ngo 2.0\n", None),
    ] {
        assert_eq!(skipped(text, FileKind::GoMod), expected, "{text}");
    }
}

// RG-640 : les trois écritures, et les deux parties d'un fichier de pnpm 11.
#[test]
fn an_old_pnpm_lock_is_noticed() {
    let old = Some((SkipReason::OldPnpmLock, 0));
    for (text, expected) in [
        ("lockfileVersion: 5.4\n", old),
        ("lockfileVersion: '6.0'\n", old),
        ("lockfileVersion: '9.0'\n", None),
        (
            "lockfileVersion: '9.0'\n---\nlockfileVersion: '9.0'\n",
            None,
        ),
        ("", None),
    ] {
        assert_eq!(skipped(text, FileKind::PnpmLock), expected, "{text}");
    }
}

// RG-648
#[test]
fn the_develop_part_of_a_pipfile_is_counted() {
    let text = r#"{"default":{"a":{}},"develop":{"b":{},"c":{}}}"#;
    let expected = Some((SkipReason::PipfileDevelop, 2));
    assert_eq!(skipped(text, FileKind::PipfileLock), expected);
    for text in [r#"{"default":{"a":{}},"develop":{}}"#, "{}", "{"] {
        assert_eq!(skipped(text, FileKind::PipfileLock), None, "{text}");
    }
}

// RG-640, RG-648 : rien ne manque si je ne veux pas des dépendances de développement.
#[test]
fn ignored_dependencies_are_not_missing() {
    let test = TestFolder::new();
    let file = test.path().join("fichier");
    let found = |text: &str, kind, wants_dev| {
        fs::write(&file, text).expect("file written");
        find(&file, kind, wants_dev).expect("readable").is_some()
    };
    let pnpm = "lockfileVersion: '6.0'\n";
    assert!(found(pnpm, FileKind::PnpmLock, true));
    assert!(!found(pnpm, FileKind::PnpmLock, false));
    let pipfile = r#"{"develop":{"a":{}}}"#;
    assert!(found(pipfile, FileKind::PipfileLock, true));
    assert!(!found(pipfile, FileKind::PipfileLock, false));
    // Ceux-là ne dépendent pas du réglage.
    assert!(found("flask", FileKind::Requirements, false));
    assert!(found("module a", FileKind::GoMod, false));
    assert!(find(Path::new("absent"), FileKind::GoMod, true).is_err());
}
