use super::*;

fn version(text: &str) -> Version {
    text.parse().expect("valid version")
}

// RG-51 : l'ordre est celui des nombres, pas celui du texte.
#[test]
fn versions_are_compared_as_numbers() {
    assert!(version("0.10.0") > version("0.9.9"));
    assert!(version("1.0.0") > version("0.99.99"));
    assert!(version("0.6.0") == version("0.6.0"));
}

#[test]
fn only_plain_versions_are_accepted() {
    for text in [
        "",
        "1",
        "1.2",
        "1.2.3.4",
        "v1.2.3",
        "01.2.3",
        "+1.2.3",
        "1.2.3-beta",
        "1..3",
        " 1.2.3",
    ] {
        assert_eq!(text.parse::<Version>(), Err(Unexpected), "{text}");
    }
}

#[test]
fn a_digest_is_64_hexadecimal_digits() {
    let text = "00ff".repeat(16);
    let digest: Digest = text.parse().expect("valid digest");
    assert_eq!(digest.to_string(), text);
    for text in ["", "00", &"0".repeat(63), &"0g".repeat(32), &"é".repeat(32)] {
        assert_eq!(text.parse::<Digest>(), Err(Unexpected), "{text}");
    }
}

// Chaque réponse écrite par updater.exe est relue à l'identique par l'appli.
#[test]
fn every_reply_is_read_back() {
    let mut replies = vec![
        Reply::UpToDate,
        Reply::Available(version("0.7.0")),
        Reply::Ready(version("0.7.0"), Digest([171; 32])),
    ];
    replies.extend(Failure::ALL.map(|(failure, _)| Reply::Failed(failure)));
    for reply in replies {
        assert_eq!(reply.to_string().parse(), Ok(reply));
    }
    for text in [
        "",
        "available",
        "available x",
        "ready 0.7.0",
        "failed unknown",
        "up-to-date 1",
    ] {
        assert_eq!(text.parse::<Reply>(), Err(Unexpected), "{text}");
    }
}
