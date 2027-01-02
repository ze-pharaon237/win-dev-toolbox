//! La livraison 3 dans la page entière : toutes les valeurs d'un YAML (F-45).

use egui_phosphor::regular as icons;

use super::*;
use crate::tools::ansible_vault::domain::{
    settings::View,
    yaml::value_list::value_list_test::{file, value},
};

const OTHER: &str = "autre-faux";
const COPY: &str = "Copier : Chiffré";

impl Bench {
    /// Le fichier de trois valeurs, ouvert.
    fn open_list(&mut self) {
        self.paste("Mot de passe", PASSWORD);
        self.paste("Chiffré", &file());
        assert_eq!(self.list().opened_count(), 3);
    }

    fn list(&self) -> &List {
        self.tool().list.as_ref().expect("a list")
    }

    fn type_in(&mut self, name: &str, text: &str) {
        self.select_all(name);
        self.harness.event(Input::Text(text.to_owned()));
        self.harness.step();
    }
}

// F-45, RG-204, RG-206, RG-228 : un mot de passe saisi avant, et toutes les valeurs sont là.
#[test]
fn a_whole_file_becomes_a_list() {
    let mut bench = Bench::new();
    let text = file();
    bench.paste("Chiffré", &text);
    assert!(bench.shows("Mot de passe manquant · 0 valeur déchiffrée sur 3"));
    assert!(bench.shows("jeton") && bench.shows("(sans nom)"));
    bench.paste("Mot de passe", PASSWORD);
    assert!(bench.has_state(icons::LOCK_OPEN, "3 valeurs déchiffrées sur 3"));
    for shown in ["mot", "valeur-fausse", "deux mots", "(vide)"] {
        assert!(bench.shows(shown), "{shown}");
    }
    assert!(!bench.shows("Vault ID") && !bench.shows("Nom"));
    // RG-720
    let form = bench.harness.get_by_label(FILE_FORM);
    assert!(form.accesskit_node().is_disabled());
    assert!(bench.encrypted_text() == text);

    // Un vault seul : la page d'avant revient, avec le mot de passe.
    bench.paste_over("Chiffré", NAMED);
    assert!(bench.tool().list.is_none() && bench.shows("Nom"));
    assert_eq!(bench.clear(), "valeur-fausse");
}

impl Bench {
    /// RG-737 : « YAML » de « Clair ». Celui de « Chiffré » est grisé.
    fn show_yaml(&mut self) {
        let at = {
            let mut choices = self.harness.get_all_by_label("YAML");
            let choice = choices.find(|choice| !choice.accesskit_node().is_disabled());
            choice.expect("the YAML view").rect().center()
        };
        self.click_at(at);
    }

    fn encrypted_text(&self) -> &str {
        self.tool().encrypted.text()
    }
}

// RG-201, RG-206 : vert si tout est ouvert, orange s'il manque une valeur, rouge si rien ne s'ouvre.
#[test]
fn the_state_has_the_color_of_the_total() {
    fn color_of(shape: &Shape, part: &str) -> Option<eframe::egui::Color32> {
        match shape {
            Shape::Text(text) if text.galley.text().contains(part) => Some(text.fallback_color),
            Shape::Vec(shapes) => shapes.iter().find_map(|shape| color_of(shape, part)),
            _ => None,
        }
    }
    let mut bench = Bench::new();
    let text = value("a: ", "", "un", PASSWORD) + &value("b: ", "", "deux", OTHER);
    let whole = value("a: ", "", "un", PASSWORD).repeat(2);
    bench.paste("Clair", "x");
    let visuals = bench.harness.ctx.global_style().visuals.clone();
    for (text, password, state, color) in [
        (
            &text,
            PASSWORD,
            "1 valeur déchiffrée sur 2",
            visuals.warn_fg_color,
        ),
        (
            &text,
            "faux",
            "0 valeur déchiffrée sur 2",
            visuals.error_fg_color,
        ),
        (
            &whole,
            PASSWORD,
            "2 valeurs déchiffrées sur 2",
            theme::success(&visuals),
        ),
    ] {
        bench.click("Effacer");
        bench.paste("Mot de passe", password);
        bench.paste("Chiffré", text);
        let shapes = &bench.harness.output().shapes;
        let found = shapes
            .iter()
            .find_map(|shape| color_of(&shape.shape, state));
        assert_eq!(found, Some(color), "{state}");
    }
}

// RG-207, RG-226 : une valeur s'ouvre sous la liste. La modifier ne change que son bloc.
#[test]
fn a_value_is_edited_under_the_list() {
    let mut bench = Bench::new();
    bench.open_list();
    let line = bench.list().document.entries[1].line;
    let field = format!("jeton, ligne {line}");
    bench.open_value("jeton");
    assert_eq!(bench.clear(), "deux mots");
    let before = bench.runs.load(Ordering::Relaxed);
    bench.type_in(&field, "ligne 1");
    bench.harness.step();
    // RG-507
    assert!(bench.shows("Saisie en cours…") && !bench.shows("Non à jour"));
    bench.harness.key_press(Key::Enter);
    bench.harness.event(Input::Text("ligne 2".to_owned()));
    bench.settle();
    assert_eq!(bench.runs.load(Ordering::Relaxed), before + 1);
    assert!(bench.has_state(icons::LOCK, "Chiffré · 3 valeurs déchiffrées sur 3"));
    // RG-189 : seulement pour un retour à la ligne à la fin.
    assert!(!bench.shows("Le texte se termine par un retour"));

    // L'autre valeur a son propre texte, et `Ctrl` + `Z` ne ramène pas celui d'avant.
    bench.open_value("mot");
    assert_eq!(bench.clear(), "valeur-fausse");
    bench.field("mot, ligne 4").focus();
    bench.harness.run();
    bench
        .harness
        .key_press_modifiers(Modifiers::COMMAND, Key::Z);
    bench.settle();
    assert_eq!(bench.clear(), "valeur-fausse");

    let copies = bench.ordinary_copies(|bench| bench.click(COPY));
    assert_eq!(copies.len(), 1);
    let mut other = Bench::new();
    other.paste("Mot de passe", PASSWORD);
    other.paste("Chiffré", &copies[0]);
    assert_eq!(other.list().text(1), Some("ligne 1\nligne 2"));
    assert_eq!(other.list().text(0), Some("valeur-fausse"));
    // Revenir au départ ramène le fichier d'origine.
    bench.open_value("jeton");
    bench.type_in(&field, "deux mots");
    bench.settle();
    assert!(bench.encrypted_text() == file());
}

// RG-198, RG-208, RG-227 : une valeur seule, puis le YAML en clair, hors de l'historique de Windows.
#[test]
fn values_are_copied_privately() {
    let mut bench = Bench::new();
    let text = value("a: ", "", "un", PASSWORD) + &value("b: ", "", "deux", OTHER);
    bench.paste("Mot de passe", PASSWORD);
    bench.paste("Chiffré", &text);
    assert!(bench.has_state(icons::LOCK_OPEN, "1 valeur déchiffrée sur 2"));
    assert!(bench.shows("Mot de passe incorrect"));
    assert!(bench.shows("1 valeur reste chiffrée"));
    let ordinary = bench.ordinary_copies(|bench| {
        bench.click("Copier : a");
        bench.click("Copier : b");
        bench.click("Copier tout");
        bench.show_yaml();
        let at = bench.area("Clair").left_top() + vec2(60.0, 12.0);
        bench.click_with(at, PointerButton::Secondary);
        bench.click("Copier");
    });
    assert_eq!(ordinary, Vec::<String>::new());
    let clear = format!("a: un\n{}", value("b: ", "", "deux", OTHER));
    assert_eq!(*bench.secrets.borrow(), ["un", &clear, &clear]);
}

// RG-215 : la vue « YAML » suit les modifications, ne se modifie pas, et le choix est retenu.
#[test]
fn the_yaml_view_shows_the_same_values() {
    let mut bench = Bench::new();
    bench.open_list();
    bench.open_value("mot");
    bench.type_in("mot, ligne 4", "changee");
    bench.settle();
    bench.show_yaml();
    let shown = bench.tool().clear_yaml.text().to_owned();
    assert!(shown.contains("\nmot: changee\n") && shown.contains("- jeton: \"deux mots\""));
    assert!(shown == bench.list().write_clear());
    bench.focus("Clair");
    bench.harness.event(Input::Text("x".to_owned()));
    bench.harness.event(Input::Paste("x".to_owned()));
    bench.settle();
    assert!(bench.tool().clear_yaml.text() == shown);

    let section = bench.harness.state_mut().changed_settings();
    let section = section.expect("a changed view");
    let mut other = Bench::new();
    assert_eq!(other.harness.state_mut().load_settings(&section), Ok(()));
    other.open_list();
    assert_eq!(other.tool().settings.view, View::Yaml);
    assert!(
        other
            .tool()
            .clear_yaml
            .text()
            .contains("mot: valeur-fausse")
    );
    other.click("Liste");
    assert_eq!(other.tool().clear_yaml.text(), "");
}

// RG-209, RG-214, RG-228 : un champ par étiquette. Un deuxième mot de passe ne modifie rien.
#[test]
fn each_label_has_its_field() {
    let mut bench = Bench::new();
    let text = [
        value("a: ", "dev", "un", PASSWORD),
        value("b: ", "prod", "deux", OTHER),
        value("c: ", "dev", "trois", "troisieme"),
    ]
    .concat();
    // RG-733 : saisi avant le fichier, il va dans le champ de l'étiquette qu'il ouvre.
    bench.paste("Mot de passe", OTHER);
    bench.paste("Chiffré", &text);
    let passwords = |bench: &Bench| {
        let rows = bench.tool().label_passwords.iter();
        rows.map(|row| row.field.text().to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(passwords(&bench), ["", OTHER]);
    bench.paste("dev (2)", PASSWORD);
    assert!(bench.shows("2 valeurs déchiffrées sur 3"));
    bench.paste_over("dev (2)", "faux");
    assert!(bench.shows("dev : ce mot de passe ne modifie pas le fichier"));
    bench.paste_over("dev (2)", "troisieme");
    assert!(bench.has_state(icons::LOCK_OPEN, "3 valeurs déchiffrées sur 3"));
    assert!(!bench.shows("ne modifie pas le fichier") && bench.encrypted_text() == text);

    bench.paste_over("prod (1)", "nouveau");
    assert!(bench.has_state(icons::KEY, "Nouveau mot de passe · 3 valeurs"));
    assert!(bench.encrypted_text() != text);
    // RG-186 : vidé, plus rien ne se copie.
    bench.select_all("prod (1)");
    bench.harness.key_press(Key::Backspace);
    bench.settle();
    assert!(bench.shows("Mot de passe manquant"));
    let copies = bench.ordinary_copies(|bench| bench.click(COPY));
    assert_eq!(copies, Vec::<String>::new());

    // Le même fichier collé de nouveau garde les mots de passe.
    bench.paste("prod (1)", OTHER);
    bench.paste_over("Chiffré", &(text.clone() + "fin: 1\n"));
    assert_eq!(passwords(&bench), ["troisieme", OTHER]);
    // RG-195 : chaque champ est masqué.
    assert!(!bench.shows("troisieme"));
}

// RG-732 : collé par-dessus, un texte ne reprend que les mots de passe de ses propres étiquettes.
#[test]
fn a_password_stays_with_its_label() {
    let both = |first: &str, second: &str| {
        value("a: ", first, "un", PASSWORD) + &value("b: ", second, "deux", PASSWORD)
    };
    let typed = |bench: &Bench| {
        let rows = bench.tool().label_passwords.iter();
        rows.map(|row| row.field.text().to_owned())
            .collect::<Vec<_>>()
    };
    let mut bench = Bench::new();
    bench.paste("Chiffré", &both("dev", "prod"));
    bench.paste("dev (1)", PASSWORD);
    assert!(bench.shows("1 valeur déchiffrée sur 2"));
    bench.paste_over("Chiffré", &both("test", "dev"));
    assert_eq!(typed(&bench), ["", PASSWORD]);
    bench.paste_over("Chiffré", &both("test", "prod"));
    assert_eq!(typed(&bench), ["", ""]);

    // D'une liste à un vault seul, puis l'inverse.
    bench.paste("prod (1)", PASSWORD);
    bench.paste_over("Chiffré", &value("a: ", "dev", "un", PASSWORD));
    assert_eq!(bench.tool().password.text(), "");
    bench.paste("Mot de passe", PASSWORD);
    assert_eq!(bench.clear(), "un");
    bench.paste_over("Chiffré", &both("prod", "test"));
    assert_eq!(typed(&bench), ["", ""]);
    bench.paste_over("Chiffré", &value("a: ", "dev", "un", PASSWORD));
    bench.paste("Mot de passe", PASSWORD);
    bench.paste_over("Chiffré", &both("prod", "dev"));
    assert_eq!(typed(&bench), ["", PASSWORD]);
}

// RG-190, RG-225 : un vault tapé dans une valeur n'est pas chiffré, et rien ne se copie.
#[test]
fn a_vault_typed_in_a_value_is_refused() {
    let mut bench = Bench::new();
    bench.open_list();
    bench.open_value("mot");
    bench.paste_over("mot, ligne 4", NAMED);
    assert!(bench.shows("Cette valeur est déjà un vault") && bench.shows("Non à jour"));
    assert!(!bench.shows("Déplacer dans"));
    let copies = bench.ordinary_copies(|bench| bench.click(COPY));
    assert_eq!(copies, Vec::<String>::new());
}

// RG-199 : une valeur modifiée et pas copiée.
#[test]
fn closing_warns_about_a_changed_value() {
    let mut bench = Bench::new();
    bench.open_list();
    let warns = |bench: &mut Bench| {
        let closing = bench.harness.state_mut().closing(Language::French);
        closing.warning.is_some()
    };
    assert!(!warns(&mut bench));
    bench.open_value("mot");
    bench.type_in("mot, ligne 4", "x");
    assert!(warns(&mut bench));
    // RG-183 : « Copier » n'attend pas la fin de la pause.
    let copies = bench.ordinary_copies(|bench| {
        bench.click(COPY);
        bench.settle();
    });
    assert_eq!(copies, [bench.encrypted_text()]);
    assert!(!warns(&mut bench));
}

// RG-205 : l'avancement après une seconde, puis « Annuler » : aucune valeur affichée.
#[test]
fn a_long_list_shows_its_progress() {
    let is_slow = Arc::new(std::sync::atomic::AtomicBool::new(true));
    let slow = Arc::clone(&is_slow);
    let run = move |request: Request, cancel: &Cancel| {
        if let Request::Read { progress, .. } = &request {
            progress.start(400);
            (0..120).for_each(|_| progress.step());
        }
        while slow.load(Ordering::Relaxed) {
            cancel.check()?;
            thread::sleep(Duration::from_millis(1));
        }
        linked::run(request, cancel)
    };
    let mut bench = Bench::with(run, &AppFolder::new(None), Language::French);
    bench.focus("Chiffré");
    bench.harness.event(Input::Paste(file()));
    bench.harness.run();
    assert!(!bench.shows("120 sur 400"));
    thread::sleep(SLOW);
    bench.harness.run();
    assert!(bench.shows("120 sur 400"));
    bench.click("Annuler");
    assert!(bench.shows("Calcul annulé.") && bench.tool().list.is_none());
    is_slow.store(false, Ordering::Relaxed);
    bench.click("Réessayer");
    bench.settle();
    assert_eq!(bench.list().len(), 3);

    // Un autre texte, annulé : les anciennes valeurs ne restent pas à côté de lui.
    bench.paste("Mot de passe", PASSWORD);
    bench.open_value("mot");
    is_slow.store(true, Ordering::Relaxed);
    bench.select_all("Chiffré");
    bench
        .harness
        .event(Input::Paste(value("z: ", "", "z", OTHER) + &file()));
    bench.harness.run();
    thread::sleep(SLOW);
    bench.harness.run();
    bench.click("Annuler");
    assert!(bench.tool().list.is_none() && bench.clear().is_empty());
    assert!(!bench.shows("valeur-fausse"));
}

// RG-200 : tout, les mots de passe des étiquettes compris.
#[test]
fn erasing_empties_the_list() {
    let mut bench = Bench::new();
    bench.open_list();
    bench.open_value("mot");
    bench.click("Effacer");
    let tool = bench.tool();
    assert!(tool.list.is_none() && tool.label_passwords.is_empty() && tool.selected.is_none());
    assert!(tool.clear.text().is_empty() && tool.password.text().is_empty());
    assert!(bench.shows("Coller un vault à gauche"));
}

// Au clavier : une ligne de la liste s'atteint avec Tab et s'ouvre avec Entrée.
#[test]
fn a_value_opens_with_the_keyboard() {
    let mut bench = Bench::new();
    bench.open_list();
    bench
        .harness
        .get_by_role_and_label(Role::Button, "jeton")
        .focus();
    bench.harness.run();
    bench.harness.key_press(Key::Enter);
    bench.harness.run();
    assert_eq!(bench.tool().selected, Some(1));
}

// RG-60, RG-138 : à la taille minimale, dans les deux langues, avec beaucoup d'étiquettes.
#[test]
fn the_list_fits_in_the_smallest_window() {
    let window = Rect::from_min_size(Pos2::ZERO, vec2(852.0, 508.0));
    let labels = ["un", "deux", "trois", "quatre", "cinq", "six"];
    let text: String = labels
        .iter()
        .map(|label| value(&format!("{label}_x: "), label, label, PASSWORD))
        .collect();
    let text = text.replacen('|', ">", 1);
    for language in Language::ALL {
        let mut bench = Bench::with(linked::run, &AppFolder::new(None), language);
        let texts = Texts::of(language);
        bench.paste(&texts.encrypted, &text);
        for (index, label) in labels.iter().enumerate() {
            // Un message sous le premier champ.
            let space = if index == 0 { " " } else { "" };
            // Les derniers champs sont plus bas que la partie visible : leur texte est mis sans la souris.
            let row = &mut bench.harness.state_mut().label_passwords[index];
            assert_eq!(row.name, *label);
            row.field.set(format!("{space}{PASSWORD}"));
        }
        bench.harness.state_mut().is_abandoned = true;
        bench.settle();
        assert_eq!(bench.list().opened_count(), 6);
        bench.open_value("un_x");
        let title = texts
            .value_title
            .replace("{name}", "un_x")
            .replace("{line}", "1");
        assert!(bench.shows(&texts.outer_space));
        let area = bench.area(&title);
        assert!(window.contains_rect(area), "{area:?}");
        assert!(area.height() > 25.0, "{area:?}");
        // « Chiffré » défile : ce qui s'en voit va de son titre au message placé dessous.
        let button = format!("{} : {}", texts.fields().copy, texts.encrypted);
        let button = bench.harness.get_by_label(&button).rect();
        assert!(button.bottom() < 300.0, "{button:?}");
        let message = texts.folded_values.replace("{lines}", "1");
        let message = bench.harness.get_by_label_contains(&message).rect();
        assert!(window.contains_rect(message), "{message:?}");
        assert!(message.top() - button.bottom() > 100.0, "{message:?}");
        let row = bench
            .harness
            .get_by_role_and_label(Role::Button, "un_x")
            .rect();
        assert!(window.contains_rect(row), "{row:?}");
        assert!(row.bottom() < bench.area(&title).top());
    }
}

// Des milliers de valeurs : seules les lignes visibles sont dessinées.
#[test]
fn a_huge_list_only_draws_what_is_visible() {
    let mut bench = Bench::new();
    let one = value("mot: ", "", "x", PASSWORD);
    bench.paste("Chiffré", &one.repeat(3000));
    assert_eq!(bench.list().len(), 3000);
    let rows = bench
        .harness
        .get_all_by_role_and_label(Role::Button, "mot")
        .count();
    assert!((5..60).contains(&rows), "{rows}");
}

// RG-540 : un nom très long est coupé, sans passer sous les boutons, et se lit en entier au survol.
#[test]
fn a_long_name_leaves_room_for_the_buttons() {
    let mut bench = Bench::new();
    let name = "nom_".repeat(30);
    let text =
        value(&format!("{name}: "), "", "un", PASSWORD) + &value("b: ", "", "deux", PASSWORD);
    bench.paste("Mot de passe", PASSWORD);
    bench.paste("Chiffré", &text);
    bench.open_value(&name);
    let whole = format!("{name}, ligne 1");
    let titles = |bench: &Bench| {
        let shapes = &bench.harness.output().shapes;
        let titles = shapes.iter().filter_map(|clipped| match &clipped.shape {
            Shape::Text(text) if text.galley.text() == whole => {
                Some((text.galley.elided, text.visual_bounding_rect()))
            }
            _ => None,
        });
        titles.collect::<Vec<_>>()
    };
    let [(is_cut, title)] = titles(&bench)[..] else {
        panic!("one title");
    };
    let paste = format!("Coller à la place du texte : {whole}");
    let button = bench.harness.get_by_label(&paste).rect();
    assert!(
        is_cut && title.right() <= button.left(),
        "{title:?} {button:?}"
    );
    bench.harness.hover_at(title.center());
    bench.harness.run_steps(20);
    assert!(titles(&bench).iter().any(|(is_cut, _)| !is_cut));
}
