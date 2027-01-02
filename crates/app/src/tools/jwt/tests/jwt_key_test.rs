//! Le bloc « Signature » avec une clé PEM (F-24, RG-84 à RG-88, RG-96, RG-112).

use super::*;
use crate::tools::jwt::domain::signing::{key::key_test as keys, signature::Signature};

const REMOVE: &str = "Retirer la clé";
const SIGN: &str = "Signer avec cette clé";

impl Bench {
    /// Une page dont le contenu est signé avec cet algorithme.
    fn with_algorithm(algorithm: &str) -> Self {
        let mut bench = Self::new();
        bench.paste("Contenu", "{\"a\":1}");
        bench.choose_algorithm(algorithm);
        bench
    }

    fn choose_algorithm(&mut self, algorithm: &str) {
        self.click("Algorithme");
        self.click(algorithm);
    }

    fn state(&self) -> Option<Signature> {
        self.tool().report.signature
    }
}

// RG-80 : tous les algorithmes se choisissent, et signent avec leur clé.
#[test]
fn every_algorithm_signs_from_the_list() {
    let mut bench = Bench::with_algorithm("none");
    for algorithm in Algorithm::ALL {
        let key = match algorithm.name() {
            "ES256" => keys::P256_SEC1,
            "ES384" => keys::P384,
            "ES512" => keys::P521,
            "EdDSA" => keys::ED25519,
            name if name.starts_with("HS") || name == "none" => continue,
            _ => keys::RSA,
        };
        bench.choose_algorithm(algorithm.name());
        bench.paste_over("Signature", key);
        assert_eq!(bench.state(), Some(Signature::Valid), "{algorithm:?}");
        assert!(bench.shows("Signature valide"));
        assert!(bench.tool().header.text().contains(algorithm.name()));
        // Relu comme un token collé, il est valide aussi.
        let token = bench.tool().token.text().to_owned();
        bench.paste_over("Token", &token);
        assert_eq!(bench.state(), Some(Signature::Valid), "{algorithm:?}");
    }
}

// RG-718 : avec une clé, résumée ou non, ou sans rien à saisir, rien ne dépasse dans la plus petite fenêtre.
#[test]
fn the_title_line_of_a_key_fits_in_the_smallest_window() {
    for (algorithm, key, first) in [
        ("RS256", "", "Afficher la clé"),
        ("RS256", keys::RSA, REMOVE),
        ("none", "", "Afficher le secret"),
    ] {
        let mut bench = Bench::with_algorithm(algorithm);
        if !key.is_empty() {
            bench.paste("Signature", key);
        }
        assert!(bench.harness.query_by_label("Base64").is_none());
        let place = |label: &str| bench.harness.get_by_label(label).rect();
        let title = [bench.title("Signature"), place("Algorithme")];
        let buttons = [
            place(first),
            place("Coller à la place du texte : Signature"),
            place("Copier : Signature"),
        ];
        for pair in title.windows(2).chain(buttons.windows(2)) {
            assert!(pair[0].right() <= pair[1].left() + 0.5, "{first} {pair:?}");
            let gap = pair[0].center().y - pair[1].center().y;
            assert!(gap.abs() <= 3.0, "{first} {pair:?}");
        }
        // Sur une seconde ligne, sous l'algorithme.
        assert!(title[1].bottom() <= buttons[0].top(), "{first}");
        for last in [title[1], buttons[2]] {
            assert!(last.right() <= 852.0, "{first} {last:?}");
        }
    }
}

// RG-86, RG-139, RG-149 : la clé reconnue laisse sa place à son résumé, se copie, se remplace et se
// retire.
#[test]
fn a_recognized_key_is_replaced_by_its_summary() {
    let mut bench = Bench::with_algorithm("RS256");
    assert!(bench.shows("À signer : clé privée manquante"));
    assert!(bench.shows("Coller une clé au format PEM"));
    bench.paste("Signature", keys::RSA);
    assert!(bench.shows("Clé privée RSA, 2048 bits"));
    assert!(!bench.shows("PRIVATE KEY") && !bench.shows("•"));
    assert!(bench.harness.query_by_label("Afficher la clé").is_none());
    let copied = bench.copy("Copier : Signature");
    assert_eq!(copied.as_deref(), Some(keys::RSA));

    // Coller par-dessus remplace toute la clé.
    bench.paste("Signature", keys::RSA_PUBLIC);
    assert_eq!(bench.tool().key.text(), keys::RSA_PUBLIC);
    assert!(bench.shows("Clé publique RSA, 2048 bits"));

    bench.click(REMOVE);
    assert!(bench.tool().key.text().is_empty());
    assert!(!bench.shows("Clé publique RSA"));
    assert!(bench.harness.query_by_label(REMOVE).is_none());
    // RG-111 : généré, il redevient « À signer ». La clé retirée ne revient pas avec Ctrl + Z.
    assert!(bench.shows("À signer : clé privée manquante"));
    bench.focus("Signature");
    bench
        .harness
        .key_press_modifiers(Modifiers::COMMAND, Key::Z);
    bench.settle();
    assert!(bench.tool().key.text().is_empty());
}

// RG-15, RG-85 à RG-88, RG-172, RG-173 : ce qui ne va pas est dit sans citer la clé, qui reste masquée.
#[test]
fn a_bad_key_is_explained() {
    let mut bench = Bench::with_algorithm("RS256");
    let secret_text = "-----BEGIN PRIVATE KEY-----\nrepere";
    for (key, message) in [
        (secret_text, "Cette clé est illisible."),
        ("-----BEGIN CERTIFICATE-----", "Ce texte est un certificat"),
        ("{\"kty\":\"RSA\"}", "Cette clé est au format JWK"),
        (
            "-----BEGIN ENCRYPTED PRIVATE KEY-----",
            "protégée par un mot de passe",
        ),
        (
            "-----BEGIN OPENSSH PRIVATE KEY-----",
            "Ce type de clé n'est pas pris en charge",
        ),
    ] {
        bench.paste_over("Signature", key);
        assert!(bench.shows(message), "{message}");
        assert!(bench.shows("Vérification impossible"), "{message}");
        assert!(!bench.shows(key), "{message}");
        // RG-138 : le champ reste visible.
        assert!(bench.visible_height("Signature") >= 14.0, "{message}");
    }
    bench.paste_over("Signature", secret_text);
    assert!(!bench.shows("repere"));
    bench.click("Afficher la clé");
    assert!(bench.shows("repere"));
    bench.click("Masquer la clé");

    // Lisible, mais pas la bonne : le résumé et la raison.
    bench.paste_over("Signature", keys::P256);
    assert!(bench.shows("Clé privée EC P-256"));
    assert!(bench.shows("RS256 nécessite une clé RSA. Celle-ci est une clé EC P-256."));
    bench.choose_algorithm("ES256");
    assert_eq!(bench.state(), Some(Signature::Valid));
    assert!(!bench.shows("nécessite une clé"));

    // RG-87 : un avertissement, sans bloquer.
    bench.choose_algorithm("RS256");
    bench.paste("Signature", keys::RSA_1024);
    assert!(bench.shows("Clé RSA courte : 1024 bits."));
    assert_eq!(bench.state(), Some(Signature::Valid));
    bench.choose_algorithm("PS512");
    assert!(bench.shows("trop courte pour une signature PS512"));
}

// RG-96, RG-106, RG-107 : une clé publique vérifie un token collé. Modifié, il lui faut la clé privée.
#[test]
fn a_public_key_asks_for_the_private_one() {
    let mut bench = Bench::with_algorithm("ES256");
    bench.paste("Signature", keys::P256);
    let token = bench.tool().token.text().to_owned();

    let mut bench = Bench::new();
    bench.paste("Token", &token);
    assert!(bench.shows("Signature non vérifiée"));
    bench.paste("Signature", keys::P256_PUBLIC);
    assert!(bench.shows("Signature valide"));
    assert!(!bench.shows("la clé privée est nécessaire"));
    assert_eq!(bench.tool().token.text(), token);

    bench.paste_over("Contenu", "{\"a\":2}");
    assert!(bench.shows("Signature périmée"));
    assert!(bench.shows("la clé privée est nécessaire"));
    assert!(bench.harness.query_by_label(SIGN).is_none());
    // RG-105 : la clé privée le signe aussitôt.
    bench.paste("Signature", keys::P256);
    assert!(bench.shows("Signature valide"));
}

// RG-107 : sur un token collé et mal signé, « Signer » n'est proposé qu'avec une clé privée.
#[test]
fn a_pasted_token_is_signed_on_request() {
    let token = fake(r#"{"alg":"EdDSA"}"#, "{\"a\":1}");
    let mut bench = Bench::new();
    bench.paste("Token", &token);
    bench.paste("Signature", keys::ED25519_PUBLIC);
    assert!(bench.shows("Signature invalide"));
    assert!(bench.harness.query_by_label(SIGN).is_none());
    bench.paste("Signature", keys::ED25519);
    assert!(bench.shows("Signature invalide"));
    assert_eq!(bench.tool().token.text(), token);
    bench.click(SIGN);
    assert!(bench.shows("Signature valide"));
}

// RG-112 : le secret et la clé ont chacun leur place.
#[test]
fn the_secret_and_the_key_do_not_mix() {
    let mut bench = Bench::with_algorithm("HS256");
    bench.paste("Signature", "secret");
    let with_secret = bench.tool().token.text().to_owned();
    bench.choose_algorithm("RS256");
    assert!(bench.tool().key.text().is_empty());
    bench.paste("Signature", keys::RSA);
    let with_key = bench.tool().token.text().to_owned();
    for (algorithm, expected) in [
        ("none", None),
        ("HS256", Some(&with_secret)),
        ("none", None),
        ("RS256", Some(&with_key)),
        ("HS256", Some(&with_secret)),
    ] {
        bench.choose_algorithm(algorithm);
        assert_eq!(bench.tool().secret.text(), "secret");
        assert_eq!(bench.tool().key.text(), keys::RSA);
        if let Some(expected) = expected {
            assert_eq!(bench.tool().token.text(), expected, "{algorithm}");
        }
    }
    // RG-98 : les deux partent avec la page.
    bench.click("Effacer la page");
    let tool = bench.tool();
    assert!(tool.secret.text().is_empty() && tool.key.text().is_empty());
}

// RG-122, RG-123, RG-140 : la clé revient avec sa page, ou n'est jamais écrite.
#[test]
fn a_key_is_kept_only_if_i_agree() {
    // Un morceau qui tient sur une ligne : dans le fichier, les retours à la ligne sont codés.
    let extract = keys::RSA.lines().nth(5).expect("a line");
    for keeps_secrets in [true, false] {
        let folder = TestFolder::new();
        let mut bench = Bench::in_folder(&folder);
        let settings = &mut bench.harness.state_mut().settings;
        settings.keep_secrets = keeps_secrets;
        settings.on_close = OnClose::Keep;
        bench.paste("Contenu", "{\"a\":1}");
        bench.choose_algorithm("PS256");
        bench.paste("Signature", keys::RSA);
        let token = bench.tool().token.text().to_owned();
        assert_eq!(bench.closing().warning.is_some(), !keeps_secrets);
        assert!(bench.close(None));
        assert_eq!(pages::is_on_disk(&folder, extract), keeps_secrets);

        let mut bench = Bench::in_folder(&folder);
        bench.settle();
        // RG-171 : une signature `PS…` change à chaque fois, mais rouvrir la page ne signe pas de nouveau.
        assert_eq!(bench.tool().token.text(), token);
        assert_eq!(bench.tool().algorithm, Named::Known(Algorithm::Ps256));
        let (key, state) = if keeps_secrets {
            (keys::RSA, Signature::Valid)
        } else {
            ("", Signature::NotVerified)
        };
        assert_eq!(bench.tool().key.text(), key);
        assert_eq!(bench.state(), Some(state));
    }
}

// RG-170 : à la taille minimale, les quatorze choix sont dans la fenêtre, sans se recouvrir.
#[test]
fn the_whole_list_of_algorithms_is_visible() {
    let mut bench = Bench::new();
    bench.click("Algorithme");
    let mut places: Vec<Rect> = Vec::new();
    for algorithm in Algorithm::ALL {
        let mut found = bench.harness.query_all_by_label(algorithm.name());
        let place = found.next_back().expect("a choice").rect();
        let window = Rect::from_min_size(Pos2::ZERO, vec2(852.0, 508.0));
        assert!(window.contains_rect(place), "{algorithm:?} {place:?}");
        assert!(places.iter().all(|other| !other.intersects(place)));
        places.push(place);
    }
}
