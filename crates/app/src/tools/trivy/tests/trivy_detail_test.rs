//! Le détail d'un résultat, la sélection à la souris et l'export CSV (F-55, F-56, F-61).

use std::fs;

use eframe::egui::{
    CursorIcon, Event as Input, Key, Modifiers, OutputCommand, PointerButton, Pos2, Rect, Shape,
    TextEdit, accesskit::Role, vec2,
};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_phosphor::regular as icons;

use super::{Bench, button};
use crate::tools::trivy::{
    domain::results::{
        csv_export::{Column, Separator},
        library_groups::FixScope,
    },
    fake_trivy_test::{FakeTrivy, VULNERABLE},
    ui::result_block::library_list,
    *,
};

const LINK: &str = "https://avd.aquasec.com/nvd/cve-2020-8203";

/// Le bouton de la barre.
fn export() -> String {
    button(icons::EXPORT, "Exporter…")
}

/// Trois bibliothèques : plusieurs branches corrigées, des gravités mélangées, et une sans correctif.
pub fn report() -> String {
    let one = |id: u32, library: &str, installed: &str, fixed: &str, severity: &str| {
        format!(
            "{{\"VulnerabilityID\":\"CVE-{id}\",\"PkgName\":\"{library}\",\"InstalledVersion\":\
             \"{installed}\",\"FixedVersion\":\"{fixed}\",\"Severity\":\"{severity}\",\"Title\":\
             \"Titre {id}\",\"PrimaryURL\":\"https://exemple.test/{id}\",\"Description\":\
             \"Première ligne {id}.\\nSeconde ligne {id}.\",\"PublishedDate\":\
             \"2026-01-02T03:04:05Z\",\"DataSource\":{{\"Name\":\"Base {id}\"}}}}"
        )
    };
    let all = [
        one(1, "tomcat", "10.1.1", "11.0.2, 10.1.9", "CRITICAL"),
        one(2, "tomcat", "10.1.1", "10.1.10", "HIGH"),
        one(3, "ancienne", "1.0", "", "MEDIUM"),
        one(4, "autre", "2.0", "2.1", "MEDIUM"),
        one(5, "tomcat", "10.1.1", "", "LOW"),
    ];
    format!(
        "{{\"Results\":[{{\"Vulnerabilities\":[{}]}}]}}",
        all.join(",")
    )
}

impl Bench {
    /// Tel qu'il s'ouvre (RG-561).
    pub fn open_folded(content: &str) -> Self {
        let mut bench = Self::new();
        bench.fake.answer("scan.json", content);
        bench.drop_file("gradle.lockfile", "");
        bench.settle();
        bench.open_result();
        bench
    }

    pub fn open_report(content: &str) -> Self {
        let mut bench = Self::open_folded(content);
        if bench.is_folded() {
            bench.click("Tout déplier");
        }
        bench
    }

    pub fn is_folded(&self) -> bool {
        let opened = self.tool().opened.as_ref();
        opened.is_some_and(|opened| opened.libraries().are_all_folded())
    }

    /// Où est ce texte du détail, à l'écran.
    pub fn area_of(&self, piece: &str) -> Rect {
        let opened = self.tool().opened.as_ref().expect("a result");
        let fields = self.harness.query_all_by_role(Role::MultilineTextInput);
        let field = fields.last().expect("the detail").rect();
        let area = opened.libraries().area_of(piece);
        area.translate(field.min.to_vec2())
    }

    pub fn click_text(&mut self, piece: &str) {
        let at = self.area_of(piece).center();
        self.click_at(at, PointerButton::Primary);
        self.rest();
    }

    pub fn click_at(&mut self, at: Pos2, button: PointerButton) {
        self.harness.event(Input::PointerMoved(at));
        for pressed in [true, false] {
            self.harness.event(Input::PointerButton {
                pos: at,
                button,
                pressed,
                modifiers: Modifiers::NONE,
            });
        }
    }

    /// Assez de temps pour que le clic suivant ne soit pas un double clic.
    pub fn rest(&mut self) {
        self.harness.run_steps(12);
    }

    pub fn press(&mut self, key: Key) {
        self.harness.key_press(key);
        self.harness.run_steps(2);
    }

    /// Ce qui est copié pendant ces quelques images.
    pub fn copied(&mut self, act: impl FnOnce(&mut Self)) -> Vec<String> {
        act(self);
        let mut copied = Vec::new();
        for _ in 0..12 {
            self.harness.step();
            let commands = &self.harness.output().platform_output.commands;
            copied.extend(commands.iter().filter_map(|command| match command {
                OutputCommand::CopyText(text) => Some(text.clone()),
                _ => None,
            }));
        }
        copied
    }

    pub fn selection(&self) -> String {
        let state = TextEdit::load_state(&self.harness.ctx, library_list::id());
        let range = state.and_then(|state| state.cursor.char_range());
        range.map_or(String::new(), |range| {
            range.slice_str(self.detail()).to_owned()
        })
    }

    pub fn lines(&self) -> Vec<&str> {
        self.detail().lines().collect()
    }

    /// Choisit l'emplacement et exporte.
    pub fn export_to(&mut self, file: &Path) {
        *self.picked.lock().expect("not poisoned") = Some(file.to_owned());
        self.click(&export());
        self.click("Exporter…");
        self.wait_until("never exported", |tool| tool.exporting.is_none());
    }
}

// RG-270, RG-271, RG-514, RG-561 : tout est replié à l'ouverture, la plus grave en premier, avec les
// versions à installer. Puis déplier, replier et `Échap`.
#[test]
fn libraries_are_folded_and_closed() {
    let mut bench = Bench::open_folded(&report());
    let expected = [
        "Critique  tomcat  1 sans correctif  10.1.1 ->  10.1.10  3 CVE",
        "CVE-1  Titre 1  10.1.9",
        "CVE-2  Titre 2  10.1.10",
        "CVE-5  Titre 5  sans correctif",
        "Moyenne  ancienne  1.0  sans correctif  1 CVE",
        "CVE-3  Titre 3  sans correctif",
        "Moyenne  autre  2.0 ->  2.1  1 CVE",
        "CVE-4  Titre 4  2.1",
    ];
    assert_eq!(bench.lines(), [expected[0], expected[4], expected[6]]);
    bench.click("Tout déplier");
    assert_eq!(bench.lines(), expected);
    bench.click_text("tomcat");
    assert_eq!(bench.lines().len(), 5);
    assert!(!bench.detail().contains("CVE-1"));
    bench.click_text("tomcat");
    assert_eq!(bench.lines(), expected);
    bench.click("Tout replier");
    assert_eq!(bench.lines(), [expected[0], expected[4], expected[6]]);
    bench.click("Tout déplier");
    assert_eq!(bench.lines(), expected);
    bench.escape();
    assert!(bench.tool().opened.is_none());
}

// RG-272, RG-309 : les nombres suivent le filtre, et la version suit le réglage.
#[test]
fn severities_are_filtered() {
    let mut bench = Bench::open_report(&report());
    // RG-555 : la phrase est au survol de la version.
    let help = |bench: &mut Bench| {
        let version = bench.area_of("10.1.1 ->  10.1").right_center();
        bench.harness.hover_at(version - vec2(4.0, 0.0));
        bench.harness.run_steps(3);
    };
    assert!(!bench.has("corrige les vulnérabilités affichées"));
    help(&mut bench);
    assert!(bench.has("corrige les vulnérabilités affichées"));
    bench.click("Haute 1");
    let tomcat = |bench: &Bench| bench.lines()[0].to_owned();
    assert_eq!(
        tomcat(&bench),
        "Critique  tomcat  1 sans correctif  10.1.1 ->  10.1.9  2 CVE"
    );
    bench.settings().proposed_version = FixScope::All;
    help(&mut bench);
    assert!(bench.has("même masquées"));
    assert_eq!(
        tomcat(&bench),
        "Critique  tomcat  1 sans correctif  10.1.1 ->  10.1.10  2 CVE"
    );
    bench.click("Haute 1");
    assert!(tomcat(&bench).ends_with("3 CVE"));
    for name in ["Critique 1", "Haute 1", "Moyenne 2", "Basse 1"] {
        bench.click(name);
    }
    assert!(bench.has("Toutes les gravités sont masquées"));
    let label = export();
    let export = bench.harness.get_by_label(&label);
    assert!(export.accesskit_node().is_disabled());
}

// RG-273 : déplier une vulnérabilité, puis copier son lien. Le message s'efface seul.
#[test]
fn a_vulnerability_is_unfolded_and_its_link_copied() {
    let mut bench = Bench::open_report(&report());
    let copied = bench.copied(|bench| bench.click_text("Titre 1"));
    assert!(copied.is_empty());
    let details = "Première ligne 1.\nSeconde ligne 1.\nVersions corrigées : 11.0.2, 10.1.9 · \
                   Source : Base 1 · Publiée le 02/01/2026\n";
    assert!(bench.detail().contains(details), "{}", bench.detail());
    // Un texte déplié se lit : un clic ne le referme pas.
    bench.click_text("Seconde ligne 1");
    assert!(bench.detail().contains(details));

    let before = bench.detail().to_owned();
    let at = bench.area_of("CVE-1").center();
    let copied = bench.copied(|bench| bench.click_at(at, PointerButton::Primary));
    assert_eq!(copied, ["https://exemple.test/1"]);
    assert_eq!(bench.detail(), before);
    assert!(bench.has("Lien copié"));
    bench.harness.run_steps(70);
    assert!(!bench.has("Lien copié"));
    bench.click_text("Titre 1");
    assert!(!bench.detail().contains("Seconde ligne 1"));
}

// RG-281 : d'une ligne à l'autre, puis `Ctrl` + `C` et le clic droit. Rien n'est replié, aucun lien copié.
#[test]
fn text_is_selected_across_lines() {
    let mut bench = Bench::open_report(&report());
    let before = bench.detail().to_owned();
    // De l'identifiant d'une ligne à la bibliothèque de la suivante : les deux se cliquent.
    let (from, to) = (bench.area_of("CVE-5"), bench.area_of("ancienne"));
    let copied = bench.copied(|bench| {
        bench.harness.drag_at(from.left_center());
        bench.harness.run_steps(2);
        bench.harness.hover_at(to.right_center());
        bench.harness.run_steps(2);
        bench.harness.drop_at(to.right_center());
        bench.harness.run_steps(2);
    });
    let expected = "CVE-5  Titre 5  sans correctif\nMoyenne  ancienne";
    assert_eq!(bench.selection(), expected);
    assert!(copied.is_empty() && !bench.has("Lien copié"));
    assert_eq!(bench.detail(), before);
    assert_eq!(
        bench.copied(|bench| bench.harness.event(Input::Copy)),
        [expected]
    );

    // Un clic droit sur la sélection la garde.
    let inside = bench.area_of("Titre 5").center();
    bench.click_at(inside, PointerButton::Secondary);
    bench.harness.run_steps(4);
    let copied = bench.copied(|bench| bench.harness.get_by_label("Copier").click());
    assert_eq!(copied, [expected]);
    assert_eq!(bench.selection(), expected);
    assert_eq!(bench.detail(), before);
}

// RG-312 : la sélection reste entière quand son début sort de l'écran, et fait défiler le détail.
#[test]
fn a_long_selection_scrolls_the_detail() {
    let one = |id: usize| {
        format!(
            "{{\"VulnerabilityID\":\"CVE-{id:03}\",\"PkgName\":\"a\",\"InstalledVersion\":\"1\"}}"
        )
    };
    let all: Vec<_> = (0..200).map(one).collect();
    let content = format!(
        "{{\"Results\":[{{\"Vulnerabilities\":[{}]}}]}}",
        all.join(",")
    );
    let mut bench = Bench::open_report(&content);
    let from = bench.area_of("CVE-001").left_center();
    bench.harness.drag_at(from);
    bench.harness.run_steps(2);
    bench.harness.hover_at(Pos2::new(from.x + 200.0, 700.0));
    bench.harness.run_steps(200);
    bench.harness.drop_at(Pos2::new(from.x + 200.0, 700.0));
    bench.harness.run_steps(3);
    assert!(bench.area_of("CVE-001").bottom() < 0.0);
    let selection = bench.selection();
    assert!(selection.starts_with("CVE-001") && selection.contains("CVE-199"));
}

// RG-312 : au clavier, `Entrée` replie, déplie, ou copie le lien depuis l'identifiant.
#[test]
fn the_detail_is_used_with_the_keyboard() {
    let mut bench = Bench::open_report(&report());
    let ctx = bench.harness.ctx.clone();
    ctx.memory_mut(|memory| memory.request_focus(library_list::id()));
    bench.harness.run_steps(2);
    bench.press(Key::ArrowDown);
    bench.press(Key::Enter);
    assert!(bench.detail().contains("Première ligne 1"));
    bench.press(Key::Enter);
    assert!(!bench.detail().contains("Première ligne 1"));
    bench.press(Key::ArrowRight);
    // L'appui seul : sinon, la copie est dans une image que le banc ne montre pas.
    let copied = bench.copied(|bench| {
        bench.harness.event(Input::Key {
            key: Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        });
    });
    assert_eq!(copied, ["https://exemple.test/1"]);
    bench.press(Key::ArrowUp);
    bench.press(Key::Enter);
    assert!(!bench.detail().contains("CVE-1"));
}

// RG-284 : ouvrir un second résultat, ou fermer le détail, libère le premier.
#[test]
fn only_one_result_stays_in_memory() {
    let mut bench = Bench::open_report(&report());
    let weak = |bench: &Bench| {
        let opened = bench.tool().opened.as_ref().expect("a result");
        Arc::downgrade(opened.report().expect("read"))
    };
    let first = weak(&bench);
    bench.escape();
    assert!(first.upgrade().is_none());
    bench.open_result();
    let second = weak(&bench);
    let id = {
        let scans = bench.tool().scans.clone().expect("a list");
        let list = scans.list();
        list.entries()[0].id
    };
    let ui = Ui::new(
        bench.harness.ctx.clone(),
        eframe::egui::Id::unique("test"),
        eframe::egui::UiBuilder::new(),
    );
    let texts = Texts::of(Language::French);
    let open = ui::actions::Action::OpenResult(id);
    bench.harness.state_mut().act(&ui, texts, open);
    assert!(second.upgrade().is_none());
}

// RG-274, RG-308, RG-315 : visibles, dans l'ordre affiché, groupes repliés compris. Mes choix sont retenus.
#[test]
fn visible_vulnerabilities_are_exported() {
    let mut bench = Bench::open_report(&report());
    bench.click("Haute 1");
    bench.click("Tout replier");
    let file = bench.fake.test.path().join("export.csv");
    bench.export_to(&file);
    assert!(bench.has("Export terminé : export.csv"));
    // Il reste affiché, jusqu'à la fermeture du détail.
    bench.harness.run_steps(200);
    assert!(bench.has("Export terminé : export.csv"));
    let read = || fs::read_to_string(&file).expect("written");
    let titles = "Vulnérabilité;Gravité;Bibliothèque;Version installée;Version proposée;Titre;Lien";
    let expected = [
        titles,
        "CVE-1;Critique;tomcat;10.1.1;10.1.9;Titre 1;https://exemple.test/1",
        "CVE-5;Basse;tomcat;10.1.1;;Titre 5;https://exemple.test/5",
        "CVE-3;Moyenne;ancienne;1.0;;Titre 3;https://exemple.test/3",
        "CVE-4;Moyenne;autre;2.0;2.1;Titre 4;https://exemple.test/4",
    ];
    assert_eq!(read(), format!("\u{feff}{}\r\n", expected.join("\r\n")));

    // D'autres colonnes, et la virgule.
    bench.click(&export());
    assert!(bench.has("4 vulnérabilités affichées"));
    let names = [
        "Gravité",
        "Bibliothèque",
        "Version installée",
        "Titre",
        "Lien",
    ];
    for name in names.into_iter().chain(["Statut", "Virgule"]) {
        bench.harness.get_by_label(name).click();
        bench.harness.run_steps(2);
    }
    *bench.picked.lock().expect("not poisoned") = Some(file.clone());
    bench.click("Exporter…");
    bench.wait_until("never exported", |tool| tool.exporting.is_none());
    assert!(
        read().starts_with("\u{feff}Vulnérabilité,Version proposée,Statut\r\nCVE-1,10.1.9,\r\n")
    );
    let kept = [Column::Id, Column::Proposed, Column::Status];
    assert_eq!(bench.settings().export_columns, kept);
    assert_eq!(bench.settings().export_separator, Separator::Comma);
    assert!(bench.harness.state_mut().changed_settings().is_some());
}

// RG-274, RG-276 : annuler dans l'appli, puis dans la fenêtre de Windows. Sans colonne, rien ne part.
#[test]
fn an_export_can_be_abandoned() {
    let mut bench = Bench::open_report(&report());
    let export = export();
    bench.click(&export);
    bench.harness.get_by_label("Virgule").click();
    bench.harness.run_steps(2);
    bench.click("Annuler");
    assert_eq!(bench.settings().export_separator, Separator::Semicolon);
    bench.click(&export);
    bench.click("Exporter…");
    bench.wait_until("never closed", |tool| tool.exporting.is_none());
    assert!(!bench.has("Export terminé") && !bench.has("L'export a échoué"));

    bench.settings().export_columns = vec![Column::Id];
    bench.click(&export);
    let checkbox = Role::CheckBox;
    let id = bench
        .harness
        .get_by_role_and_label(checkbox, "Vulnérabilité");
    id.click();
    bench.harness.run_steps(2);
    assert!(bench.has("Cocher au moins une colonne"));
    bench.click("Exporter…");
    assert!(bench.tool().question.is_some() && bench.tool().exporting.is_none());
}

// RG-276 : le message, pas de fichier incomplet, et l'ancien fichier du même nom reste entier.
#[test]
fn a_failed_export_leaves_nothing() {
    let mut bench = Bench::open_report(&report());
    // Un dossier du même nom : l'écriture réussit à côté, puis le remplacement échoue.
    let folder = bench.fake.test.path().join("exports");
    let file = folder.join("export.csv");
    fs::create_dir_all(file.join("occupé")).expect("folder created");
    bench.export_to(&file);
    assert!(bench.has("L'export a échoué"));
    let left = fs::read_dir(&folder).expect("readable").count();
    assert_eq!(left, 1);
    assert!(file.join("occupé").exists());
    // Le suivant réussit, et le message disparaît.
    bench.export_to(&folder.join("autre.csv"));
    assert!(bench.has("Export terminé") && !bench.has("L'export a échoué"));
}

// RG-276 : le nom proposé convient à Windows.
#[test]
fn the_proposed_name_is_valid() {
    let name = ui::result_block::export_dialog::file_name("demo.a?b:1.0", "api.jar");
    assert_eq!(name, "demo.a-b-1.0-api.jar");
}

// RG-04 : à la taille minimale, dans les deux langues, avec une vraie réponse de Trivy.
#[test]
fn the_detail_and_the_export_fit_in_the_smallest_window() {
    let window = Rect::from_min_size(Pos2::ZERO, vec2(852.0, 508.0));
    for language in Language::ALL {
        let mut bench = Bench::with(FakeTrivy::new(), language);
        let texts = Texts::of(language);
        bench.fake.answer("scan.json", VULNERABLE);
        bench.drop_file("package-lock.json", "{}");
        bench.settle();
        bench.open_result();
        let area = |bench: &Bench, text: &str| {
            let mut found = bench.harness.query_all_by_label_contains(text);
            found.next().unwrap_or_else(|| panic!("no {text}")).rect()
        };
        let low = area(&bench, &format!("{} ", texts.low));
        let search = bench.harness.get_by_role(Role::SearchInput).rect();
        assert!(low.right() < search.left(), "{low:?} {search:?}");
        let fold = area(&bench, &texts.unfold_all);
        assert!(search.width() > 125.0 && search.right() < fold.left());
        bench.click(&texts.unfold_all);
        // Chaque ligne tient dans la largeur, et la flèche existe dans la police.
        for line in bench.detail().lines() {
            assert!(bench.area_of(line).right() <= window.right(), "{line}");
        }
        bench.click(&button(icons::EXPORT, &texts.export));
        for column in Column::ALL {
            let name = texts.column(column);
            let boxes = bench.harness.query_all_by_role(Role::CheckBox);
            let mut boxes =
                boxes.filter(|node| node.accesskit_node().label().as_deref() == Some(name));
            let area = boxes.next().expect("a column").rect();
            assert!(window.contains_rect(area), "{name} {area:?}");
        }
        for text in [&*texts.semicolon, &*texts.comma, &*texts.export] {
            assert!(window.contains_rect(area(&bench, text)), "{text}");
        }
    }
}

// RG-314 : un triangle devant chaque ligne qui se déplie, qui se clique aussi, et la main au survol.
#[test]
fn unfoldable_lines_are_marked() {
    let mut bench = Bench::open_report(&report());
    let carets = |bench: &Bench| {
        let shapes = bench.harness.output().shapes.iter();
        let texts = shapes.filter_map(|shape| match &shape.shape {
            Shape::Text(text) => Some(text.galley.text().to_owned()),
            _ => None,
        });
        let texts: Vec<_> = texts.collect();
        let count = |icon: &str| texts.iter().filter(|text| *text == icon).count();
        (count(icons::CARET_DOWN), count(icons::CARET_RIGHT))
    };
    // Trois bibliothèques ouvertes, cinq vulnérabilités fermées.
    let before = carets(&bench);
    let title = bench.area_of("Titre 1");
    let line = bench.area_of("CVE-1");
    let caret = Pos2::new(line.left() - 32.0, line.center().y);
    bench.click_at(caret, PointerButton::Primary);
    bench.rest();
    assert!(bench.detail().contains("Première ligne 1"));
    assert_eq!(carets(&bench), (before.0 + 1, before.1 - 1));
    let cursor = |bench: &mut Bench, at: Pos2| {
        bench.harness.hover_at(at);
        bench.harness.run_steps(2);
        bench.harness.output().platform_output.cursor_icon
    };
    assert_eq!(cursor(&mut bench, title.center()), CursorIcon::PointingHand);
    let details = bench.area_of("Seconde ligne 1").center();
    assert_eq!(cursor(&mut bench, details), CursorIcon::Text);
}

// Une vraie réponse : le lien est celui de Trivy, et la bibliothèque la plus grave est en premier.
#[test]
fn a_real_report_is_detailed() {
    let mut bench = Bench::open_report(VULNERABLE);
    assert!(bench.detail().contains("lodash  4.17.15 ->  "));
    let at = bench.area_of("CVE-2020-8203").center();
    let copied = bench.copied(|bench| bench.click_at(at, PointerButton::Primary));
    assert_eq!(copied, [LINK]);
}
