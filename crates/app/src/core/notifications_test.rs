use super::*;

fn news(title: &str) -> News {
    News::new(Outcome::Success, |language| NewsText {
        title: format!("{title} {language:?}"),
        detail: String::new(),
    })
}

fn titles(notifications: &Notifications) -> Vec<&str> {
    let all = notifications.all();
    all.map(|kept| &*kept.news.text(Language::French).title)
        .collect()
}

// RG-32 : la plus récente en premier, les 50 dernières seulement.
#[test]
fn only_the_last_ones_are_kept() {
    let mut notifications = Notifications::default();
    for number in 0..60 {
        notifications.receive(0, news(&number.to_string()));
    }
    assert_eq!(notifications.unread(), 50);
    let titles = titles(&notifications);
    assert_eq!((titles[0], titles[49]), ("59 French", "10 French"));
}

// La langue peut changer après coup.
#[test]
fn a_notification_exists_in_both_languages() {
    let news = news("scan");
    assert_eq!(news.text(Language::French).title, "scan French");
    assert_eq!(news.text(Language::English).title, "scan English");
}

// RG-32, RG-33 : ouvrir un outil ne rend lues que les siennes.
#[test]
fn seeing_a_tool_reads_only_its_notifications() {
    let mut notifications = Notifications::default();
    notifications.receive(0, news("a"));
    notifications.receive(1, news("b"));
    notifications.see(|tool, _| tool == 1);
    assert_eq!(notifications.unread(), 1);
    assert!(notifications.has_unseen(0) && !notifications.has_unseen(1));
    // Le message affiché était celui de l'outil 1.
    assert!(notifications.follow_message(0.0, true).is_none());
    // Lue, elle reste dans la cloche.
    assert_eq!(notifications.all().len(), 2);
}

// RG-321, RG-710
#[test]
fn a_result_in_the_settings_is_also_seen_there() {
    let mut notifications = Notifications::default();
    notifications.receive(0, news("scan"));
    let base = News {
        settings_tab: Some(1),
        ..news("base")
    };
    notifications.receive(1, base);
    // Un autre onglet ne le montre pas.
    notifications.see(|_, tab| tab == Some(0));
    assert_eq!(notifications.unread(), 2);
    notifications.see(|_, tab| tab == Some(1));
    assert!(notifications.has_unseen(0) && !notifications.has_unseen(1));
    assert_eq!(notifications.unread(), 1);
}

// RG-67 : ni message ni cloche, mais le repère reste.
#[test]
fn a_silent_result_only_marks_the_tab() {
    let mut notifications = Notifications::default();
    let silent = News {
        is_silent: true,
        ..news("scan")
    };
    notifications.receive(0, silent);
    assert_eq!(notifications.all().len(), 0);
    assert!(notifications.follow_message(0.0, true).is_none());
    assert!(notifications.has_unseen(0));
}

// RG-320 : le temps ne passe qu'au premier plan, et le message suivant repart de zéro.
#[test]
fn a_message_waits_until_the_window_is_in_front() {
    let mut notifications = Notifications::default();
    notifications.receive(0, news("a"));
    let left = |notifications: &mut Notifications, now, is_in_front| {
        let shown = notifications.follow_message(now, is_in_front);
        shown.map(|(_, left)| left)
    };
    assert_eq!(left(&mut notifications, 100.0, false), Some(8.0));
    assert_eq!(left(&mut notifications, 200.0, true), Some(8.0));
    assert_eq!(left(&mut notifications, 205.0, true), Some(3.0));
    notifications.receive(0, news("b"));
    assert_eq!(left(&mut notifications, 206.0, true), Some(8.0));
    assert_eq!(left(&mut notifications, 214.0, true), None);
    // RG-32 : le message parti, tout reste dans la cloche.
    assert_eq!(notifications.unread(), 2);
}
