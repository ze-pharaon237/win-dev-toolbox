use super::*;
use crate::test_tools::{FakeGitHub, Page};

const START: &str = "https://github.com/start";

fn get(network: &FakeGitHub, max_size: usize) -> Result<Fetched, Failure> {
    fetch(network, START, max_size, &mut |_| Ok(()))
}

// RG-45 : seulement les trois serveurs de GitHub, en HTTPS.
#[test]
fn only_github_addresses_are_accepted() {
    for host in ALLOWED_HOSTS {
        let url = Url::parse(&format!("https://{host}/a?b=c")).expect("allowed address");
        assert_eq!((url.host(), url.path()), (host, "/a?b=c"));
    }
    for text in [
        "http://github.com/a",
        "https://github.com",
        "https://github.com.example.org/a",
        "https://github.com:8443/a",
        "https://github.com@example.org/a",
        "https://example.org/https://github.com/a",
        "https://GitHub.com/a",
        "https://github.com/a b",
        "https://github.com/a\r\nX: y",
        "/relative",
        "",
    ] {
        assert_eq!(Url::parse(text), Err(Failure::Invalid), "{text}");
    }
}

// RG-45 : une redirection vers un autre serveur n'est jamais suivie.
#[test]
fn a_redirect_elsewhere_is_refused_before_connecting() {
    let elsewhere = "https://example.org/fake";
    let network = FakeGitHub::default()
        .with(START, Page::Redirect(elsewhere))
        .with(elsewhere, Page::Content(b"fake".to_vec()));
    assert_eq!(get(&network, 100), Err(Failure::Invalid));
    assert_eq!(*network.asked.borrow(), [START]);
}

#[test]
fn endless_redirects_and_oversized_content_are_refused() {
    let network = FakeGitHub::default().with(START, Page::Redirect(START));
    assert_eq!(get(&network, 100), Err(Failure::Invalid));
    assert_eq!(network.asked.borrow().len(), MAX_REDIRECTS + 1);

    let network = FakeGitHub::default().with(START, Page::Content(vec![0; 10]));
    assert_eq!(get(&network, 10), Ok(Fetched::Done));
    assert_eq!(get(&network, 9), Err(Failure::Invalid));
}

// RG-54 : une panne, un refus et une absence sont trois cas différents.
#[test]
fn failures_are_told_apart() {
    assert_eq!(get(&FakeGitHub::default(), 1), Err(Failure::Network));
    for (code, expected) in [
        (403, Err(Failure::Refused)),
        (500, Err(Failure::Refused)),
        (404, Ok(Fetched::NotFound)),
    ] {
        let network = FakeGitHub::default().with(START, Page::Status(code));
        assert_eq!(get(&network, 1), expected, "{code}");
    }
}
