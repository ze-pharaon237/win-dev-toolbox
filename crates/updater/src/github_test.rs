use super::*;
use crate::test_tools::{self, FakeGitHub, Page, SETUP_URL, answer, digest_text};

fn version(text: &str) -> Version {
    text.parse().expect("valid version")
}

fn read_tag(tag: &str) -> Result<Option<Version>, Failure> {
    let release = read(&answer(tag, &digest_text()), version("0.6.0"))?;
    Ok(release.map(|release| release.version))
}

// RG-51 : seulement une version supérieure à celle en place.
#[test]
fn only_a_newer_version_is_proposed() {
    assert_eq!(read_tag("v0.6.1"), Ok(Some(version("0.6.1"))));
    assert_eq!(read_tag("v0.10.0"), Ok(Some(version("0.10.0"))));
    assert_eq!(read_tag("v0.6.0"), Ok(None));
    assert_eq!(read_tag("v0.5.9"), Ok(None));
    for tag in ["0.7.0", "v0.7", "v0.7.0-beta", "latest", ""] {
        assert_eq!(read_tag(tag), Err(Failure::Invalid), "{tag}");
    }
}

// RG-51 : l'adresse est celle du dépôt officiel, et l'empreinte celle annoncée par GitHub.
#[test]
fn the_release_comes_from_the_official_repository() {
    assert_eq!(test_tools::LATEST, LATEST);
    let network = FakeGitHub::publishing_0_7_0();
    let release = newer_release(&network, version("0.6.0"));
    let release = release.expect("valid answer").expect("newer version");
    assert_eq!(release.url, SETUP_URL);
    assert_eq!(format!("sha256:{}", release.digest), digest_text());
    assert_eq!(*network.asked.borrow(), [LATEST]);
}

// RG-51 : sans empreinte lisible, ou sans installeur, la version est refusée.
#[test]
fn a_release_that_cannot_be_checked_is_refused() {
    let no_setup = br#"{"tag_name": "v0.7.0", "assets": []}"#.to_vec();
    let no_digest = br#"{"tag_name": "v0.7.0", "assets":
        [{"name": "NgBlays-DevToolBox-0.7.0-setup.exe", "digest": null}]}"#;
    for body in [
        no_setup,
        no_digest.to_vec(),
        answer("v0.7.0", "sha256:00"),
        answer("v0.7.0", &digest_text().replace("sha256", "md5")),
        b"not json".to_vec(),
        Vec::new(),
    ] {
        assert_eq!(read(&body, version("0.6.0")), Err(Failure::Invalid));
    }
}

#[test]
fn no_published_version_is_not_an_error() {
    let network = FakeGitHub::default().with(LATEST, Page::Status(404));
    assert_eq!(newer_release(&network, version("0.6.0")), Ok(None));
}
