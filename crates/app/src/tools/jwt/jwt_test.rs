use std::{
    cell::Cell,
    fs,
    path::Path,
    rc::Rc,
    sync::{
        Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
        mpsc,
    },
    thread,
};

use eframe::egui::{
    self, Event as Input, OutputCommand, PointerButton, Pos2, Rect, Shape, ViewportId,
    accesskit::Role, vec2,
};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use egui_phosphor::regular as icons;

use super::{
    domain::{analysis::Request, token::token_test::fake},
    *,
};
use crate::{
    core::{
        i18n::MEGABYTE,
        settings::Settings,
        worker::{Cancel, Cancelled},
    },
    system::folder::{AppFolder, LOGS, folder_test::TestFolder},
    ui::{style, theme},
};

#[path = "jwt_key_test.rs"]
mod key;
#[path = "jwt_layout_test.rs"]
mod layout;
#[path = "jwt_linked_test.rs"]
mod linked;
#[path = "jwt_pages_test.rs"]
mod pages;

const HS256: &str = r#"{"alg":"HS256","typ":"JWT"}"#;
const LOCKED: &str = "Lecture seule. Cliquer pour modifier.";
const UNLOCKED: &str = "Modifiable. Cliquer pour passer en lecture seule.";
/// 28/12/2026 12:48 à Paris, l'exemple de la fiche.
const EXPIRY: i64 = 1_798_458_480;

/// L'outil seul, dans la place que lui laisse l'appli à sa taille minimale (RG-04).
struct Bench {
    harness: Harness<'static, JwtTool>,
    now: Rc<Cell<i64>>,
    is_shown: Rc<Cell<bool>>,
}

impl Bench {
    fn new() -> Self {
        Self::with(Worker::new(analysis::run), &AppFolder::new(None))
    }

    fn with(worker: Worker<Request, Report>, folder: &AppFolder) -> Self {
        Self::in_language(worker, folder, Language::French)
    }

    fn in_language(
        worker: Worker<Request, Report>,
        folder: &AppFolder,
        language: Language,
    ) -> Self {
        let now = Rc::new(Cell::new(EXPIRY - 48 * 60));
        let is_shown = Rc::new(Cell::new(true));
        let clock = Rc::clone(&now);
        let clock = Box::new(move || DateTime::from_timestamp(clock.get(), 0).expect("valid date"));
        let logger = Arc::new(Logger::new(folder, &Settings::default()));
        let tool = JwtTool::with(logger, folder.writable_root(), worker, clock);
        let shown = Rc::clone(&is_shown);
        let mut harness = Harness::builder()
            .with_size(vec2(852.0, 508.0))
            .with_step_dt(0.05)
            // Un champ qui défile vers le curseur prend quelques images de plus.
            .with_max_steps(20)
            .with_context_setup(|ctx| {
                style::install(ctx);
                theme::install(ctx);
            })
            .build_ui_state(
                move |ui, tool: &mut JwtTool| {
                    if shown.get() {
                        tool.ui(ui, language);
                    }
                },
                tool,
            );
        harness.run();
        Self {
            harness,
            now,
            is_shown,
        }
    }

    /// Panneau des pages masqué : les blocs ont presque toute la place.
    fn without_panel() -> Self {
        let mut bench = Self::new();
        bench.harness.state_mut().settings.is_panel_open = false;
        bench.harness.run();
        bench
    }

    /// Comme l'appli quand une autre page remplace l'outil.
    fn leave(&mut self) {
        let ctx = self.harness.ctx.clone();
        self.harness.state_mut().hidden(&ctx);
    }

    fn tool(&self) -> &JwtTool {
        self.harness.state()
    }

    /// Attend la fin du calcul, puis dessine son résultat. Les couleurs d'un gros JSON prennent beaucoup
    /// d'images (RG-506).
    fn settle(&mut self) {
        for _ in 0..5000 {
            let is_still = self.harness.run_ok().is_some();
            if is_still && !self.tool().is_waiting() {
                return;
            }
            thread::sleep(Duration::from_millis(1));
        }
        panic!("the computation never ends");
    }

    fn click_at(&mut self, at: Pos2) {
        self.harness.hover_at(at);
        for pressed in [true, false] {
            self.harness.event(Input::PointerButton {
                pos: at,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            });
        }
        self.harness.run();
    }

    /// Le champ d'un bloc, modifiable ou en lecture seule.
    fn area(&self, name: &str) -> Rect {
        let mut fields = self.harness.get_all_by_label(name);
        fields
            .rfind(|node| {
                let role = node.accesskit_node().role();
                matches!(
                    role,
                    Role::MultilineTextInput | Role::PasswordInput | Role::Document
                )
            })
            .expect("field of the block")
            .rect()
    }

    /// Ce qui se voit d'un champ, sans ses marges ni ce qui a défilé.
    fn visible_height(&self, name: &str) -> f32 {
        let area = self.area(name);
        let shapes = &self.harness.output().shapes;
        let frames = shapes.iter().filter_map(|clipped| match &clipped.shape {
            Shape::Rect(frame) if (frame.rect.left() - area.left()).abs() < 12.0 => {
                let place = frame.rect.intersect(clipped.clip_rect);
                (place.top() <= area.top() && place.bottom() > area.top()).then_some(place.height())
            }
            _ => None,
        });
        frames.fold(f32::INFINITY, f32::min)
    }

    fn focus(&mut self, name: &str) {
        let at = self.area(name).left_top() + vec2(30.0, 12.0);
        self.click_at(at);
    }

    fn paste(&mut self, name: &str, text: &str) {
        self.focus(name);
        self.harness.event(Input::Paste(text.to_owned()));
        self.settle();
    }

    /// Remplace tout le texte d'un champ modifiable.
    fn paste_over(&mut self, name: &str, text: &str) {
        self.focus(name);
        self.harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
        self.harness.run();
        self.harness.event(Input::Paste(text.to_owned()));
        self.settle();
    }

    fn click(&mut self, name: &str) {
        let at = self.harness.get_by_label(name).rect().center();
        self.click_at(at);
        self.settle();
    }

    /// Clique sur un bouton « Copier » et rend ce qui part dans le presse-papiers.
    fn copy(&mut self, name: &str) -> Option<String> {
        let at = self.harness.get_by_label(name).rect().center();
        self.harness.hover_at(at);
        self.harness.run();
        let mut copied = None;
        for pressed in [true, false] {
            self.harness.event(Input::PointerButton {
                pos: at,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            });
            self.harness.step();
            for command in &self.harness.output().platform_output.commands {
                if let OutputCommand::CopyText(text) = command {
                    copied = Some(text.clone());
                }
            }
        }
        copied
    }

    /// Tous les textes vraiment dessinés, bulles comprises.
    fn painted(&self) -> Vec<String> {
        fn collect(shape: &Shape, texts: &mut Vec<String>) {
            match shape {
                Shape::Text(text) => texts.push(text.galley.text().to_owned()),
                Shape::Vec(shapes) => shapes.iter().for_each(|shape| collect(shape, texts)),
                _ => {}
            }
        }
        let mut texts = Vec::new();
        for clipped in &self.harness.output().shapes {
            collect(&clipped.shape, &mut texts);
        }
        texts
    }

    fn shows(&self, part: &str) -> bool {
        self.painted().iter().any(|text| text.contains(part))
    }

    /// Dans combien de temps l'outil demande à être redessiné.
    fn next_image(&self) -> Duration {
        self.harness.output().viewport_output[&ViewportId::ROOT].repaint_delay
    }
}

fn token_with(content: &str) -> String {
    fake(HS256, content)
}

/// Un JSON d'au moins `size` octets, sur plusieurs lignes une fois mis en forme.
fn big_json(size: usize) -> String {
    let count = size / 40 + 1;
    let items: Vec<_> = (0..count)
        .map(|index| format!("\"field-{index:08}\":\"{:020}\"", index))
        .collect();
    format!("{{{}}}", items.join(","))
}

// RG-68, RG-69 : coller suffit, avec « Bearer » et des retours à la ligne.
#[test]
fn a_pasted_token_is_read_without_a_button() {
    let mut bench = Bench::new();
    assert!(bench.shows("Coller un token, ou un JSON dans Contenu."));
    let token = token_with(r#"{"sub":"test"}"#);
    let (start, end) = token.split_at(20);
    let pasted = format!("Bearer {start}\r\n  {end}\n");
    bench.paste("Token", &pasted);
    assert_eq!(bench.tool().content.text(), "{\n  \"sub\": \"test\"\n}");
    assert!(bench.tool().header.text().contains("HS256"));
    // RG-76, RG-78 : deux états séparés, en toutes lettres.
    assert!(bench.shows("Signature non vérifiée"));
    assert!(bench.shows("Sans expiration"));
    // F-26, RG-153 : la copie est ce qui est affiché, sans nettoyage.
    assert_eq!(bench.tool().token.text(), pasted);
    assert_eq!(bench.copy("Copier : Token"), Some(pasted));
}

// RG-73, RG-128 : la bulle suit les modifications, et n'est ni dans le texte ni dans la copie.
#[test]
fn a_date_bubble_is_never_part_of_the_text() {
    let mut bench = Bench::without_panel();
    let token = token_with(&format!("{{\"exp\":{EXPIRY}}}"));
    bench.paste("Token", &token);
    assert_eq!(bench.copy("Copier : Token"), Some(token));
    assert!(bench.shows(", dans 48 min"));
    assert!(bench.shows("En cours, expire dans 48 min"));
    let shown = format!("{{\n  \"exp\": {EXPIRY}\n}}");
    assert_eq!(bench.tool().content.text(), shown);
    assert_eq!(bench.copy("Copier : Contenu"), Some(shown));

    bench.paste_over("Contenu", &format!("{{\"exp\":{}}}", EXPIRY + 3600));
    assert!(bench.shows(", dans 1 h"));
    bench.paste_over("Contenu", &format!("{{\"exp\":{EXPIRY}000}}"));
    assert!(!bench.shows(", dans"));
    assert!(bench.shows(icons::X_CIRCLE));
    bench.paste_over("Contenu", "{\"exp\":\"demain\"}");
    assert!(bench.shows(icons::X_CIRCLE));
    // RG-74 : ni « En cours » ni « Sans expiration ». Le détail est au survol de la ligne.
    for state in ["Sans expiration", "En cours", "Expiré"] {
        assert!(!bench.shows(state), "{state}");
    }
    assert!(!bench.shows("Date non valide"));
    let line = bench.area("Contenu").left_top() + vec2(60.0, 26.0);
    bench.harness.hover_at(line);
    bench.harness.run();
    assert!(bench.shows("Date non valide"));
}

// fix-0002 : la bulle d'une ligne ne passe pas sur le texte de celle du dessus.
#[test]
fn the_bubbles_of_two_lines_do_not_overlap() {
    let mut bench = Bench::without_panel();
    bench.paste(
        "Token",
        &token_with(&format!("{{\"iat\":{EXPIRY},\"exp\":{EXPIRY}}}")),
    );
    for is_locked in [false, true] {
        if is_locked {
            bench.click(&format!("{UNLOCKED} : Contenu"));
        }
        let shapes = &bench.harness.output().shapes;
        let texts: Vec<Rect> = shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                Shape::Text(text) if text.galley.text().contains(", dans 48 min") => {
                    Some(text.visual_bounding_rect())
                }
                _ => None,
            })
            .collect();
        let [above, below] = texts[..] else {
            panic!("{texts:?}");
        };
        // Le fond d'une bulle : le plus petit rectangle peint autour de son texte.
        let fill = |text: Rect| {
            let around = shapes.iter().filter_map(|clipped| match &clipped.shape {
                Shape::Rect(shape) if shape.rect.contains(text.center()) => Some(shape.rect),
                _ => None,
            });
            around
                .min_by(|a, b| a.area().total_cmp(&b.area()))
                .expect("a painted bubble")
        };
        assert!(fill(above).bottom() <= fill(below).top(), "{texts:?}");
        assert!(above.bottom() <= fill(below).top(), "{texts:?}");
    }
}

// RG-128 : l'icône est devant la bonne ligne, y compris en lecture seule.
#[test]
fn the_red_icon_is_in_front_of_its_line() {
    let mut bench = Bench::new();
    bench.paste("Token", &token_with(r#"{"a":1,"nbf":"x"}"#));
    let place = |bench: &Bench, wanted: &str| {
        let shapes = &bench.harness.output().shapes;
        shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                Shape::Text(text) if text.galley.text().contains(wanted) => {
                    Some(text.visual_bounding_rect())
                }
                _ => None,
            })
            .expect("a painted text")
    };
    let check = |bench: &Bench, line: Rect| {
        let icon = place(bench, icons::X_CIRCLE);
        assert!(icon.right() <= line.left() + 1.0, "{icon:?} {line:?}");
        assert!(
            line.y_range().contains(icon.center().y),
            "{icon:?} {line:?}"
        );
    };
    // Troisième ligne d'un champ modifiable : tout le texte est un seul dessin.
    let text = place(&bench, "nbf");
    let height = text.height() / 4.0;
    let top = text.top() + 2.0 * height;
    let line = Rect::from_min_size(egui::pos2(text.left(), top), vec2(text.width(), height));
    check(&bench, line);
    bench.click(&format!("{UNLOCKED} : Contenu"));
    let line = place(&bench, "nbf");
    check(&bench, line);
}

// RG-73 : sans la place au bout de la ligne, la bulle s'affiche au survol.
#[test]
fn a_bubble_without_room_shows_on_hover() {
    let mut bench = Bench::without_panel();
    let content = format!("{{\"{}\":1,\"exp\":{EXPIRY}}}", "x".repeat(22));
    bench.focus("Contenu");
    // Tapé sur une seule ligne : rien n'est mis en forme.
    bench.harness.event(Input::Text(content));
    bench.settle();
    bench.harness.remove_cursor();
    bench.harness.run();
    assert!(!bench.shows(", dans 48 min"));
    let line = bench.area("Contenu").left_top() + vec2(40.0, 10.0);
    bench.harness.hover_at(line);
    bench.harness.run();
    assert!(bench.shows(", dans 48 min"));
}

// RG-75 : l'état change seul, l'image suivante est demandée au bon moment, et jamais outil caché.
#[test]
fn time_passes_without_any_action() {
    let mut bench = Bench::new();
    bench.paste("Token", &token_with(&format!("{{\"exp\":{EXPIRY}}}")));
    bench.harness.step();
    // 48 min pile : l'écart change dans une seconde, puis une minute plus tard.
    assert_eq!(bench.next_image(), Duration::from_secs(1) + MARGIN);
    bench.now.set(EXPIRY - 48 * 60 + 1);
    bench.harness.step();
    assert!(bench.shows("En cours, expire dans 47 min"));
    assert_eq!(bench.next_image(), Duration::from_secs(60) + MARGIN);

    bench.now.set(EXPIRY);
    bench.harness.step();
    assert!(bench.shows("Expiré, maintenant"));

    bench.is_shown.set(false);
    bench.harness.run();
    bench.harness.step();
    assert_eq!(bench.next_image(), Duration::MAX);
}

// RG-93 : la ligne et la colonne, le token « pas à jour » et sa copie désactivée.
#[test]
fn an_edited_json_puts_the_token_out_of_date() {
    let mut bench = Bench::new();
    let token = token_with(r#"{"a":1}"#);
    bench.paste("Token", &token);
    bench.focus("Contenu");
    bench
        .harness
        .key_press_modifiers(Modifiers::COMMAND, Key::A);
    bench.harness.run();
    bench.harness.event(Input::Text("{\n  \"a\": x".to_owned()));
    bench.settle();
    assert!(bench.shows("JSON incorrect, ligne 2, colonne 8."));
    assert!(bench.shows("Token non à jour"));
    assert_eq!(bench.copy("Copier : Token"), None);
    // Le token lui-même n'a pas bougé.
    assert_eq!(bench.tool().token.text(), token);

    // Revenu au même contenu, quelle que soit sa mise en forme : à jour (RG-109).
    bench.paste_over("Contenu", "{ \"a\" : 1 }");
    assert!(!bench.shows("Token non à jour"));
    assert_eq!(bench.copy("Copier : Token"), Some(token));
}

// RG-71 : le doublon est signalé sans citer le champ (RG-15).
#[test]
fn a_duplicate_is_reported_by_its_lines() {
    let mut bench = Bench::new();
    bench.paste("Token", &token_with(r#"{"cache":1,"cache":2}"#));
    assert!(bench.shows("lignes 2 et 3"));
    assert!(
        bench
            .painted()
            .iter()
            .all(|text| !(text.contains("deux fois") && text.contains("cache")))
    );
}

// RG-113, RG-114 : au collage, au bouton et au raccourci, jamais pendant la frappe.
#[test]
fn json_is_formatted_when_pasted_or_asked() {
    const FORMATTED: &str = "{\n  \"a\": 1\n}";
    let mut bench = Bench::new();
    for block in ["En-tête", "Contenu"] {
        bench.paste(block, "{\"a\":1}");
    }
    assert_eq!(bench.tool().header.text(), FORMATTED);
    assert_eq!(bench.tool().content.text(), FORMATTED);

    let type_over = |bench: &mut Bench| {
        bench.focus("Contenu");
        bench
            .harness
            .key_press_modifiers(Modifiers::COMMAND, Key::A);
        bench.harness.run();
        bench.harness.event(Input::Text("{\"a\":1}".to_owned()));
        bench.settle();
        assert_eq!(bench.tool().content.text(), "{\"a\":1}");
    };
    // RG-545 : le bouton du contenu, puis celui de l'en-tête.
    let name = "Mettre en forme (Ctrl + Maj + F)";
    for index in 0..2 {
        type_over(&mut bench);
        let at = {
            let mut buttons = bench.harness.get_all_by_label(name);
            buttons.nth(index).expect("two buttons").rect().center()
        };
        bench.click_at(at);
        bench.settle();
        assert_eq!(bench.tool().content.text(), FORMATTED);
    }

    type_over(&mut bench);
    let shortcut = Modifiers::COMMAND | Modifiers::CTRL | Modifiers::SHIFT;
    bench.harness.key_press_modifiers(shortcut, Key::F);
    bench.settle();
    assert_eq!(bench.tool().content.text(), FORMATTED);
}

/// Ouvre le menu d'un champ à `offset` de son coin, choisit une ligne, et rend le texte copié et si
/// un collage a été demandé à la fenêtre.
fn choose(bench: &mut Bench, name: &str, offset: egui::Vec2, item: &str) -> (Option<String>, bool) {
    let at = bench.area(name).left_top() + offset;
    bench.harness.hover_at(at);
    bench.harness.run();
    for pressed in [true, false] {
        bench.harness.event(Input::PointerButton {
            pos: at,
            button: PointerButton::Secondary,
            pressed,
            modifiers: Modifiers::NONE,
        });
        // Une vraie pression dure plusieurs images.
        bench.harness.run_steps(3);
    }
    let copied = bench.copy(item);
    let viewport = &bench.harness.output().viewport_output[&ViewportId::ROOT];
    let asks = viewport
        .commands
        .contains(&egui::ViewportCommand::RequestPaste);
    bench.settle();
    (copied, asks)
}

// RG-149 : le menu du clic droit, dans un champ modifiable.
#[test]
fn the_context_menu_edits_a_field() {
    let on_text = vec2(30.0, 14.0);
    let mut bench = Bench::new();
    // Le champ n'a pas le clavier : « Coller » suffit.
    assert_eq!(
        choose(&mut bench, "Contenu", on_text, "Coller"),
        (None, true)
    );
    bench.harness.event(Input::Paste("{\"a\":1}".to_owned()));
    bench.settle();
    let formatted = "{\n  \"a\": 1\n}";
    assert_eq!(bench.tool().content.text(), formatted);

    // Sans sélection, il n'y a rien à copier.
    assert_eq!(choose(&mut bench, "Contenu", on_text, "Copier").0, None);
    bench.harness.key_press(Key::Escape);
    bench.settle();

    choose(&mut bench, "Contenu", on_text, "Tout sélectionner");
    // Le clic droit tombe sur la sélection : elle est gardée.
    let (copied, _) = choose(&mut bench, "Contenu", on_text, "Copier");
    assert_eq!(copied.as_deref(), Some(formatted));
    choose(&mut bench, "Contenu", on_text, "Couper");
    assert_eq!(bench.tool().content.text(), "");
    bench
        .harness
        .key_press_modifiers(Modifiers::COMMAND, Key::Z);
    bench.settle();
    assert_eq!(bench.tool().content.text(), formatted);

    // « Coller » remplace la sélection, comme `Ctrl` + `V`.
    choose(&mut bench, "Contenu", on_text, "Tout sélectionner");
    assert!(choose(&mut bench, "Contenu", on_text, "Coller").1);
    bench.harness.event(Input::Paste("{}".to_owned()));
    bench.settle();
    assert_eq!(bench.tool().content.text(), "{}");
}

// RG-149 : en lecture seule, tout est copié ou remplacé.
#[test]
fn the_context_menu_replaces_a_read_only_text() {
    let on_text = vec2(30.0, 14.0);
    let mut bench = Bench::new();
    let token = token_with(&big_json(300 * 1024));
    bench.paste("Token", &token);
    let (copied, _) = choose(&mut bench, "Token", on_text, "Copier");
    assert_eq!(copied, Some(token));
    bench.harness.key_press(Key::Escape);
    bench.settle();
    assert!(choose(&mut bench, "Token", on_text, "Coller").1);
    let other = token_with("{}");
    bench.harness.event(Input::Paste(other.clone()));
    bench.settle();
    assert_eq!(bench.tool().token.text(), other);
}

// RG-72, RG-101 : ni JSON ni modifiable, mais un JSON collé prend la place.
#[test]
fn a_content_that_is_not_json_can_only_be_replaced() {
    let encrypted = "eyJhbGciOiJSU0EtT0FFUCIsImVuYyI6IkEyNTZHQ00ifQ.a.b.c.d";
    let binary = fake(HS256, [0xff, 0xfe]);
    for (token, message) in [
        (token_with("bonjour"), "Ce contenu n'est pas du JSON."),
        (binary, "Taille : 2 octets."),
        (encrypted.to_owned(), "Contenu chiffré, non pris en charge."),
    ] {
        let mut bench = Bench::new();
        bench.paste("Token", &token);
        assert!(bench.shows(message), "{message}");
        let before = bench.tool().content.text().to_owned();
        bench.focus("Contenu");
        bench.harness.event(Input::Text("x".to_owned()));
        bench.settle();
        assert_eq!(bench.tool().content.text(), before);
        bench.paste("Contenu", "{\"a\":1}");
        assert_eq!(bench.tool().content.text(), "{\n  \"a\": 1\n}");
        assert!(!bench.shows(message), "{message}");
    }
}

// RG-100 : la limite exacte passe, un octet de plus est refusé et ne change rien.
#[test]
fn a_text_over_the_limit_is_refused() {
    let mut bench = Bench::new();
    bench.paste("Token", "a.b");
    bench.paste_over("Token", &"a".repeat(MEGABYTE + 1));
    assert_eq!(bench.tool().token.text(), "a.b");
    assert!(bench.shows("La limite est de 1 Mo."));
    bench.paste_over("Token", &"a".repeat(MEGABYTE));
    assert_eq!(bench.tool().token.text().len(), MEGABYTE);
    assert!(!bench.shows("La limite est de 1 Mo."));
}

// RG-125, RG-143, RG-150 : lecture seule, puis modifiable avec le cadenas. Redemandé pour un autre
// token.
#[test]
fn a_large_text_is_read_only_until_i_unlock_it() {
    let mut bench = Bench::new();
    let token = token_with(&big_json(300 * 1024));
    bench.paste("Token", &token);
    let type_a_letter = |bench: &mut Bench, name: &str| {
        let length = |bench: &Bench| {
            let tool = bench.tool();
            let field = if name == "Token" {
                &tool.token
            } else {
                &tool.content
            };
            field.text().len()
        };
        let before = length(bench);
        bench.focus(name);
        bench.harness.event(Input::Text("x".to_owned()));
        bench.harness.run_steps(2);
        length(bench) - before
    };
    for name in ["Contenu", "Token"] {
        assert!(bench.shows("peut ralentir l'application"));
        assert_eq!(type_a_letter(&mut bench, name), 0, "{name}");
        bench.click(&format!("{LOCKED} : {name}"));
        assert_eq!(type_a_letter(&mut bench, name), 1, "{name}");
        bench.settle();
        // RG-138 : un message de plus laisse toujours une ligne au champ.
        let height = bench.visible_height(name);
        assert!(height >= 14.0, "{name} {height}");
    }

    // Un morceau collé dans le token n'est pas un autre token : mon choix reste.
    bench.focus("Token");
    bench.harness.event(Input::Paste("x".to_owned()));
    bench.settle();
    assert!(!bench.tool().token.is_locked());
    let other = token_with(&big_json(301 * 1024));
    bench.paste_over("Token", &other);
    assert_eq!(bench.tool().token.text(), other);
    assert!(bench.tool().token.is_locked());
    assert!(bench.tool().content.is_locked());
    // En lecture seule, il se copie et se remplace toujours.
    assert_eq!(bench.copy("Copier : Token"), Some(other));
    bench.paste("Token", &token);
    assert_eq!(bench.tool().token.text(), token);
}

// RG-155 : un numéro par ligne du texte, devant elle, même quand elle est coupée à l'écran.
#[test]
fn json_lines_are_numbered() {
    /// Les numéros dessinés, de haut en bas.
    fn numbers(bench: &Bench, name: &str) -> Vec<(usize, f32)> {
        let area = bench.area(name);
        let mut found = Vec::new();
        for clipped in &bench.harness.output().shapes {
            if let Shape::Text(text) = &clipped.shape
                && let Ok(number) = text.galley.text().parse()
                && clipped.clip_rect.left() >= area.left() - 10.0
                && clipped.clip_rect.top() >= area.top().max(0.0) - 10.0
                && area.contains(text.visual_bounding_rect().center())
            {
                found.push((number, text.visual_bounding_rect().center().y));
            }
        }
        found
    }
    let only = |found: &[(usize, f32)]| found.iter().map(|(number, _)| *number).collect::<Vec<_>>();

    let mut bench = Bench::new();
    assert!(numbers(&bench, "Token").is_empty());
    bench.paste("En-tête", "{\"alg\":\"none\"}");
    assert_eq!(only(&numbers(&bench, "En-tête")), [1, 2, 3]);

    // La deuxième ligne prend plusieurs rangées : la troisième est décalée d'autant.
    let long = format!("{{\"a\":\"{}\",\"b\":1}}", "x".repeat(120));
    bench.paste("Contenu", &long);
    let found = numbers(&bench, "Contenu");
    assert_eq!(only(&found), [1, 2, 3, 4]);
    let gaps: Vec<_> = found.windows(2).map(|pair| pair[1].1 - pair[0].1).collect();
    assert!(gaps[1] > 1.5 * gaps[0], "{gaps:?}");

    // Pareil en lecture seule. Le numéro n'est pas dans le texte copié.
    bench.click(&format!("{UNLOCKED} : Contenu"));
    let locked = numbers(&bench, "Contenu");
    assert_eq!(only(&locked), [1, 2, 3, 4]);
    let copied = bench.copy("Copier : Contenu").expect("a copied text");
    assert!(copied.starts_with("{\n  \"a\""));
}

// RG-155, RG-93 : le numéro affiché est celui de l'erreur, même au milieu d'un gros texte.
#[test]
fn numbers_follow_the_scrolling() {
    let mut bench = Bench::new();
    bench.paste("Token", &token_with(&big_json(300 * 1024)));
    let at = bench.area("Contenu").center();
    bench.harness.hover_at(at);
    bench.harness.event(Input::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: vec2(0.0, -20_000.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers: Modifiers::NONE,
    });
    bench.harness.run_steps(30);
    let texts = bench.painted();
    // big_json : le champ « field-N » est à la ligne N + 2.
    let field = texts
        .iter()
        .find_map(|text| text.trim_start().strip_prefix("\"field-"))
        .expect("a visible line");
    let index: usize = field[..8].parse().expect("a number");
    assert!(index > 100, "{index}");
    assert!(texts.contains(&(index + 2).to_string()), "{index}");
}

// RG-138 : à la taille minimale, avec des messages ou non, aucun bloc n'en couvre un autre.
#[test]
fn blocks_never_overlap() {
    let check = |bench: &Bench| {
        let [content, header] = ["Contenu", "En-tête"].map(|name| bench.area(name));
        let (token, signature) = (bench.area("Token"), bench.area("Signature"));
        // Un long texte dépasse de son champ : c'est ce qui s'en voit qui compte.
        let token = token.top()..=token.top() + bench.tool().token_height.expect("measured") - 50.0;
        assert!(*token.end() < content.top().min(header.top()), "{token:?}");
        assert!(signature.height() >= 14.0, "{signature:?}");
        for right in [header, signature] {
            // Avec la marge intérieure des deux cartes.
            assert!(
                content.right() + 16.0 < right.left(),
                "{content:?} {right:?}"
            );
        }
        let clear = bench.harness.get_by_label("Effacer la page").rect();
        // RG-165 : au-dessus des blocs.
        assert!(clear.bottom() < *token.start(), "{clear:?}");
    };
    let mut bench = Bench::new();
    check(&bench);
    bench.paste_over("Token", &token_with(&format!("{{\"exp\":{EXPIRY}}}")));
    check(&bench);
    bench.paste_over("Token", &token_with(&big_json(300 * 1024)));
    check(&bench);
}

// RG-150 : le cadenas marche aussi pour un petit texte, et reste visible sans la souris.
#[test]
fn the_lock_is_always_there() {
    let mut bench = Bench::new();
    let locks = |bench: &Bench, icon: &str| {
        let texts = bench.painted();
        texts.iter().filter(|text| *text == icon).count()
    };
    assert_eq!(locks(&bench, icons::LOCK_SIMPLE_OPEN), 3);
    bench.paste("Contenu", "{}");
    bench.click(&format!("{UNLOCKED} : Contenu"));
    bench.focus("Contenu");
    bench.harness.event(Input::Text("x".to_owned()));
    bench.settle();
    assert_eq!(bench.tool().content.text(), "{}");
    bench.harness.remove_cursor();
    bench.harness.run();
    assert_eq!(locks(&bench, icons::LOCK_SIMPLE), 1);
    assert_eq!(locks(&bench, icons::LOCK_SIMPLE_OPEN), 2);
}

// RG-152 : le bouton remplace tout, où que soit le curseur, et `Ctrl` + `Z` l'annule.
#[test]
fn the_paste_button_replaces_the_whole_text() {
    let mut bench = Bench::new();
    bench.paste("Contenu", "{\"a\":1}");
    let before = bench.tool().content.text().to_owned();
    bench.focus("Contenu");
    // egui retient un texte à annuler une fois qu'il n'a pas bougé pendant une seconde.
    bench.harness.run_steps(30);
    bench.copy("Coller à la place du texte : Contenu");
    let viewport = &bench.harness.output().viewport_output[&ViewportId::ROOT];
    let asks = &viewport.commands;
    assert!(asks.contains(&egui::ViewportCommand::RequestPaste));
    bench.settle();
    bench.harness.event(Input::Paste("{\"b\":2}".to_owned()));
    bench.settle();
    assert_eq!(bench.tool().content.text(), "{\n  \"b\": 2\n}");
    bench
        .harness
        .key_press_modifiers(Modifiers::COMMAND, Key::Z);
    bench.settle();
    assert_eq!(bench.tool().content.text(), before);
}

// RG-98 : tout est vidé, même verrouillé, et `Ctrl` + `Z` ne ramène rien.
#[test]
fn clearing_the_page_leaves_nothing() {
    let mut bench = Bench::new();
    bench.paste("Token", &token_with(&big_json(300 * 1024)));
    bench.paste("En-tête", "{\"alg\":\"none\"}");
    bench.click("Effacer la page");
    assert!(bench.tool().is_empty());
    assert!(bench.shows("Coller un token, ou un JSON dans Contenu."));
    assert!(!bench.shows("Signature non vérifiée"));
    assert!(!bench.shows("Token non à jour"));
    for name in ["Token", "En-tête", "Contenu"] {
        bench.focus(name);
        bench
            .harness
            .key_press_modifiers(Modifiers::COMMAND, Key::Z);
        bench.settle();
        assert!(bench.tool().is_empty(), "{name}");
    }
    // La page repart de zéro.
    bench.paste("Token", &token_with("{\"a\":1}"));
    assert_eq!(bench.tool().content.text(), "{\n  \"a\": 1\n}");
}

// RG-154 : la sélection continue au-delà du champ, dans les deux sens, même souris immobile.
#[test]
fn selecting_past_the_edge_scrolls() {
    let mut bench = Bench::new();
    bench.paste("Contenu", &big_json(20 * 1024));
    let selected = |bench: &Bench| {
        let id = egui::Id::unique("jwt_content");
        let state = egui::TextEdit::load_state(&bench.harness.ctx, id);
        let range = state.and_then(|state| state.cursor.char_range());
        range.map_or(0, |range| {
            let range = range.as_sorted_char_range();
            range.end.0 - range.start.0
        })
    };
    let top = |bench: &Bench| bench.area("Contenu").top();
    bench
        .harness
        .key_press_modifiers(Modifiers::COMMAND | Modifiers::CTRL, Key::Home);
    bench.harness.run();
    let start = top(&bench);
    let from = bench.area("Contenu").left_top() + vec2(60.0, 30.0);
    bench.harness.drag_at(from);
    bench.harness.run_steps(2);
    for y in [from.y + 40.0, 540.0] {
        bench.harness.hover_at(egui::pos2(from.x, y));
        bench.harness.run_steps(2);
    }
    let (first, first_top) = (selected(&bench), top(&bench));
    bench.harness.run_steps(20);
    assert!(selected(&bench) > first, "{first}");
    assert!(top(&bench) < first_top);

    bench.harness.hover_at(egui::pos2(from.x, 0.0));
    bench.harness.run_steps(200);
    assert_eq!(top(&bench), start);
    bench.harness.drop_at(egui::pos2(from.x, 0.0));
    bench.harness.run();
    let end = selected(&bench);
    bench.harness.run_steps(5);
    assert_eq!(selected(&bench), end);
}

// RG-497, RG-498 : visibles sans souris ni clavier, et rien ne bouge ensuite. La bordure de la carte
// montre où est le clavier.
#[test]
fn block_buttons_are_always_visible() {
    let count = |bench: &Bench, icon: &str| {
        let texts = bench.painted();
        texts.iter().filter(|text| *text == icon).count()
    };
    let marked_cards = |bench: &Bench| {
        let edge = bench.harness.ctx.global_style().visuals.widgets.active;
        let shapes = &bench.harness.output().shapes;
        let is_marked = |shape: &Shape| match shape {
            Shape::Rect(card) => card.stroke == edge.bg_stroke && card.rect.height() > 60.0,
            _ => false,
        };
        let cards = shapes.iter().filter(|clipped| is_marked(&clipped.shape));
        cards.count()
    };
    let mut bench = Bench::new();
    bench.paste("Token", &token_with("{}"));
    assert_eq!(marked_cards(&bench), 1);
    bench.harness.key_press(Key::Escape);
    bench.harness.remove_cursor();
    bench.harness.run();
    assert_eq!(marked_cards(&bench), 0);
    assert_eq!(count(&bench, icons::COPY), 4);
    assert_eq!(count(&bench, icons::CLIPBOARD_TEXT), 4);
    assert_eq!(count(&bench, icons::LOCK_SIMPLE_OPEN), 3);
    let place = bench.harness.get_by_label("Copier : En-tête").rect();
    let field = bench.area("En-tête");
    bench.harness.hover_at(field.center());
    bench.harness.run();
    assert_eq!(bench.harness.get_by_label("Copier : En-tête").rect(), place);
    assert_eq!(bench.area("En-tête"), field);
}

// RG-138 : tirée à l'extrême, une séparation laisse tout visible. Un double-clic la remet en place.
#[test]
fn blocks_can_be_resized_but_never_hidden() {
    let mut bench = Bench::new();
    let names = ["Token", "Signature", "En-tête", "Contenu"];
    let before = names.map(|name| bench.area(name));
    let window = Rect::from_min_size(Pos2::ZERO, vec2(870.0, 530.0));
    let between_columns = |bench: &Bench| {
        let x = (bench.area("Contenu").right() + bench.area("En-tête").left()) / 2.0;
        egui::pos2(x, 300.0)
    };
    for target in [0.0, 860.0] {
        let from = between_columns(&bench);
        bench.harness.drag_at(from);
        bench.harness.run();
        for x in [from.x + 20.0, target] {
            bench.harness.hover_at(egui::pos2(x, 300.0));
            bench.harness.run();
        }
        bench.harness.drop_at(egui::pos2(target, 300.0));
        bench.harness.run();
        for name in names {
            let area = bench.area(name);
            assert!(area.width() > 200.0 && area.height() >= 14.0, "{name}");
            assert!(window.contains_rect(area), "{name}: {area:?}");
        }
        // Le contenu a déjà la plus grande largeur possible au départ (RG-503).
        assert_eq!(bench.area("Contenu") == before[3], target > 0.0);
        // RG-502 : la hauteur du token ne se règle pas.
        assert_eq!(bench.area("Token"), before[0]);
        // RG-138 : retenue pour la prochaine ouverture.
        assert!(bench.tool().settings.sizes.content.is_some());
    }
    let at = between_columns(&bench);
    bench.click_at(at);
    bench.click_at(at);
    assert_eq!(names.map(|name| bench.area(name)), before);
}

/// Un calcul bloqué jusqu'à ce que le test le libère, ou jusqu'à son annulation.
fn stuck_worker() -> (Worker<Request, Report>, mpsc::Sender<()>) {
    let (release, released) = mpsc::channel();
    let released = Mutex::new(released);
    let worker = Worker::new(move |request, cancel: &Cancel| {
        let released = released.lock().expect("one computation at a time");
        while released.try_recv().is_err() {
            cancel.check()?;
            thread::sleep(Duration::from_millis(1));
        }
        analysis::run(request, cancel)
    });
    (worker, release)
}

// RG-146 : « Annuler » après une seconde, textes gardés, puis « Mettre à jour ». RG-43 : au journal.
#[test]
fn a_slow_computation_can_be_cancelled_and_restarted() {
    let folder = TestFolder::new();
    let (worker, release) = stuck_worker();
    let mut bench = Bench::with(worker, &folder.app_folder());
    let token = token_with(r#"{"secret-repere":1}"#);
    bench.focus("Token");
    bench.harness.event(Input::Paste(token.clone()));
    bench.harness.step();
    bench.harness.step();
    assert!(!bench.shows("Calcul en cours…"));
    // La fenêtre se réveillera seule pour l'afficher.
    assert!(bench.next_image() <= SLOW + MARGIN);
    thread::sleep(SLOW + MARGIN);
    // L'interface répond pendant ce temps.
    bench.harness.run();
    assert!(bench.shows("Calcul en cours…"));

    bench.click("Annuler");
    assert!(bench.shows("Calcul annulé"));
    assert_eq!(bench.tool().token.text(), token);
    assert_eq!(bench.tool().content.text(), "");
    assert_eq!(bench.copy("Copier : Token"), None);

    release.send(()).expect("worker is alive");
    bench.click("Mettre à jour");
    assert!(bench.tool().content.text().contains("secret-repere"));
    assert!(!bench.shows("Calcul annulé"));

    let logs = read_logs(folder.path());
    assert!(logs.contains("INFO  task cancelled tool=jwt ms="), "{logs}");
    assert!(!logs.contains("repere"), "{logs}");
}

fn read_logs(root: &Path) -> String {
    let files = fs::read_dir(root.join(LOGS)).expect("logs folder");
    files
        .map(|file| fs::read_to_string(file.expect("log file").path()).expect("readable log"))
        .collect()
}

// RG-147 : l'outil quitté abandonne son calcul, et le reprend au retour. Vingt fois de suite.
#[test]
fn leaving_the_tool_drops_the_computation_until_i_return() {
    let running = Arc::new(AtomicUsize::new(0));
    let is_released = Arc::new(AtomicBool::new(false));
    let (counter, released) = (Arc::clone(&running), Arc::clone(&is_released));
    let worker = Worker::new(move |request, cancel: &Cancel| {
        assert_eq!(counter.fetch_add(1, Ordering::SeqCst), 0, "two at once");
        let mut result = Ok(());
        while result.is_ok() && !released.load(Ordering::SeqCst) {
            thread::sleep(Duration::from_millis(1));
            result = cancel.check();
        }
        counter.fetch_sub(1, Ordering::SeqCst);
        result?;
        analysis::run(request, cancel)
    });
    let mut bench = Bench::with(worker, &AppFolder::new(None));
    bench.focus("Token");
    bench.harness.event(Input::Paste(token_with(r#"{"a":1}"#)));
    bench.harness.run();
    for _ in 0..20 {
        assert!(bench.tool().worker.waiting_for().is_some());
        bench.leave();
        bench.is_shown.set(false);
        bench.harness.run();
        assert!(bench.tool().worker.waiting_for().is_none());
        bench.is_shown.set(true);
        bench.harness.run();
    }
    is_released.store(true, Ordering::SeqCst);
    bench.settle();
    assert!(bench.tool().content.text().contains("\"a\": 1"));
    assert_eq!(running.load(Ordering::SeqCst), 0);
}

// RG-148 : un plantage affiche un message, l'appli reste ouverte et le calcul suivant réussit.
#[test]
fn a_crash_is_shown_and_can_be_retried() {
    let crashes = Mutex::new(1);
    let worker = Worker::new(
        move |request, cancel: &Cancel| -> Result<Report, Cancelled> {
            let mut left = crashes.lock().unwrap_or_else(|error| error.into_inner());
            if *left > 0 {
                *left -= 1;
                panic!("crash on purpose");
            }
            analysis::run(request, cancel)
        },
    );
    let mut bench = Bench::with(worker, &AppFolder::new(None));
    bench.paste("Token", &token_with(r#"{"a":1}"#));
    assert!(bench.shows("Une erreur inattendue a interrompu le calcul."));
    bench.click("Mettre à jour");
    assert!(!bench.shows("Une erreur inattendue"));
    assert!(bench.tool().content.text().contains("\"a\": 1"));
}

// RG-19 : la logique ne dépend pas d'egui.
#[test]
fn the_logic_does_not_use_egui() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let domain = fs::read_dir(source.join("tools/jwt/domain")).expect("readable folder");
    let mut files: Vec<_> = domain
        .map(|file| file.expect("readable entry").path())
        .collect();
    assert!(files.len() > 4, "{files:?}");
    files.push(source.join("tools/jwt/texts.rs"));
    for path in files {
        let code = fs::read_to_string(&path).expect("readable source file");
        assert!(!code.contains("egui::"), "{}", path.display());
    }
    let worker = fs::read_to_string(source.join("core/worker.rs")).expect("readable source file");
    assert!(!worker.contains("egui::"));
}

// F-20 : l'outil existe dans les deux langues.
#[test]
fn the_tool_is_translated() {
    let logger = Logger::new(&AppFolder::new(None), &Settings::default());
    let tool = JwtTool::new(Arc::new(logger), None);
    assert_eq!(tool.name(Language::French), "JWT");
    let [french, english] = Language::ALL.map(|language| tool.description(language));
    assert_ne!(french, english);
}
