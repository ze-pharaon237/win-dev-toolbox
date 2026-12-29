use super::*;

// RG-251 : 1 500 lignes, les 1 000 dernières restent.
#[test]
fn only_the_last_messages_are_kept() {
    let progress = Progress::default();
    for number in 0..1500 {
        progress.add_message(number.to_string());
    }
    let messages = progress.all_messages();
    assert_eq!(messages.lines().count(), 1000);
    assert!(messages.starts_with("500\n501\n") && messages.ends_with("\n1499"));
}

// RG-250 : tout est reçu, la base s'installe. L'étape suivante repart sans avancement.
#[test]
fn a_finished_download_becomes_an_installation() {
    let progress = Progress::default();
    progress.start(Stage::Downloading(Base::Java));
    let total = 10;
    progress.receive(Received { bytes: 9, total });
    assert_eq!(progress.snapshot().stage, Stage::Downloading(Base::Java));
    progress.receive(Received { bytes: 10, total });
    assert_eq!(progress.snapshot().stage, Stage::Installing(Base::Java));
    progress.start(Stage::Analyzing);
    assert_eq!(progress.snapshot().stage, Stage::Analyzing);
    assert_eq!(progress.snapshot().received, None);
}
