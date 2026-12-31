//! Ce qui se voit dans la liste et le détail : cartes, colonnes, bordures et petites fenêtres (RG-512 à
//! RG-516, RG-556 à RG-562).

use eframe::egui::{Color32, CursorIcon, Pos2, Rect, Shape, accesskit::Role, vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_phosphor::regular as icons;

use super::{Bench, button};
use crate::tools::trivy::{
    domain::bases::Base,
    fake_trivy_test::{FakeTrivy, VULNERABLE},
    *,
};

const WINDOW: Rect = Rect::from_min_max(Pos2::ZERO, Pos2::new(852.0, 508.0));

fn vulnerability(library: &str, title: &str, severity: &str) -> String {
    format!(
        "{{\"VulnerabilityID\":\"CVE-2026-0001\",\"PkgName\":\"{library}\",\"InstalledVersion\":\
         \"10.20.30\",\"FixedVersion\":\"11.22.33\",\"Severity\":\"{severity}\",\
         \"Title\":\"{title}\"}}"
    )
}

fn report_of(all: &[String]) -> String {
    let all = all.join(",");
    format!("{{\"Results\":[{{\"Vulnerabilities\":[{all}]}}]}}")
}

impl Bench {
    /// Dépose ces fichiers et les scanne.
    fn scan(&mut self, names: &[&str]) {
        for name in names {
            self.fake.project_file(name, name);
        }
        let folder = self.fake.test.path().join("projet");
        self.look_at(folder);
        let count = names.len();
        let plural = if count > 1 { "s" } else { "" };
        self.click(&format!("Scanner {count} fichier{plural}"));
        self.settle();
    }

    fn row(&self, label: &str) -> Rect {
        let row = self.harness.get_by_role_and_label(Role::Button, label);
        row.rect()
    }

    fn cursor_on(&mut self, at: Pos2) -> CursorIcon {
        self.harness.hover_at(at);
        self.harness.run_steps(3);
        self.harness.output().platform_output.cursor_icon
    }

    /// Les traits dessinés après la bordure de cet élément survolé, et qui la touchent.
    fn covered_edges(&self, area: Rect) -> usize {
        let shapes = &self.harness.output().shapes;
        let is_frame = |shape: &Shape| {
            matches!(shape, Shape::Rect(rect)
                if rect.stroke.width > 0.0 && rect.rect == area && rect.fill == Color32::TRANSPARENT)
        };
        let frame = shapes.iter().position(|shape| is_frame(&shape.shape));
        let frame = frame.expect("a border around the hovered row");
        let after = shapes[frame + 1..].iter();
        let lines = after.filter(|shape| match &shape.shape {
            Shape::LineSegment { points, stroke } => {
                let top = points[0].y - stroke.width / 2.0;
                let bottom = points[0].y + stroke.width / 2.0;
                points[0].y == points[1].y && top < area.bottom() && bottom > area.top()
            }
            _ => false,
        });
        lines.count()
    }
}

// RG-559 : la bordure de la ligne survolée est entière, même si une autre ligne la suit. La souris est une
// main sur tout ce qui se clique.
#[test]
fn the_border_of_a_hovered_row_is_whole() {
    let mut bench = Bench::new();
    bench.scan(&["demo/api/a.jar", "demo/api/b.jar", "demo/api/c.jar"]);
    for label in [
        "demo.api",
        "demo.api:latest a.jar",
        "demo.api:latest b.jar",
        "demo.api:latest c.jar",
    ] {
        let area = bench.row(label);
        let at = area.left_center() + vec2(40.0, 0.0);
        assert_eq!(bench.cursor_on(at), CursorIcon::PointingHand, "{label}");
        assert_eq!(bench.covered_edges(area), 0, "{label}");
    }
}

// RG-516, RG-562 : un fichier tient sur une ligne. Un second tag lui donne un titre, et tout est visible.
#[test]
fn a_single_file_takes_one_line() {
    let mut bench = Bench::new();
    bench.scan(&["demo/front/package-lock.json"]);
    let has_title = |bench: &Bench| {
        let title = bench
            .harness
            .query_by_role_and_label(Role::Button, "demo.front");
        title.is_some()
    };
    assert!(bench.has("front / package-lock.json") && !has_title(&bench));
    assert!(bench.has("Aucune vulnérabilité"));
    bench.harness.state_mut().tag = "1.0".to_owned();
    bench.scan(&["demo/front/package-lock.json"]);
    assert!(has_title(&bench) && !bench.has("front / package-lock.json"));
    for tag in ["latest", "1.0"] {
        bench.row(&format!("demo.front:{tag} package-lock.json"));
    }
}

// RG-562 : à la taille minimale, chaque projet d'une ligne montre son dossier et son icône.
#[test]
fn projects_of_one_line_are_distinct_in_the_smallest_window() {
    let mut bench = Bench::new();
    bench.fake.answer("scan.json", VULNERABLE);
    bench.scan(&[
        "un-dossier-au-nom-long/boutique/package-lock.json",
        "un-dossier-au-nom-long/catalogue/package-lock.json",
    ]);
    for name in ["boutique", "catalogue"] {
        let shown = format!("{name} / package-lock.json");
        let label = bench.harness.get_by_label(&shown).rect();
        assert!(WINDOW.contains_rect(label), "{label:?}");
        let icons = bench.harness.query_all_by_label(icons::SHIELD_WARNING);
        let mut icons = icons.map(|icon| icon.rect());
        let is_beside = |icon: Rect| label.y_range().contains(icon.center().y);
        assert!(icons.any(|icon| is_beside(icon) && icon.left() >= label.right()));
    }
}

// RG-556 : les trois actions, toutes en icône ou toutes en texte.
#[test]
fn the_three_actions_change_together() {
    let mut bench = Bench::new();
    bench.scan(&["demo/front/package-lock.json"]);
    let actions = [
        (icons::ARROWS_CLOCKWISE, "Tout rescanner"),
        (icons::DOWNLOAD_SIMPLE, "Tout mettre à jour"),
        (icons::TRASH, "Tout supprimer"),
    ];
    let mut widths = Vec::new();
    for width in (852..1500).step_by(36) {
        bench.harness.set_size(vec2(width as f32, 508.0));
        bench.harness.run_steps(3);
        let has = |label: &str| {
            let found = bench.harness.query_by_role_and_label(Role::Button, label);
            found.is_some_and(|found| found.rect().right() <= width as f32)
        };
        let are_texts = actions.map(|(icon, text)| has(&button(icon, text)));
        let are_icons = actions.map(|(_, text)| has(text));
        assert_eq!(are_texts, are_icons.map(|is_icon| !is_icon), "{width}");
        assert!(are_texts == [true; 3] || are_icons == [true; 3], "{width}");
        // Aucun ne recouvre l'espace occupé, ni lui le tag.
        let space = bench.harness.get_by_label(&bench.space_label()).rect();
        let tag = bench.harness.get_by_role(Role::TextInput).rect();
        assert!(tag.right() <= space.left(), "{width} {tag:?} {space:?}");
        widths.push(are_texts[0]);
    }
    assert!(!widths[0] && widths.last() == Some(&true));
}

// RG-557 : la date dans la bulle, et le bouton la signale si elle est périmée ou absente.
#[test]
fn an_outdated_base_is_signalled() {
    let mut bench = Bench::new();
    let is_signalled = |bench: &mut Bench| {
        bench.harness.state_mut().measure_space();
        bench.harness.run_steps(3);
        let buttons = bench.harness.query_all_by_label_contains(icons::WARNING);
        let mut labels = buttons.filter_map(|node| node.accesskit_node().label());
        labels.any(|label| label.contains("Espace occupé"))
            || bench.space_label().contains(icons::WARNING)
    };
    assert!(!is_signalled(&mut bench));
    assert!(!bench.has("valable jusqu'au"));
    bench.open_space();
    assert!(bench.has("valable jusqu'au"));
    bench.escape();
    bench.fake.install(Base::Vulnerabilities, -2);
    assert!(is_signalled(&mut bench));
    bench.fake.uninstall(Base::Vulnerabilities);
    assert!(is_signalled(&mut bench));
}

// RG-558 : « Inconnue » seulement si un résultat en contient. RG-515 : le détail a alors un filtre de plus,
// et rien ne sort de la fenêtre, dans les deux langues.
#[test]
fn an_unknown_severity_fits_everywhere() {
    for language in Language::ALL {
        let texts = Texts::of(language);
        let mut bench = Bench::with(FakeTrivy::new(), language);
        bench.drop_file("package-lock.json", "{}");
        bench.settle();
        assert!(!bench.has(&texts.unknown_column));
        let all = ["CRITICAL", "HIGH", "MEDIUM", "LOW", "UNKNOWN"];
        let all = all.map(|severity| vulnerability(severity, "Titre", severity));
        bench.fake.answer("scan.json", &report_of(&all));
        bench.drop_file("package-lock.json", "{}");
        bench.settle();
        assert!(bench.has(&texts.unknown_column));
        bench.open_result();
        let area = |label: &str| bench.harness.get_by_label(label).rect();
        let search = bench.harness.get_by_role(Role::SearchInput).rect();
        let unknown = area(&format!("{} 1", texts.unknown));
        let export = area(&button(icons::EXPORT, &texts.export));
        for area in [search, unknown, export] {
            assert!(WINDOW.contains_rect(area), "{area:?}");
        }
        assert!(!search.intersects(unknown) && search.width() > 125.0);
    }
}

// RG-514, RG-04 : à la taille minimale, un titre et un nom longs passent à la ligne sans toucher la version.
#[test]
fn long_names_never_touch_the_version() {
    let title = "mot ".repeat(80);
    let library = "org.exemple.un-groupe-assez-long:".repeat(4) + "fin";
    let all = [vulnerability(&library, title.trim(), "HIGH")];
    let mut bench = Bench::new();
    bench.fake.answer("scan.json", &report_of(&all));
    bench.drop_file("package-lock.json", "{}");
    bench.settle();
    bench.open_result();
    let lines = bench.detail().lines().collect::<Vec<_>>();
    assert_eq!(lines.len(), 2, "{lines:?}");
    let opened = bench.tool().opened.as_ref().expect("a result");
    let text = opened.libraries();
    // Depuis le début du détail : la version de la bibliothèque, puis celle de la vulnérabilité.
    let installed = text.area_of("10.20.30").left();
    let width = WINDOW.width();
    for (piece, limit) in [(&*library, installed), (title.trim(), width - 80.0)] {
        let letters = text.letters_of(piece);
        let right = letters
            .iter()
            .map(|letter| letter.right())
            .fold(0.0, f32::max);
        assert!(right < limit, "{right} {limit}");
        let (first, last) = (letters[0], letters[letters.len() - 1]);
        assert!(last.top() > first.top() + 10.0, "{piece}");
    }
}

// RG-512 : la carte est coupée par le défilement, et le reste de la page ne bouge pas.
#[test]
fn the_detail_scrolls_under_its_bar() {
    let all: Vec<_> = (0..60)
        .map(|number| vulnerability(&format!("demo-{number:02}"), "Titre", "HIGH"))
        .collect();
    let mut bench = Bench::new();
    bench.fake.answer("scan.json", &report_of(&all));
    bench.drop_file("package-lock.json", "{}");
    bench.settle();
    bench.open_result();
    let back = button(icons::ARROW_LEFT, "Retour");
    let before = bench.row(&back);
    let first = bench.area_of("demo-00");
    bench.harness.hover_at(first.center());
    bench.harness.event(eframe::egui::Event::MouseWheel {
        unit: eframe::egui::MouseWheelUnit::Point,
        delta: vec2(0.0, -300.0),
        phase: eframe::egui::TouchPhase::Move,
        source: eframe::egui::MouseWheelSource::Wheel,
        modifiers: Default::default(),
    });
    bench.harness.run_steps(20);
    assert!(bench.area_of("demo-00").top() < first.top() - 200.0);
    assert_eq!(bench.row(&back), before);
    bench.click(&back);
    assert!(bench.tool().opened.is_none());
}
