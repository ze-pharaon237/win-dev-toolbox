use super::*;

/// Le vrai téléchargement de la base, relevé avec Trivy 0.77.0.
const DOWNLOAD: &str = include_str!("../../test_trivy/db.err");
const MEGABYTE: f64 = 1024.0 * 1024.0;

fn read_by(size: usize) -> Vec<Heard> {
    let mut output = TrivyOutput::default();
    let mut heard: Vec<_> = DOWNLOAD
        .as_bytes()
        .chunks(size)
        .flat_map(|chunk| output.read(chunk))
        .collect();
    heard.extend(output.finish());
    heard
}

fn messages(heard: &[Heard]) -> Vec<&str> {
    fn message(heard: &Heard) -> Option<&str> {
        match heard {
            Heard::Message(text) => Some(text),
            Heard::Received(_) => None,
        }
    }
    heard.iter().filter_map(message).collect()
}

fn received(heard: &[Heard]) -> Vec<Received> {
    let received = |heard: &Heard| match heard {
        Heard::Received(received) => Some(*received),
        Heard::Message(_) => None,
    };
    heard.iter().filter_map(received).collect()
}

// RG-250, RG-251 : quel que soit l'endroit où les morceaux sont coupés.
#[test]
fn a_real_download_is_read_whatever_the_chunks() {
    let total = (149.44 * MEGABYTE) as u64;
    for size in [1, 7, 100, 4096, DOWNLOAD.len()] {
        let heard = read_by(size);
        let messages = messages(&heard);
        assert_eq!(messages.len(), 4, "{size} {messages:?}");
        assert!(messages[3].ends_with("repo=\"mirror.gcr.io/aquasec/trivy-db:2\""));
        assert!(messages[3].contains("Artifact successfully downloaded"));
        let received = received(&heard);
        assert!(received.iter().all(|step| step.total == total), "{size}");
        assert!(received.is_sorted_by_key(|step| step.bytes), "{size}");
        let last = Received {
            bytes: total,
            total,
        };
        assert_eq!(received.last(), Some(&last), "{size}");
    }
}

#[test]
fn the_progress_arrives_before_the_end_of_the_line() {
    let mut output = TrivyOutput::default();
    let heard = output.read(b"8.00 MiB / 1.50 GiB [-->__] 0.52% ? p/s ?16.00 MiB / 1.5");
    let first = Received {
        bytes: 8 << 20,
        total: 3 << 29,
    };
    assert_eq!(heard, [Heard::Received(first)]);
    let heard = output.read(b"0 GiB [-->__] 1.04%");
    let second = Received {
        bytes: 16 << 20,
        total: 3 << 29,
    };
    assert_eq!(heard, [Heard::Received(second)]);
}

// Un message d'erreur tient sur plusieurs lignes, sans heure. Un accent peut être coupé en deux.
#[test]
fn every_line_of_an_error_is_kept() {
    let mut output = TrivyOutput::default();
    let text = "2026-12-29T14:04:39Z\tFATAL\tétat\n\t* Get \"https://exemple\" / x\n\n".as_bytes();
    let mut heard = output.read(&text[..28]);
    heard.extend(output.read(&text[28..]));
    heard.extend(output.finish());
    let expected = [
        "2026-12-29T14:04:39Z FATAL état",
        " * Get \"https://exemple\" / x",
    ];
    assert_eq!(messages(&heard), expected);
}

// Un texte sans fin ne remplit pas la mémoire.
#[test]
fn an_endless_line_is_dropped() {
    let mut output = TrivyOutput::default();
    for _ in 0..10 {
        output.read(&[b'x'; LONGEST_REST]);
    }
    assert!(output.rest.len() <= LONGEST_REST);
}
