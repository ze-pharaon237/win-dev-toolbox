use super::*;

fn validity(marks: &[DateMark], now: i64) -> Option<Validity> {
    period(marks).map(|period| period.validity(now))
}

/// 28/12/2026 12:48 à Paris, l'exemple de la fiche.
const EXPIRY: i64 = 1_798_458_480;

fn mark(name: &'static str, value: &str) -> DateMark {
    DateMark::from(Member {
        name,
        line: 1,
        value: value.to_owned(),
    })
}

fn exp(value: &str) -> DateValue {
    mark("exp", value).value
}

// RG-74 : la limite est exacte, sans marge.
#[test]
fn a_token_expires_exactly_at_exp() {
    let marks = [mark("exp", "1798458480")];
    let current = Validity::Current { until: EXPIRY };
    let expired = Validity::Expired { since: EXPIRY };
    assert_eq!(validity(&marks, EXPIRY - 1), Some(current));
    assert_eq!(validity(&marks, EXPIRY), Some(expired));
    assert_eq!(validity(&marks, EXPIRY + 1), Some(expired));
}

// RG-74
#[test]
fn a_token_can_be_too_early_or_never_expire() {
    let marks = [mark("nbf", "100"), mark("exp", "200")];
    assert_eq!(validity(&marks, 99), Some(Validity::NotYet { from: 100 }));
    assert_eq!(
        validity(&marks, 100),
        Some(Validity::Current { until: 200 })
    );
    assert_eq!(
        validity(&marks, 200),
        Some(Validity::Expired { since: 200 })
    );
    assert_eq!(validity(&marks[..1], 100), Some(Validity::NoExpiry));
    assert_eq!(validity(&[mark("iat", "5")], 1), Some(Validity::NoExpiry));
    assert_eq!(validity(&[], 1), Some(Validity::NoExpiry));
    // Un champ en double : le dernier compte (RG-71).
    let twice = [mark("exp", "100"), mark("exp", "300")];
    assert_eq!(
        validity(&twice, 200),
        Some(Validity::Current { until: 300 })
    );
    // RG-128 : sans vraie date, aucun des quatre états n'est affirmé.
    assert_eq!(validity(&[mark("exp", "\"100\"")], 1), None);
}

// RG-128
#[test]
fn odd_values_are_recognized() {
    assert_eq!(exp("1798458480"), DateValue::At(EXPIRY));
    assert_eq!(exp("0"), DateValue::At(0));
    assert_eq!(exp("1.79845848e9"), DateValue::At(EXPIRY));
    // Arrondi vers le haut : jamais expiré trop tôt.
    assert_eq!(exp("1798458479.2"), DateValue::At(EXPIRY));
    assert_eq!(exp("1798458480000"), DateValue::Milliseconds(EXPIRY));
    for absurd in [
        "",
        "null",
        "true",
        "\"1798458480\"",
        "\"NaN\"",
        "1e400",
        "1798458480000000",
        "-99999999999999",
        "99999999999999999999999",
    ] {
        assert_eq!(exp(absurd), DateValue::Invalid, "{absurd}");
    }
}

// RG-73, RG-75 : l'écart affiché reste vrai jusqu'à la seconde annoncée, et change à cette seconde.
#[test]
fn a_gap_tells_exactly_when_it_changes() {
    let shown = |now, at| {
        let gap = gap(now, at);
        (gap.is_future, gap.count, gap.unit)
    };
    assert_eq!(shown(0, 48 * 60), (true, 48, Unit::Minute));
    assert_eq!(shown(48 * 60, 0), (false, 48, Unit::Minute));
    assert_eq!(shown(5, 5), (false, 0, Unit::Second));
    for distance in [
        0, 1, 59, 60, 61, 119, 3599, 3600, 7199, 86_399, 86_400, 31_535_999, 31_536_000,
    ] {
        for at in [distance, -distance] {
            let change = gap(0, at).changes_in;
            assert!(change >= 1, "{at}");
            assert_eq!(shown(0, at), shown(change - 1, at), "{at}");
            assert_ne!(shown(0, at), shown(change, at), "{at}");
        }
    }
}

// RG-126, RG-159 : les trois choix. Seules ces deux dates changent.
#[test]
fn a_lifetime_writes_both_dates() {
    let now = 1_000_000;
    for (lifetime, issued, expires) in [
        (Lifetime::OneHour, now, now + 3600),
        (Lifetime::OneDay, now, now + 86_400),
        (Lifetime::AlreadyExpired, now - 7200, now - 3600),
    ] {
        let write = |content| lifetime.write(content, now, &Cancel::default());
        let added = format!("{{\"nbf\":5,\"iat\":{issued},\"exp\":{expires}}}");
        assert_eq!(write("{\"nbf\":5}"), Ok(added));
        let replaced = format!("{{\"exp\":{expires},\"nbf\":5,\"iat\":{issued}}}");
        assert_eq!(write("{\"exp\":1,\"nbf\":5,\"iat\":2}"), Ok(replaced));
    }
}

// RG-75, RG-117 : la liste des pages se redessine au prochain changement d'état, et pas avant.
#[test]
fn the_next_change_of_a_period_is_known() {
    let period = Period {
        expires: Some(200),
        not_before: Some(100),
    };
    assert_eq!(period.changes_in(40), Some(60));
    assert_eq!(period.changes_in(100), Some(100));
    assert_eq!(period.changes_in(200), None);
}
