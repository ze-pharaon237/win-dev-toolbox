//! La page entière, quand ses éléments se suivent : génération, signature, délai et raccourcis.

use super::*;
use crate::tools::jwt::domain::signing::signature::Signature;

/// Assez long pour `HS256` (RG-87).
const SECRET: &str = "un-faux-secret-de-32-octets-mini";

impl Bench {
    /// Tape à la place de tout le texte d'un champ, sans attendre le calcul.
    fn type_over(&mut self, name: &str, text: &str) {
        self.focus(name);
        self.harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
        self.harness.run();
        self.harness.event(Input::Text(text.to_owned()));
        self.harness.step();
    }

    /// Choisit une ligne d'une liste ou d'un menu.
    fn pick(&mut self, list: &str, item: &str) {
        self.click(list);
        self.click(item);
    }

    fn signature(&self) -> Option<Signature> {
        self.tool().report.signature
    }

    fn token(&self) -> String {
        self.tool().token.text().to_owned()
    }

    /// La couleur d'un texte dessiné.
    pub(super) fn color_of(&self, part: &str) -> egui::Color32 {
        let shapes = &self.harness.output().shapes;
        let found = shapes.iter().find_map(|clipped| match &clipped.shape {
            Shape::Text(text) if text.galley.text().contains(part) => {
                Some(text.galley.job.sections[0].format.color)
            }
            _ => None,
        });
        found.expect("painted text")
    }
}

/// Un token vraiment signé avec `SECRET`.
fn signed_token(content: &str) -> String {
    let mut bench = Bench::new();
    bench.paste("Contenu", content);
    bench.paste("Signature", SECRET);
    assert_eq!(bench.signature(), Some(Signature::Valid));
    bench.token()
}

// RG-110, RG-111 : un contenu suffit. Le token est complet dès que le secret est là.
#[test]
fn a_token_is_generated_from_a_json() {
    let mut bench = Bench::new();
    bench.paste("Contenu", "{\"sub\":\"test\"}");
    assert!(bench.tool().header.text().contains("\"alg\": \"HS256\""));
    assert!(bench.shows("À signer : secret manquant"));
    assert!(bench.token().ends_with('.'));
    bench.paste("Signature", &format!("{SECRET}\r\n"));
    assert!(bench.shows("Signature valide"));
    assert!(!bench.token().ends_with('.'));
    // RG-83 : le retour à la ligne ne compte pas.
    assert_eq!(bench.token(), signed_token("{\"sub\":\"test\"}"));
}

// RG-110, RG-158 : l'en-tête seul crée un contenu vide, qu'un collage remplace, une seule fois.
#[test]
fn an_empty_content_is_replaced_by_a_paste() {
    let mut bench = Bench::new();
    bench.paste("En-tête", "{\"alg\":\"none\"}");
    assert_eq!(bench.tool().content.text(), "{}");
    assert!(bench.shows("Non signé"));
    bench.paste("Contenu", "{\"a\":1}");
    assert_eq!(bench.tool().content.text(), "{\n  \"a\": 1\n}");
    // Un `{}` que j'ai écrit moi-même reste à sa place.
    bench.paste_over("Contenu", "{}");
    bench
        .harness
        .key_press_modifiers(Modifiers::COMMAND | Modifiers::CTRL, Key::End);
    bench.harness.event(Input::Paste(" ".to_owned()));
    bench.settle();
    assert_eq!(bench.tool().content.text().trim_end(), "{}");
}

// RG-129 : cent caractères, un seul calcul. L'état est grisé en attendant (RG-79).
#[test]
fn typing_waits_for_a_pause() {
    let count = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&count);
    let worker = Worker::new(move |request, cancel: &Cancel| {
        counter.fetch_add(1, Ordering::SeqCst);
        analysis::run(request, cancel)
    });
    let mut bench = Bench::with(worker, &AppFolder::new(None));
    bench.paste("Token", &token_with("{\"a\":\"\"}"));
    bench.focus("Contenu");
    bench.settle();
    let state_color = |bench: &Bench| {
        let shapes = &bench.harness.output().shapes;
        shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                Shape::Text(text) if text.galley.text().contains("Signature non vérifiée") => {
                    Some(text.galley.job.sections[0].format.color)
                }
                _ => None,
            })
            .expect("the signature state")
    };
    let normal = state_color(&bench);
    count.store(0, Ordering::SeqCst);
    let before = bench.token();
    // Entre les guillemets de `"a": ""`.
    bench
        .harness
        .key_press_modifiers(Modifiers::COMMAND | Modifiers::CTRL, Key::End);
    for _ in 0..3 {
        bench.harness.key_press(Key::ArrowLeft);
    }
    bench.harness.run();
    for _ in 0..100 {
        bench.harness.event(Input::Text("x".to_owned()));
        bench.harness.step();
    }
    assert_eq!(count.load(Ordering::SeqCst), 0);
    assert_eq!(bench.token(), before);
    assert_ne!(state_color(&bench), normal);
    bench.settle();
    assert_eq!(count.load(Ordering::SeqCst), 1);
    assert_ne!(bench.token(), before);
    assert!(bench.tool().content.text().contains(&"x".repeat(100)));
}

// RG-129 : copier, changer de champ ou d'outil n'attendent pas.
#[test]
fn copying_while_typing_gives_the_new_token() {
    let mut bench = Bench::new();
    bench.paste("Contenu", "{\"a\":1}");
    bench.paste("Signature", SECRET);
    for (name, prefix) in [
        ("Copier : Token", ""),
        ("Copier avec le préfixe « Bearer »", "Bearer "),
    ] {
        let content = format!("{{\"a\":\"{name}\"}}");
        bench.type_over("Contenu", &content);
        assert!(bench.tool().due.is_some());
        let mut copied = bench.copy(name);
        for _ in 0..1000 {
            if copied.is_some() {
                break;
            }
            thread::sleep(Duration::from_millis(1));
            bench.harness.step();
            copied = bench
                .harness
                .output()
                .platform_output
                .commands
                .iter()
                .find_map(|command| match command {
                    OutputCommand::CopyText(text) => Some(text.clone()),
                    _ => None,
                });
        }
        assert_eq!(copied, Some(format!("{prefix}{}", signed_token(&content))));
    }

    bench.type_over("Contenu", "{\"a\":2}");
    bench.focus("En-tête");
    assert!(bench.tool().due.is_none());
    bench.settle();
    assert_eq!(bench.token(), signed_token("{\"a\":2}"));

    bench.type_over("Contenu", "{\"a\":3}");
    bench.leave();
    assert!(!bench.tool().is_waiting());
    bench.settle();
    assert_eq!(bench.token(), signed_token("{\"a\":3}"));
}

// RG-93 : une copie demandée pendant la frappe d'un JSON incorrect ne donne rien.
#[test]
fn copying_an_invalid_json_gives_nothing() {
    let mut bench = Bench::new();
    bench.paste("Contenu", "{\"a\":1}");
    bench.type_over("Contenu", "{\"a\":");
    let mut copied = bench.copy("Copier : Token");
    while bench.tool().is_waiting() {
        bench.harness.step();
        let commands = &bench.harness.output().platform_output.commands;
        copied = copied.or(commands.iter().find_map(|command| match command {
            OutputCommand::CopyText(text) => Some(text.clone()),
            _ => None,
        }));
    }
    assert_eq!(copied, None);
    assert!(bench.shows("Token non à jour"));
}

// RG-89, RG-104, RG-168 : chaque élément suit les autres, et l'original revient à l'octet près.
#[test]
fn elements_follow_each_other_and_the_original_comes_back() {
    let mut bench = Bench::new();
    let pasted = format!("Bearer {}\n", token_with("{ \"a\":1 }"));
    bench.paste("Token", &pasted);
    assert!(!bench.tool().can_restore_original());

    bench.paste_over("Contenu", "{\"a\":2}");
    assert!(bench.shows("Signature périmée"));
    let after_content = bench.token();
    assert_ne!(after_content, pasted);
    bench.paste_over("En-tête", "{\"alg\":\"HS384\"}");
    assert_ne!(bench.token(), after_content);
    bench.pick("Algorithme", "HS512");
    assert!(bench.tool().header.text().contains("HS512"));

    // Modifié à la main, le token est relu.
    let other = token_with("{\"b\":3}");
    let (start, _) = other.rsplit_once('.').expect("three parts");
    bench.type_over("Token", &format!("{start}.eHg"));
    bench.settle();
    assert_eq!(bench.tool().content.text(), "{\n  \"b\": 3\n}");

    assert_eq!(bench.tool().original.as_deref(), Some(pasted.as_str()));
    bench.click("Original : revenir au token collé, sans les modifications");
    assert_eq!(bench.token(), pasted);
    assert_eq!(bench.tool().content.text(), "{\n  \"a\": 1\n}");
    assert!(bench.shows("Signature non vérifiée"));
    assert!(!bench.tool().can_restore_original());

    // RG-118 : un autre token collé à la place devient l'original.
    bench.paste_over("Token", &other);
    assert_eq!(bench.tool().original.as_deref(), Some(other.as_str()));
}

// RG-107, RG-108 : la clé vérifie, et ne signe que si je le demande. Une signature abîmée le reste.
#[test]
fn a_key_only_signs_a_pasted_token_when_asked() {
    let mut bench = Bench::new();
    let token = token_with("{\"a\":1}");
    bench.paste("Token", &token);
    bench.paste("Signature", SECRET);
    assert!(bench.shows("Signature invalide"));
    assert_eq!(bench.token(), token);
    bench.click("Signer avec cette clé");
    assert!(bench.shows("Signature valide"));
    assert_eq!(bench.token(), signed_token("{\"a\":1}"));
    assert!(
        bench
            .harness
            .query_by_label("Signer avec cette clé")
            .is_none()
    );

    // RG-105 : signé ici, il suit le secret.
    bench.paste_over("Signature", "autre");
    assert_eq!(bench.signature(), Some(Signature::Valid));
    assert_ne!(bench.token(), signed_token("{\"a\":1}"));

    let mut damaged = bench.token();
    damaged.truncate(damaged.len() - 4);
    damaged += "AAAA";
    bench.type_over("Token", &damaged);
    bench.settle();
    assert_eq!(bench.token(), damaged);
    assert_eq!(bench.signature(), Some(Signature::Invalid));
    bench.paste_over("Signature", SECRET);
    assert_eq!(bench.token(), damaged);
}

// RG-449 : dans la liste ouverte, « R » va au premier `RS`, puis au suivant.
#[test]
fn a_letter_finds_an_algorithm() {
    let mut bench = Bench::new();
    bench.paste("Contenu", "{}");
    bench.click("Algorithme");
    for key in [Key::R, Key::R, Key::Enter] {
        bench.harness.key_press(key);
        bench.settle();
    }
    assert_eq!(bench.tool().algorithm, Named::Known(Algorithm::Rs384));
}

// RG-90, RG-91, RG-112 : la liste et `alg` se suivent, et le secret survit à `none`.
#[test]
fn the_list_and_the_header_agree() {
    let mut bench = Bench::new();
    bench.paste("Contenu", "{}");
    bench.paste("Signature", SECRET);
    let token = bench.token();
    bench.pick("Algorithme", "none");
    assert!(bench.shows("Non signé"));
    assert!(bench.token().ends_with('.'));
    assert!(bench.shows("aucun secret n'est demandé"));
    // RG-498 : grisés, jamais cachés.
    for name in [
        "Copier : Signature",
        "Coller à la place du texte : Signature",
        "Afficher le secret",
    ] {
        let button = bench.harness.get_by_label(name);
        assert!(button.accesskit_node().is_disabled(), "{name}");
    }
    bench.pick("Algorithme", "HS256");
    assert_eq!(bench.tool().secret.text(), SECRET);
    assert_eq!(bench.token(), token);

    bench.paste_over("En-tête", "{\"alg\":\"HS384\"}");
    assert_eq!(bench.tool().algorithm, Named::Known(Algorithm::Hs384));
    bench.paste_over("En-tête", "{\"alg\":\"ES256K\"}");
    assert_eq!(bench.tool().algorithm, Named::Unsupported);
    assert!(bench.shows("Algorithme non pris en charge"));
    bench.paste_over("En-tête", "{}");
    assert!(bench.shows("L'en-tête n'indique pas d'algorithme"));
    // Un en-tête incorrect ne change pas la liste, qui ne peut rien y écrire.
    bench.pick("Algorithme", "HS512");
    bench.paste_over("En-tête", "{\"alg\"");
    assert_eq!(bench.tool().algorithm, Named::Known(Algorithm::Hs512));
    bench.click("Algorithme");
    assert!(bench.harness.query_by_label("HS384").is_none());
}

// RG-90 : choisi dans une page vide, l'algorithme attend le JSON.
#[test]
fn an_algorithm_can_be_chosen_first() {
    let mut bench = Bench::new();
    bench.pick("Algorithme", "HS512");
    assert!(bench.tool().is_empty());
    bench.paste("Contenu", "{\"a\":1}");
    assert!(bench.tool().header.text().contains("HS512"));
    // Un en-tête collé garde le sien.
    let mut bench = Bench::new();
    bench.pick("Algorithme", "HS512");
    bench.paste("En-tête", "{\"alg\":\"HS384\"}");
    assert!(bench.tool().header.text().contains("HS384"));
}

// RG-78 : expiré et bien signé, les deux se lisent.
#[test]
fn an_expired_token_can_have_a_valid_signature() {
    let mut bench = Bench::new();
    let content = format!("{{\"exp\":{}}}", EXPIRY - 7200);
    bench.paste("Token", &signed_token(&content));
    bench.paste("Signature", SECRET);
    assert!(bench.shows("Signature valide"));
    assert!(bench.shows("Expiré, il y a 1 h"));
    // RG-160 : chacun a sa couleur.
    let visuals = bench.harness.ctx.global_style().visuals.clone();
    assert_eq!(bench.color_of("Signature valide"), theme::success(&visuals));
    assert_eq!(bench.color_of("Expiré, il y a 1 h"), visuals.error_fg_color);
}

// RG-79, RG-160 : pendant la frappe, l'état de la signature est grisé.
#[test]
fn the_signature_badge_is_gray_while_typing() {
    let mut bench = Bench::new();
    bench.paste("Token", &signed_token("{\"a\":1}"));
    bench.paste("Signature", SECRET);
    let visuals = bench.harness.ctx.global_style().visuals.clone();
    bench.type_over("Contenu", "{\"a\":2}");
    // La pastille est dessinée avant le champ : elle suit à l'image d'après, demandée aussitôt.
    assert_eq!(bench.next_image(), Duration::ZERO);
    bench.harness.step();
    assert!(bench.tool().is_waiting());
    assert_eq!(
        bench.color_of("Signature valide"),
        visuals.weak_text_color()
    );
    bench.settle();
    assert_eq!(bench.color_of("Signature valide"), theme::success(&visuals));
}

// RG-86, RG-139, RG-149 : masqué partout, visible à la demande, et toujours copiable.
#[test]
fn a_secret_is_hidden_until_i_ask() {
    let mut bench = Bench::new();
    bench.paste("Signature", SECRET);
    assert!(!bench.shows(SECRET));
    assert_eq!(bench.copy("Copier : Signature").as_deref(), Some(SECRET));
    bench.click("Afficher le secret");
    let rows = bench.harness.rows_of(SECRET);
    let rows: Vec<_> = rows.iter().map(|row| row.text()).collect();
    assert_eq!(rows.concat(), SECRET);
    bench.click("Masquer le secret");
    assert!(!bench.shows(SECRET));

    // Un secret énorme passe en lecture seule : il reste masqué.
    let huge = "secret-repere ".repeat(20_000);
    bench.paste_over("Signature", &huge);
    assert!(bench.tool().secret.is_locked());
    assert!(!bench.shows("repere"));
}

// RG-81, RG-83, RG-87 : ce qui ne va pas dans un secret est dit, sans le citer (RG-15).
#[test]
fn a_bad_secret_is_explained() {
    let mut bench = Bench::new();
    bench.paste("Contenu", "{}");
    bench.paste("Signature", " court");
    assert!(bench.shows("Secret court : 6 octets."));
    assert!(bench.shows("La norme exige 32 octets"));
    assert!(bench.shows("L'espace au début ou à la fin est conservé"));
    // RG-87 : c'est un avertissement, le token est signé.
    assert!(bench.shows("Signature valide"));

    bench.paste_over("Signature", "pas du base64 !");
    bench.click("Base64");
    assert!(bench.shows("Ce secret n'est pas du Base64"));
    assert!(bench.shows("Vérification impossible"));
    bench.click("Texte");
    assert!(bench.shows("Signature valide"));

    bench.paste_over("Signature", "-----BEGIN PUBLIC KEY-----\nZmF1c3Nl");
    assert!(bench.shows("Ce texte est une clé ou un certificat"));
    assert!(bench.shows("Vérification impossible"));
}

// RG-126, RG-159 : les trois choix, à partir d'une page vide puis d'un contenu.
#[test]
fn dates_are_written_in_one_click() {
    let mut bench = Bench::new();
    let now = bench.now.get();
    let menu = "Dates : écrire iat et exp";
    for (choice, issued, expires) in [
        ("Expire dans 1 h", now, now + 3600),
        ("Expire dans 24 h", now, now + 86_400),
        ("Déjà expiré", now - 7200, now - 3600),
    ] {
        bench.pick(menu, choice);
        let expected = format!("{{\n  \"iat\": {issued},\n  \"exp\": {expires}\n}}");
        assert_eq!(bench.tool().content.text(), expected);
    }
    assert!(bench.shows("Expiré, il y a 1 h"));
    // RG-95 : signer ou changer d'algorithme n'y touche pas.
    let content = bench.tool().content.text().to_owned();
    bench.now.set(now + 100);
    bench.paste("Signature", SECRET);
    bench.pick("Algorithme", "HS384");
    assert_eq!(bench.tool().content.text(), content);
}

// RG-127 : « Bearer » n'est jamais écrit deux fois.
#[test]
fn bearer_is_added_once() {
    let mut bench = Bench::new();
    let token = token_with("{}");
    for pasted in [token.clone(), format!("bearer {token}")] {
        bench.paste_over("Token", &pasted);
        let copied = bench.copy("Copier avec le préfixe « Bearer »");
        assert_eq!(copied, Some(format!("Bearer {token}")));
    }
}

// RG-98 : le secret, l'original et l'algorithme partent aussi.
#[test]
fn clearing_the_page_forgets_the_secret() {
    let mut bench = Bench::new();
    bench.paste("Signature", SECRET);
    bench.paste("Token", &token_with("{}"));
    bench.pick("Algorithme", "HS512");
    bench.click("Base64");
    bench.click("Effacer la page");
    let tool = bench.tool();
    assert!(tool.is_empty() && tool.secret.text().is_empty());
    assert_eq!((tool.original.as_ref(), tool.base.as_str()), (None, ""));
    assert_eq!(tool.algorithm, Named::Known(Algorithm::Hs256));
    assert_eq!(tool.encoding, Encoding::Text);
    bench.focus("Signature");
    bench
        .harness
        .key_press_modifiers(Modifiers::COMMAND, Key::Z);
    bench.settle();
    assert!(bench.tool().secret.text().is_empty());
}

// RG-138, RG-497, RG-498 : à la taille minimale, colonnes au plus étroit, chaque titre est entier et ses
// boutons tiennent à côté, dans les deux langues.
#[test]
fn every_title_has_room_for_its_buttons() {
    for language in Language::ALL {
        let texts = Texts::of(language);
        let worker = Worker::new(analysis::run);
        let mut bench = Bench::in_language(worker, &AppFolder::new(None), language);
        let paste = |block: &str| format!("{} : {block}", texts.fields().replace);
        // Le premier bouton de chaque bloc : c'est lui qui toucherait le titre.
        let first_buttons = [
            (&texts.token, texts.original.clone()),
            (&texts.signature, texts.algorithm.clone()),
            (&texts.header, paste(&texts.header)),
            (&texts.content, texts.dates.clone()),
        ];
        for target in [0.0, 850.0] {
            let x = (bench.area(&texts.token).right() + bench.area(&texts.content).left()) / 2.0;
            bench.harness.drag_at(egui::pos2(x, 200.0));
            bench.harness.run();
            for x in [x - 20.0, target] {
                bench.harness.hover_at(egui::pos2(x, 200.0));
                bench.harness.run();
            }
            bench.harness.drop_at(egui::pos2(target, 200.0));
            bench.harness.run();
            for (block, first) in &first_buttons {
                let shapes = &bench.harness.output().shapes;
                let title = shapes.iter().find_map(|clipped| match &clipped.shape {
                    Shape::Text(text) if text.galley.text() == *block => Some(text),
                    _ => None,
                });
                let title = title.expect("a title");
                assert!(!title.galley.elided, "{block}");
                let title = title.visual_bounding_rect();
                let button = bench.harness.get_by_label(first).rect();
                assert!(title.right() <= button.left(), "{title:?} {button:?}");
            }
        }
    }
}

// RG-138, RG-718 : à la taille minimale, le plus long message laisse voir le secret, sous ses deux choix.
#[test]
fn a_long_message_leaves_room_for_the_secret() {
    let mut bench = Bench::new();
    bench.paste("Token", &token_with("{}"));
    bench.paste("Signature", "-----BEGIN PUBLIC KEY-----");
    let field = bench.area("Signature");
    let choice = bench.harness.get_by_label("Base64").rect();
    assert!(field.height() >= 14.0, "{field:?}");
    assert!(choice.bottom() <= field.top(), "{field:?} {choice:?}");
    assert!(field.bottom() < 508.0, "{field:?}");

    // Deux avertissements et « Signer » à la fois.
    bench.paste_over("Signature", " court");
    let field = bench.area("Signature");
    let choice = bench.harness.get_by_label("Base64").rect();
    assert!(field.height() >= 14.0, "{field:?}");
    assert!(choice.bottom() <= field.top(), "{field:?} {choice:?}");
    bench.click("Signer avec cette clé");
    assert_eq!(bench.signature(), Some(Signature::Valid));
}
