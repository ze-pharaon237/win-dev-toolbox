//! La livraison 2 dans la page entière : créer un vault, le modifier, changer sa forme, et ne rien
//! perdre sans prévenir.

use super::*;

const CRLF: &str = include_str!("../test_vaults/crlf.txt");
const COPY: &str = "Copier : Chiffré";

impl Bench {
    /// Tape à la place de tout le texte d'un champ, sans attendre le calcul.
    fn type_over(&mut self, name: &str, text: &str) {
        self.select_all(name);
        if text.is_empty() {
            self.harness.key_press(Key::Backspace);
        } else {
            self.harness.event(Input::Text(text.to_owned()));
        }
        self.harness.step();
    }

    fn encrypted(&self) -> &str {
        self.tool().encrypted.text()
    }

    fn is_encrypted(&self) -> bool {
        self.has_state(egui_phosphor::regular::LOCK, "Chiffré")
    }

    /// Ce que donne le bouton « Copier » de « Chiffré », une fois le calcul fini.
    fn copy(&mut self) -> Vec<String> {
        self.ordinary_copies(|bench| {
            bench.click(COPY);
            bench.settle();
        })
    }

    /// RG-199 : l'avertissement à la fermeture.
    fn warns(&mut self) -> bool {
        let closing = self.harness.state_mut().closing(Language::French);
        closing.warning.is_some()
    }
}

/// Ce que lit quelqu'un qui colle ce vault dans une page vide.
fn read(vault: &str, password: &str) -> String {
    let mut bench = Bench::new();
    bench.paste("Chiffré", vault);
    bench.paste("Mot de passe", password);
    assert!(bench.shows("Déchiffré"), "{vault}");
    bench.clear().to_owned()
}

// F-39, RG-183, RG-185, RG-201 : un seul calcul après la pause, et rien sans mot de passe.
#[test]
fn a_text_and_a_password_give_a_vault() {
    let mut bench = Bench::new();
    bench.focus("Clair");
    bench.harness.event(Input::Text("valeur".to_owned()));
    bench.settle();
    assert!(bench.shows("Mot de passe manquant"));
    assert_eq!(bench.encrypted(), "");
    assert_eq!(bench.copy(), Vec::<String>::new());

    bench.focus("Mot de passe");
    let before = bench.runs.load(Ordering::Relaxed);
    for letter in ["f", "a", "u", "x"] {
        bench.harness.event(Input::Text(letter.to_owned()));
        bench.harness.step();
    }
    assert_eq!(bench.runs.load(Ordering::Relaxed), before);
    assert!(bench.shows("Saisie en cours…") && !bench.shows("Non à jour"));
    bench.settle();
    assert_eq!(bench.runs.load(Ordering::Relaxed), before + 1);
    assert!(bench.is_encrypted());
    assert!(
        bench
            .encrypted()
            .starts_with("!vault |\n          $ANSIBLE")
    );
    assert_eq!(read(bench.encrypted(), "faux"), "valeur");
    let shown = bench.encrypted().to_owned();
    assert_eq!(bench.copy(), [shown]);
}

// RG-183 : « Copier » pendant la pause attend le vault à jour, et ne copie qu'une fois.
#[test]
fn copying_during_the_pause_gives_the_new_vault() {
    let mut bench = Bench::new();
    bench.open();
    bench.type_over("Clair", "autre");
    assert_eq!(bench.encrypted(), FILE);
    let copies = bench.copy();
    assert_eq!(copies.len(), 1);
    assert_eq!(copies[0], bench.encrypted());
    assert_eq!(read(&copies[0], PASSWORD), "autre");
    // Une nouvelle saisie annule la copie demandée.
    bench.type_over("Clair", "encore");
    let copies = bench.ordinary_copies(|bench| {
        bench.harness.state_mut().copies_when_ready = true;
        bench.harness.event(Input::Text("x".to_owned()));
        bench.settle();
    });
    assert_eq!(copies, Vec::<String>::new());
}

// F-40, RG-184 : corriger, puis revenir au départ.
#[test]
fn changing_the_text_and_back_gives_the_original() {
    let mut bench = Bench::new();
    bench.open();
    bench.focus("Clair");
    bench.harness.key_press(Key::End);
    bench.harness.event(Input::Text("x".to_owned()));
    bench.settle();
    assert_ne!(bench.encrypted(), FILE);
    assert!(bench.is_encrypted());
    bench.harness.key_press(Key::Backspace);
    bench.settle();
    assert_eq!(bench.encrypted(), FILE);
    assert!(bench.shows("Déchiffré"));
}

// F-44, RG-186 : le vault suit le mot de passe. Vidé, plus rien ne se copie, même au clavier.
#[test]
fn the_vault_follows_a_new_password() {
    let mut bench = Bench::new();
    bench.open();
    bench.type_over("Mot de passe", "nouveau");
    bench.settle();
    assert!(bench.shows("Nouveau mot de passe"));
    assert_eq!(bench.clear(), FILE_TEXT);
    assert_eq!(read(bench.encrypted(), "nouveau"), FILE_TEXT);

    bench.type_over("Mot de passe", "");
    bench.settle();
    assert!(bench.shows("Mot de passe manquant"));
    assert_eq!(bench.clear(), FILE_TEXT);
    let copy_all = |bench: &mut Bench| {
        bench.ordinary_copies(|bench| {
            bench.click(COPY);
            bench.select_all("Chiffré");
            bench.harness.event(Input::Copy);
            bench.settle();
        })
    };
    assert_eq!(copy_all(&mut bench), Vec::<String>::new());

    bench.type_over("Mot de passe", PASSWORD);
    bench.settle();
    assert_eq!(bench.encrypted(), FILE);
    assert!(bench.shows("Déchiffré"));
    assert_eq!(copy_all(&mut bench), [FILE, FILE]);
}

// RG-188 : la mention, une ligne ajoutée, et la copie avec les fins de ligne du vault.
#[test]
fn windows_line_ends_are_kept() {
    let mut bench = Bench::new();
    bench.paste("Chiffré", CRLF);
    bench.paste("Mot de passe", PASSWORD);
    assert!(bench.shows("CRLF"));
    assert_eq!(bench.clear(), "un\ndeux\n");
    bench.focus("Clair");
    bench.harness.key_press(Key::End);
    bench.harness.key_press(Key::Enter);
    bench.harness.event(Input::Text("x".to_owned()));
    bench.settle();
    bench.click("Copier : Clair");
    bench.select_all("Clair");
    bench.harness.event(Input::Copy);
    bench.harness.run();
    let expected = "un\r\nx\r\ndeux\r\n";
    assert_eq!(*bench.secrets.borrow(), [expected, expected]);
    let vault = bench.encrypted().to_owned();
    bench.paste_over("Chiffré", &vault);
    assert!(bench.shows("CRLF") && bench.clear() == "un\nx\ndeux\n");
    bench.paste_over("Chiffré", FILE);
    assert!(!bench.shows("CRLF"));
}

// RG-189 : seulement pour une valeur YAML. Le retour à la ligne est gardé.
#[test]
fn a_final_line_break_is_noticed_in_a_value() {
    let message = "Le texte se termine par un retour à la ligne";
    let mut bench = Bench::new();
    bench.open();
    assert!(!bench.shows(message));
    bench.click(FILE_FORM);
    bench.settle();
    assert!(bench.shows(message));
    assert_eq!(read(bench.encrypted(), PASSWORD), FILE_TEXT);
    bench.paste_over("Clair", "valeur");
    assert!(!bench.shows(message));
}

// RG-190, RG-225 : un vault collé dans « Clair » n'est pas chiffré, et passe à gauche si je veux.
#[test]
fn a_vault_in_the_clear_text_can_be_moved() {
    let mut bench = Bench::new();
    bench.paste("Mot de passe", PASSWORD);
    bench.paste("Clair", NAMED);
    assert_eq!(bench.encrypted(), "");
    assert!(bench.shows("Ce texte est déjà un vault") && bench.shows("Non à jour"));
    assert_eq!(bench.copy(), Vec::<String>::new());
    bench.click("Déplacer dans « Chiffré »");
    bench.settle();
    assert_eq!(bench.encrypted(), NAMED);
    assert_eq!(bench.clear(), "valeur-fausse");
    assert!(bench.shows("Déchiffré") && !bench.shows("Ce texte est déjà un vault"));
}

// F-41, RG-191, RG-192, RG-224, RG-225 : la forme suit le vault collé, puis mes choix.
#[test]
fn the_form_and_the_name_can_change() {
    let mut bench = Bench::new();
    assert_eq!(bench.tool().form, Form::YamlValue);
    bench.open();
    assert_eq!(bench.tool().form, Form::File);
    bench.click(FILE_FORM);
    bench.settle();
    bench.paste("Nom", "db");
    assert!(bench.encrypted().starts_with("db: !vault |\n          $"));
    assert!(bench.shows("Déchiffré"));

    bench.type_over("Nom", "a b");
    bench.settle();
    assert!(bench.shows("Nom : lettres sans accent") && bench.shows("Non à jour"));
    assert_eq!(bench.copy(), Vec::<String>::new());
    bench.click(VALUE_FORM);
    bench.settle();
    assert_eq!(bench.encrypted(), FILE);
    assert!(!bench.shows("Nom : lettres sans accent") && bench.shows("Déchiffré"));

    let quoted = NAMED.replace("db_password", "\"a b\"");
    bench.paste_over("Chiffré", &quoted);
    assert_eq!(bench.tool().form, Form::YamlValue);
    assert_eq!(bench.tool().name.text(), "\"a b\"");
    assert!(!bench.shows("Nom : lettres sans accent"));
    assert_eq!(bench.copy(), [quoted]);
}

// F-42, RG-193, RG-194, RG-549 : l'étiquette se change dans « Chiffré », et reste quand le texte change.
#[test]
fn the_label_is_the_one_written_in_the_vault() {
    let mut bench = Bench::new();
    bench.open();
    assert!(!bench.shows("Vault ID"));
    let labelled = with_label(FILE, "prod");
    bench.paste_over("Chiffré", &labelled);
    assert!(bench.shows("Vault ID : prod"));
    assert_eq!(bench.copy(), [&*labelled]);
    bench.type_over("Clair", "autre");
    bench.settle();
    assert!(
        bench
            .encrypted()
            .starts_with("$ANSIBLE_VAULT;1.2;AES256;prod\n")
    );

    bench.paste_over("Chiffré", &with_label(FILE, "é"));
    assert!(bench.shows("Vault ID : lettres sans accent") && bench.shows("Non à jour"));
    assert_eq!(bench.copy(), Vec::<String>::new());
    bench.paste_over("Chiffré", FILE);
    assert!(!bench.shows("Vault ID"));
    // Un vault créé ici n'en a pas.
    bench.click("Effacer");
    bench.paste("Mot de passe", PASSWORD);
    bench.paste("Clair", "faux");
    assert!(bench.encrypted().contains("$ANSIBLE_VAULT;1.1;AES256\n"));
}

// RG-199 : prévenu seulement si un texte ou un mot de passe modifié n'est pas copié.
#[test]
fn closing_warns_about_an_uncopied_change() {
    let mut bench = Bench::new();
    assert!(!bench.warns());
    bench.paste("Mot de passe", PASSWORD);
    bench.paste("Chiffré", FILE);
    assert!(!bench.warns());
    // Pas encore calculé, déjà à perdre.
    bench.type_over("Clair", "autre");
    assert!(bench.warns());
    bench.settle();
    assert!(bench.warns());
    assert_eq!(bench.copy().len(), 1);
    assert!(!bench.warns());
    bench.type_over("Mot de passe", "nouveau");
    bench.settle();
    assert!(bench.warns());
    bench.select_all("Chiffré");
    bench.harness.event(Input::Copy);
    bench.harness.run();
    assert!(!bench.warns());
    // L'étiquette n'est ni le texte ni le mot de passe.
    let labelled = with_label(bench.encrypted(), "dev");
    bench.paste_over("Chiffré", &labelled);
    assert!(!bench.warns());

    bench.paste_over("Chiffré", FILE);
    assert!(bench.shows("Mot de passe incorrect") && !bench.warns());
    bench.click("Effacer");
    bench.paste("Clair", "sans mot de passe");
    assert!(bench.warns());
    bench.type_over("Clair", "");
    bench.settle();
    assert!(!bench.warns());
}

// RG-199 : un mot de passe modifié puis remis, sans rien copier.
#[test]
fn closing_does_not_warn_about_the_original() {
    let mut bench = Bench::new();
    bench.paste("Chiffré", BINARY);
    bench.paste("Mot de passe", PASSWORD);
    assert!(!bench.warns());
    bench.type_over("Mot de passe", "nouveau");
    bench.settle();
    assert!(bench.shows("Nouveau mot de passe") && bench.warns());
    bench.type_over("Mot de passe", PASSWORD);
    bench.settle();
    assert!(!bench.warns());
}

// RG-125, RG-203 : juste à la limite, puis un octet de trop. Un gros texte est verrouillé.
#[test]
fn a_clear_text_has_a_limit() {
    let mut bench = Bench::new();
    bench.paste("Mot de passe", PASSWORD);
    bench.paste("Clair", &"a".repeat(CLEAR_LIMIT + 1));
    assert!(bench.shows("La limite est de 1 Mo."));
    assert_eq!(bench.clear(), "");
    bench.paste("Clair", &"a".repeat(CLEAR_LIMIT));
    assert_eq!(bench.clear().len(), CLEAR_LIMIT);
    assert!(bench.is_encrypted() && !bench.shows("La limite est de 1 Mo."));
    assert!(bench.encrypted().len() > 4 * CLEAR_LIMIT);
    bench.focus("Clair");
    bench.harness.event(Input::Text("x".to_owned()));
    bench.settle();
    assert_eq!(bench.clear().len(), CLEAR_LIMIT);
}

// RG-146, RG-183 : un chiffrement annulé oublie la copie demandée, et « Réessayer » le refait.
#[test]
fn a_cancelled_encryption_copies_nothing() {
    let is_slow = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let slow = Arc::clone(&is_slow);
    let run = move |request, cancel: &Cancel| {
        while slow.load(Ordering::Relaxed) {
            cancel.check()?;
            thread::sleep(Duration::from_millis(1));
        }
        linked::run(request, cancel)
    };
    let mut bench = Bench::with(run, &AppFolder::new(None), Language::French);
    bench.open();
    is_slow.store(true, Ordering::Relaxed);
    let copies = bench.ordinary_copies(|bench| {
        bench.type_over("Clair", "autre");
        bench.click(COPY);
        thread::sleep(SLOW);
        bench.harness.run();
        bench.click("Annuler");
        bench.click(COPY);
        is_slow.store(false, Ordering::Relaxed);
        bench.click("Réessayer");
        bench.settle();
    });
    assert_eq!(copies, Vec::<String>::new());
    assert_eq!(bench.clear(), "autre");
    assert_eq!(read(bench.encrypted(), PASSWORD), "autre");
}

// RG-147, RG-197 : quitter l'outil pendant la pause ne perd pas la modification.
#[test]
fn leaving_the_tool_keeps_the_change() {
    let mut bench = Bench::new();
    bench.open();
    bench.type_over("Clair", "autre");
    let ctx = bench.harness.ctx.clone();
    bench.harness.state_mut().hidden(&ctx);
    bench.settle();
    assert_eq!(bench.clear(), "autre");
    assert_eq!(read(bench.encrypted(), PASSWORD), "autre");
}

// RG-138 : avec le plus de messages possible, les champs restent dans la plus petite fenêtre.
#[test]
fn every_message_leaves_room_for_the_fields() {
    for language in Language::ALL {
        let mut bench = Bench::with(linked::run, &AppFolder::new(None), language);
        let texts = Texts::of(language);
        bench.paste(&texts.password, &format!(" {PASSWORD}"));
        let vault = with_label(&NAMED.replace('|', ">"), "é");
        bench.paste(&texts.encrypted, &vault);
        bench.paste_over(&texts.clear_text, "valeur\n");
        bench.paste_over(&texts.value_name, "a b");
        for message in [
            &texts.outer_space,
            &texts.forbidden_label,
            &texts.forbidden_name,
            &texts.final_line_break,
        ] {
            assert!(bench.shows(message), "{message}");
        }
        let window = Rect::from_min_size(Pos2::ZERO, vec2(852.0, 508.0));
        let name = bench.area(&texts.value_name);
        assert!(window.contains_rect(name), "{name:?}");
        assert!(name.width() > 100.0, "{name:?}");
        // Un long vault défile : ce qui s'en voit s'arrête au message placé dessous.
        for (name, below) in [
            (&texts.encrypted, &texts.forbidden_name),
            (&texts.clear_text, &texts.final_line_break),
        ] {
            let area = bench.area(name);
            let below = bench.harness.get_by_label_contains(below).rect();
            assert!(window.contains_rect(below), "{name} {below:?}");
            assert!(
                below.top() - area.top() > 100.0,
                "{name} {area:?} {below:?}"
            );
            assert!(area.width() > 100.0, "{name} {area:?}");
        }
    }
}

// RG-621, RG-622 : les champs restent, et `Ctrl` + `Z` ne ramène rien. Les mots de passe aussi sont oubliés.
#[test]
fn clearing_the_undo_history_changes_no_text() {
    let mut bench = Bench::new();
    let bytes = |bench: &Bench| bench.tool().kept_data(Language::French)[0].bytes;
    assert_eq!(bytes(&bench), 0);
    bench.paste("Mot de passe", PASSWORD);
    bench.paste("Clair", "un");
    bench.paste_over("Clair", "deux");
    assert!(bytes(&bench) > 0);
    let key = crate::core::kept_data::UNDO_HISTORY;
    bench.harness.state_mut().forget(key);
    bench.settle();
    assert_eq!(bytes(&bench), 0);
    let harness = &mut bench.harness;
    harness.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    bench.settle();
    assert_eq!(bench.clear(), "deux");
    assert_eq!(bench.tool().password.text(), PASSWORD);
}
