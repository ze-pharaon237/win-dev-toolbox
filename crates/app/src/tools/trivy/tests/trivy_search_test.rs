//! La recherche dans un résultat et les titres allégés (RG-553, RG-554, RG-561).

use std::fs;

use eframe::egui::{Event as Input, Key, Modifiers, Shape, accesskit::Role, vec2};
use egui_kittest::kittest::{NodeT, Queryable};

use super::{Bench, trivy_detail_test::report};
use crate::{
    tools::trivy::{Texts, themes},
    ui::theme,
};

const TOMCAT: &str = "Critique  tomcat  1 sans correctif  10.1.1 ->  10.1.10  1 CVE";

impl Bench {
    fn search(&mut self, text: &str) {
        self.clear();
        self.harness.get_by_role(Role::SearchInput).focus();
        self.harness.run_steps(2);
        self.harness.event(Input::Text(text.to_owned()));
        self.harness.run_steps(3);
    }

    fn clear(&mut self) {
        if !self.searched().is_empty() {
            self.harness.get_by_role(Role::SearchInput).focus();
            self.harness.run_steps(2);
            self.escape();
        }
    }

    fn searched(&self) -> String {
        let field = self.harness.get_by_role(Role::SearchInput);
        field.accesskit_node().value().unwrap_or_default()
    }

    /// Combien de fonds de cette couleur sont derrière le texte du détail.
    fn highlights(&self) -> usize {
        let mark = theme::tool_color(&self.harness.ctx.global_style().visuals, themes::FOUND);
        let shapes = self.harness.output().shapes.iter();
        let galleys = shapes.filter_map(|shape| match &shape.shape {
            Shape::Text(text) => Some(&text.galley),
            _ => None,
        });
        let rows = galleys.flat_map(|galley| &galley.rows);
        let vertices = rows.flat_map(|row| &row.visuals.mesh.vertices);
        vertices.filter(|vertex| vertex.color == mark).count()
    }
}

fn vulnerability(id: &str, library: &str, title: &str) -> String {
    format!(
        "{{\"VulnerabilityID\":\"{id}\",\"PkgName\":\"{library}\",\"InstalledVersion\":\"1.0\",\
         \"FixedVersion\":\"1.1\",\"Severity\":\"HIGH\",\"Title\":\"{title}\"}}"
    )
}

fn report_of(all: &[String]) -> String {
    let all = all.join(",");
    format!("{{\"Results\":[{{\"Vulnerabilities\":[{all}]}}]}}")
}

// RG-553 : par identifiant, titre et bibliothèque, sans les majuscules. La version à installer ne change pas.
#[test]
fn vulnerabilities_are_searched() {
    let mut bench = Bench::open_folded(&report());
    assert_eq!(bench.highlights(), 0);
    for text in ["cve-1", "TITRE 1"] {
        bench.search(text);
        assert!(bench.has("1 affichées sur 5"), "{text}");
        let lines = bench.lines();
        let expected = ["CVE-1  Titre 1  10.1.9"];
        assert_eq!(lines[1..], expected, "{text}");
        assert_eq!(lines[0], TOMCAT.replace("1 sans correctif  ", ""));
        assert!(bench.highlights() > 0);
    }
    bench.search("Tomc");
    assert_eq!(bench.lines().len(), 4);
    assert!(bench.lines()[0].ends_with("10.1.10  3 CVE"));

    // Avec le filtre : il décide seul de la version.
    bench.click("Haute 1");
    assert_eq!(bench.lines().len(), 3);
    assert!(bench.lines()[0].contains("->  10.1.9  2 CVE"));
    bench.search("titre 5");
    assert!(bench.lines()[0].contains("->  10.1.9  1 CVE"));

    bench.search("rien de tel");
    assert!(bench.has("Aucune vulnérabilité ne correspond"));
    assert_eq!(bench.searched(), "rien de tel");
}

// RG-553, RG-274 : l'export contient ce qui est affiché.
#[test]
fn the_export_follows_the_search() {
    let mut bench = Bench::open_folded(&report());
    bench.click("Critique 1");
    bench.search("tomcat");
    let file = bench.fake.test.path().join("export.csv");
    bench.export_to(&file);
    let text = fs::read_to_string(&file).expect("written");
    let ids = text.lines().skip(1).map(|line| line.split(';').next());
    let ids: Vec<_> = ids.flatten().collect();
    assert_eq!(ids, ["CVE-2", "CVE-5"]);
}

// RG-561 : tout ce qui est trouvé est déplié. Effacée, chaque bibliothèque revient comme avant.
#[test]
fn a_search_does_not_change_what_is_folded() {
    let mut bench = Bench::open_folded(&report());
    bench.click_text("autre");
    let before = bench.lines().join("\n");
    assert_eq!(before.lines().count(), 4);
    bench.search("titre");
    assert_eq!(bench.lines().len(), 8);
    // Replier pendant la recherche ne vaut que pour elle.
    bench.click_text("tomcat");
    assert_eq!(bench.lines().len(), 5);
    bench.click("Tout replier");
    assert_eq!(bench.lines().len(), 3);
    bench.escape();
    assert_eq!(bench.lines().join("\n"), before);
    bench.search("titre");
    assert_eq!(bench.lines().len(), 8);
}

// RG-515, RG-553 : `Échap` ferme la question, puis efface la recherche, puis revient à la liste.
#[test]
fn escape_clears_the_search_first() {
    let mut bench = Bench::open_folded(&report());
    bench
        .harness
        .key_press_modifiers(Modifiers::COMMAND, Key::F);
    bench.harness.run_steps(3);
    let field = bench.harness.get_by_role(Role::SearchInput);
    assert!(field.is_focused());
    bench.search("titre 1");
    let export = super::button(egui_phosphor::regular::EXPORT, "Exporter…");
    bench.click(&export);
    assert!(bench.tool().question.is_some());
    bench.escape();
    assert!(bench.tool().question.is_none());
    assert_eq!(bench.searched(), "titre 1");
    bench.escape();
    assert_eq!(bench.searched(), "");
    assert!(bench.tool().opened.is_some());
    bench.escape();
    assert!(bench.tool().opened.is_none());
    // Un autre résultat s'ouvre sans l'ancienne recherche.
    bench.open_result();
    assert_eq!(bench.searched(), "");
}

// RG-554 : sans les noms répétés, entier au survol. RG-553 : ce qui est cherché se voit toujours.
#[test]
fn a_title_does_not_repeat_its_library() {
    let whole = "vite: vite-plus: Vite: Remote code";
    let mut bench = Bench::open_report(&report_of(&[
        vulnerability("CVE-1", "vite", whole),
        vulnerability("CVE-2", "vite", "Autre titre"),
    ]));
    assert_eq!(bench.lines()[1], "CVE-1  Remote code  1.1");
    assert!(!bench.has(whole));
    let title = bench.area_of("Remote code").center();
    bench.harness.hover_at(title);
    bench.harness.run_steps(3);
    assert!(bench.has(whole));

    bench.search("vite-plus");
    assert_eq!(bench.lines()[1..], [format!("CVE-1  {whole}  1.1")]);
    assert!(bench.highlights() > 0);
    bench.search("remote");
    assert_eq!(bench.lines()[1], "CVE-1  Remote code  1.1");

    // L'export garde le titre entier.
    let file = bench.fake.test.path().join("export.csv");
    bench.export_to(&file);
    let text = fs::read_to_string(&file).expect("written");
    assert!(text.contains(whole), "{text}");
}

// RG-553 : surligné aussi quand le titre passe à la ligne au milieu de ce qui est cherché.
#[test]
fn a_match_on_two_lines_is_highlighted() {
    let title = "mot ".repeat(60);
    let title = title.trim();
    let mut bench = Bench::open_report(&report_of(&[vulnerability("CVE-1", "a", title)]));
    let one_line = bench.area_of("CVE-1").height();
    assert!(bench.area_of(title).height() > 1.5 * one_line);
    bench.search(title);
    // Un fond par ligne au moins, chacun avec ses quatre coins.
    assert!(bench.highlights() >= 8);
    assert!(bench.detail().contains(title));
}

// RG-513 : le nom de la gravité au survol du point.
#[test]
fn a_dot_tells_its_severity() {
    let mut bench = Bench::open_report(&report());
    let low = Texts::of(crate::core::i18n::Language::French).low.clone();
    let count = |bench: &Bench| bench.harness.query_all_by_label(&low).count();
    let before = count(&bench);
    let id = bench.area_of("CVE-5");
    bench.harness.hover_at(id.left_center() - vec2(12.0, 0.0));
    bench.harness.run_steps(3);
    assert_eq!(count(&bench), before + 1);
    bench.harness.hover_at(id.center());
    bench.harness.run_steps(3);
    assert_eq!(count(&bench), before);
}
