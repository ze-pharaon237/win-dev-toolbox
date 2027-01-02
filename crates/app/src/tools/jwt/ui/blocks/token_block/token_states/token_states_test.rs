use super::*;
use crate::tools::jwt::domain::signing::signature::Obstacle;

// RG-160 : la couleur de chaque état. « Non signé » est un état normal, sans alerte (RG-77).
#[test]
fn each_state_has_its_tone() {
    for (signature, tone) in [
        (Signature::Valid, Tone::Good),
        (Signature::NotVerified, Tone::Neutral),
        (Signature::Unsigned, Tone::Neutral),
        (Signature::ToSign, Tone::Warning),
        (Signature::Stale, Tone::Warning),
        (Signature::Impossible(Obstacle::Critical), Tone::Warning),
        (Signature::Invalid, Tone::Bad),
    ] {
        assert_eq!(signature_tone(signature), tone, "{signature:?}");
    }
    for (validity, tone) in [
        (Validity::Current { until: 1 }, Tone::Good),
        (Validity::NoExpiry, Tone::Neutral),
        (Validity::NotYet { from: 1 }, Tone::Warning),
        (Validity::Expired { since: 1 }, Tone::Bad),
    ] {
        assert_eq!(validity_tone(validity), tone, "{validity:?}");
    }
}
