//! Le bouton « Mémoire » et son panneau (RG-620 à RG-625), avec de faux outils.

use std::{cell::RefCell, rc::Rc};

use eframe::egui::{Key, accesskit::Role};
use egui_kittest::{Harness, kittest::Queryable};

use super::{
    app_test::{click_tab, open_with_tools},
    *,
};
use crate::core::{i18n::KILOBYTE, kept_data::KeptData};

const BUTTONS: [&str; 2] = [
    "Mémoire : voir et vider les données gardées par les outils",
    "Memory: view and clear the data kept by the tools",
];

#[derive(Default)]
struct Kept {
    /// La taille de « historique », puis de « copies ».
    bytes: [usize; 2],
    /// Le nombre de fois où les tailles ont été demandées.
    asked: usize,
}

struct HeavyTool(&'static str, Rc<RefCell<Kept>>);

const KEYS: [&str; 2] = ["historique", "copies"];

impl Tool for HeavyTool {
    fn icon(&self) -> &'static str {
        egui_phosphor::regular::KEY
    }
    fn name(&self, _language: Language) -> &str {
        self.0
    }
    fn description(&self, _language: Language) -> &str {
        ""
    }
    fn ui(&mut self, ui: &mut egui::Ui, _language: Language) {
        ui.label(format!("page de {}", self.0));
    }
    fn kept_data(&self, _language: Language) -> Vec<KeptData> {
        let mut kept = self.1.borrow_mut();
        kept.asked += 1;
        let data = KEYS.into_iter().zip(kept.bytes);
        let data = data.map(|(key, bytes)| KeptData {
            key,
            name: key,
            loss: "Une phrase assez longue pour prendre au moins deux lignes dans le panneau.",
            bytes,
        });
        data.collect()
    }
    fn forget(&mut self, key: &'static str) {
        let place = KEYS.iter().position(|it| *it == key);
        self.1.borrow_mut().bytes[place.expect("a known key")] = 0;
    }
}

struct Bench {
    kept: Vec<Rc<RefCell<Kept>>>,
    harness: Harness<'static, App>,
}

impl Bench {
    fn new(sizes: &[(&'static str, [usize; 2])]) -> Self {
        let kept: Vec<_> = sizes
            .iter()
            .map(|(_, bytes)| {
                Rc::new(RefCell::new(Kept {
                    bytes: *bytes,
                    asked: 0,
                }))
            })
            .collect();
        let tools = sizes
            .iter()
            .zip(&kept)
            .map(|((name, _), kept)| Box::new(HeavyTool(name, Rc::clone(kept))) as Box<dyn Tool>);
        let tools = tools.collect();
        let mut harness = open_with_tools(AppFolder::new(None), |_| tools, 900.0, Arc::default());
        harness.state_mut().notices.clear();
        harness.run_steps(2);
        Self { kept, harness }
    }

    fn click(&mut self, name: &str) {
        let button = self.harness.get_by_role_and_label(Role::Button, name);
        button.click();
        self.harness.run_steps(4);
    }

    fn has(&self, text: &str) -> bool {
        self.harness.query_all_by_label(text).next().is_some()
    }

    fn bytes(&self) -> Vec<[usize; 2]> {
        self.kept.iter().map(|kept| kept.borrow().bytes).collect()
    }
}

// RG-621, RG-622, RG-623, RG-625 : une ligne par donnée, par outil. « Vider » n'en vide qu'une, tout de suite.
#[test]
fn each_data_can_be_cleared() {
    let sizes = [
        ("Alpha", [2 * KILOBYTE, 0]),
        ("Beta", [3 * KILOBYTE, 4 * KILOBYTE]),
    ];
    let mut bench = Bench::new(&sizes);
    bench.click(BUTTONS[0]);
    for text in ["9 Ko", "2 Ko", "3 Ko", "4 Ko"] {
        assert!(bench.has(text), "{text}");
    }
    // Une donnée vide n'a pas de ligne.
    assert!(!bench.has("Vider : Alpha, copies"));
    bench.click("Vider : Beta, historique");
    assert_eq!(bench.bytes(), [[2 * KILOBYTE, 0], [0, 4 * KILOBYTE]]);
    // Le panneau reste ouvert, avec les nouvelles tailles.
    assert!(bench.has("6 Ko") && !bench.has("9 Ko"));
    assert!(!bench.has("Vider : Beta, historique"));
    bench.click("Tout vider");
    assert_eq!(bench.bytes(), [[0; 2]; 2]);
    assert!(bench.has("Rien à vider.") && bench.has("0 octet") | bench.has("0 octets"));
}

// RG-624 : panneau fermé, aucune taille n'est demandée, même en changeant de page.
#[test]
fn nothing_is_measured_while_the_panel_is_closed() {
    let mut bench = Bench::new(&[("Alpha", [5, 5])]);
    let asked = |bench: &Bench| bench.kept[0].borrow().asked;
    click_tab(&mut bench.harness, "Alpha");
    bench.harness.run_steps(10);
    assert_eq!(asked(&bench), 0);
    bench.click(BUTTONS[0]);
    assert!(asked(&bench) > 0);
    // Au repos, le panneau ouvert ne redessine rien non plus.
    assert!(bench.harness.run_ok().is_some());
    bench.harness.key_press(Key::Escape);
    bench.harness.run_steps(4);
    assert!(!bench.has("Tout vider"));
    let before = asked(&bench);
    bench.harness.run_steps(10);
    assert_eq!(asked(&bench), before);
}

// RG-620, RG-04 : à 900 pixels, avec beaucoup d'outils et dans les deux langues, rien ne sort de la fenêtre
// ni ne se touche. Au clavier aussi.
#[test]
fn the_panel_fits_and_works_with_the_keyboard() {
    for language in Language::ALL {
        let names = [
            "Alpha",
            "Un nom d'outil long",
            "Beta",
            "Gamma",
            "Delta",
            "Epsilon",
        ];
        let mut bench = Bench::new(&names.map(|name| (name, [1023 * KILOBYTE; 2])));
        bench.harness.state_mut().store.values.language = Some(language);
        bench.harness.run_steps(3);
        let texts = &language.texts().memory;
        let button = BUTTONS[Language::ALL
            .iter()
            .position(|it| *it == language)
            .expect("one")];
        let node = bench.harness.get_by_role_and_label(Role::Button, button);
        let bell = bench.harness.get_by_label("Notifications");
        assert_eq!(node.rect().right(), bell.rect().left());
        node.focus();
        bench.harness.run_steps(2);
        bench.harness.key_press(Key::Enter);
        bench.harness.run_steps(4);

        let clear_all = bench
            .harness
            .get_by_role_and_label(Role::Button, &texts.clear_all);
        let title = bench.harness.get_by_label(&texts.title).rect();
        assert!(title.right() < clear_all.rect().left() && clear_all.rect().right() <= 900.0);
        let first = texts.clear_one.replace("{tool}", "Alpha");
        let first = first.replace("{name}", KEYS[0]);
        let first = bench.harness.get_by_role_and_label(Role::Button, &first);
        assert!(first.rect().right() <= 900.0 && first.rect().top() > title.bottom());
        first.focus();
        bench.harness.run_steps(2);
        bench.harness.key_press(Key::Space);
        bench.harness.run_steps(4);
        assert_eq!(bench.bytes()[0], [0, 1023 * KILOBYTE]);
    }
}
