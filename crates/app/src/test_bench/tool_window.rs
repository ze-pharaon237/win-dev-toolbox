//! Un outil affiché seul, avec les gestes que tous les tests d'interface font. Chaque outil pose dessus
//! son propre `Bench`, pour ses gestes à lui.

use std::{
    ops::{Deref, DerefMut},
    sync::Arc,
    thread,
    time::Duration,
};

use eframe::egui::{
    Context, Event, Galley, Key, Modifiers, PointerButton, Pos2, Rect, Shape, TextStyle, Ui, Vec2,
    accesskit::Role, vec2,
};
use egui_kittest::{
    Harness, Node,
    kittest::{NodeT, Queryable},
};

use crate::ui::{style, theme};

/// La place que l'appli laisse à un outil à sa taille minimale (RG-04).
const SMALLEST: Vec2 = vec2(852.0, 508.0);

/// Ce qui est dessiné après un geste.
#[derive(Clone, Copy)]
pub enum Drawn {
    /// Jusqu'à ce que plus rien ne bouge.
    UntilStill,
    /// Pour un outil qui se redessine sans arrêt.
    Images(usize),
}

pub struct ToolWindow<T: 'static> {
    harness: Harness<'static, T>,
    drawn: Drawn,
}

/// Les choix d'un test, avant d'afficher l'outil.
pub struct WindowBuilder {
    size: Vec2,
    /// Le temps d'une image, en secondes.
    step: f32,
    drawn: Drawn,
    has_emojis: bool,
    set_up: fn(&Context),
}

impl WindowBuilder {
    pub fn new() -> Self {
        Self {
            size: SMALLEST,
            step: 0.05,
            drawn: Drawn::UntilStill,
            has_emojis: false,
            set_up: |_| {},
        }
    }

    pub fn size(self, width: f32, height: f32) -> Self {
        let size = vec2(width, height);
        Self { size, ..self }
    }

    pub fn step(self, step: f32) -> Self {
        Self { step, ..self }
    }

    pub fn drawn(self, drawn: Drawn) -> Self {
        Self { drawn, ..self }
    }

    /// Les emojis viennent d'une police de Windows, absente ici.
    pub fn with_emojis(self) -> Self {
        let has_emojis = true;
        Self { has_emojis, ..self }
    }

    pub fn set_up(self, set_up: fn(&Context)) -> Self {
        Self { set_up, ..self }
    }

    /// Affiche l'outil. `show` est appelé à chaque image, comme par l'appli.
    pub fn build<T>(self, tool: T, show: impl FnMut(&mut Ui, &mut T) + 'static) -> ToolWindow<T> {
        let mut builder = Harness::builder()
            .with_size(self.size)
            .with_step_dt(self.step)
            // Un champ qui défile vers le curseur prend quelques images de plus.
            .with_max_steps(20);
        if self.has_emojis {
            builder = builder.allow_missing_glyphs();
        }
        let set_up = self.set_up;
        let harness = builder.with_context_setup(move |ctx| {
            set_up(ctx);
            style::install(ctx);
            theme::install(ctx);
        });
        let mut window = ToolWindow {
            harness: harness.build_ui_state(show, tool),
            drawn: self.drawn,
        };
        window.draw();
        window
    }
}

// `Deref` : ce que `ToolWindow` n'a pas est cherché dans `Harness`.
impl<T> Deref for ToolWindow<T> {
    type Target = Harness<'static, T>;
    fn deref(&self) -> &Self::Target {
        &self.harness
    }
}

impl<T> DerefMut for ToolWindow<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.harness
    }
}

impl<T> ToolWindow<T> {
    pub fn into_tool(self) -> T {
        self.harness.into_state()
    }

    pub fn draw(&mut self) {
        match self.drawn {
            Drawn::UntilStill => drop(self.harness.run()),
            Drawn::Images(count) => self.harness.run_steps(count),
        }
    }

    /// Le thread de l'outil répond quand il veut.
    pub fn wait_until(&mut self, problem: &str, is_reached: impl Fn(&T) -> bool) {
        for _ in 0..5000 {
            self.harness.run_steps(1);
            if is_reached(self.harness.state()) {
                self.draw();
                return;
            }
            thread::sleep(Duration::from_millis(1));
        }
        panic!("{problem}");
    }

    /// Enfonce ou relâche un bouton de la souris, sans rien dessiner.
    pub fn press_mouse(&mut self, at: Pos2, button: PointerButton, pressed: bool) {
        self.harness.event(Event::PointerButton {
            pos: at,
            button,
            pressed,
            modifiers: Modifiers::NONE,
        });
    }

    pub fn click_with(&mut self, at: Pos2, button: PointerButton) {
        self.harness.hover_at(at);
        for pressed in [true, false] {
            self.press_mouse(at, button, pressed);
        }
        self.draw();
    }

    pub fn click_at(&mut self, at: Pos2) {
        self.click_with(at, PointerButton::Primary);
    }

    /// Le milieu de ce qui porte ce nom.
    pub fn center(&self, name: &str) -> Pos2 {
        self.harness.get_by_label(name).rect().center()
    }

    /// Le champ de ce nom, modifiable ou en lecture seule.
    pub fn field<'a>(&'a self, name: &'a str) -> Node<'a> {
        let mut nodes = self.harness.get_all_by_label(name);
        let is_field = |role| {
            matches!(
                role,
                Role::Document | Role::PasswordInput | Role::TextInput | Role::MultilineTextInput
            )
        };
        nodes
            .rfind(|node| is_field(node.accesskit_node().role()))
            .expect("a field")
    }

    pub fn area(&self, name: &str) -> Rect {
        self.field(name).rect()
    }

    pub fn focus(&mut self, name: &str) {
        let at = self.area(name).left_top() + vec2(30.0, 12.0);
        self.click_at(at);
    }

    /// Colle dans un champ, sans attendre ce que l'outil en fait.
    pub fn paste_in(&mut self, name: &str, text: &str) {
        self.focus(name);
        self.harness.event(Event::Paste(text.to_owned()));
    }

    pub fn each_shape(&self, visit: impl FnMut(&Shape)) {
        each_shape(&self.harness, visit);
    }

    /// Les rangées affichées d'un champ, de haut en bas : chacune est dessinée à part (RG-630). `text` est
    /// celui du champ. S'il est trop long, seul son début se voit.
    pub fn rows_of(&self, text: &str) -> Vec<Arc<Galley>> {
        let font = TextStyle::Monospace.resolve(&self.harness.ctx.global_style());
        let mut drawn = Vec::new();
        self.each_shape(|shape| {
            if let Shape::Text(shape) = shape
                && !shape.galley.text().is_empty()
                // Les numéros de ligne sont plus petits.
                && shape.galley.job.sections[0].format.font_id == font
            {
                drawn.push(Arc::clone(&shape.galley));
            }
        });
        // Un nom affiché ailleurs peut ressembler au début du texte : la plus longue suite est la bonne.
        let runs = (0..drawn.len()).map(|start| {
            let mut rest = text;
            let mut rows = Vec::new();
            for galley in &drawn[start..] {
                let Some(after) = rest.strip_prefix(galley.text()) else {
                    break;
                };
                rest = after.trim_start_matches(['\r', '\n']);
                rows.push(Arc::clone(galley));
            }
            rows
        });
        runs.max_by_key(Vec::len).unwrap_or_default()
    }

    /// Tous les textes vraiment dessinés, bulles comprises.
    pub fn painted(&self) -> Vec<String> {
        let mut texts = Vec::new();
        self.each_shape(|shape| {
            if let Shape::Text(text) = shape {
                texts.push(text.galley.text().to_owned());
            }
        });
        texts
    }

    /// RG-543 : sur la ligne qui passe à cette hauteur, la touche Tab va de gauche à droite. Rend le nombre
    /// d'éléments atteints.
    pub fn count_tab_stops_at(&mut self, y: f32) -> usize {
        let stops = self.tab_stops_at(y);
        let count = stops.len();
        // Elle part de l'élément qui a le clavier : un seul retour à gauche, au début de la ligne.
        let goes_back = |index: &usize| stops[(index + 1) % count].left() < stops[*index].left();
        let returns = (0..count).filter(goes_back).count();
        assert!(returns <= 1, "{stops:?}");
        count
    }

    /// Ce que la touche Tab atteint sur la ligne qui passe à cette hauteur, dans l'ordre.
    fn tab_stops_at(&mut self, y: f32) -> Vec<Rect> {
        let mut stops: Vec<Rect> = Vec::new();
        let mut first = None;
        for _ in 0..80 {
            self.harness.key_press(Key::Tab);
            self.harness.run_steps(2);
            let id = self.harness.ctx.memory(|memory| memory.focused());
            let Some(id) = id else { continue };
            if first == Some(id) {
                break;
            }
            first.get_or_insert(id);
            let focused = self
                .harness
                .ctx
                .read_response(id)
                .expect("a focused widget");
            if focused.rect.y_range().contains(y) {
                stops.push(focused.rect);
            }
        }
        stops
    }

    pub fn shows(&self, part: &str) -> bool {
        self.painted().iter().any(|text| text.contains(part))
    }
}

/// Chaque forme dessinée, même dans un groupe.
pub fn each_shape<T>(harness: &Harness<'_, T>, mut visit: impl FnMut(&Shape)) {
    fn walk(shape: &Shape, visit: &mut impl FnMut(&Shape)) {
        match shape {
            Shape::Vec(shapes) => shapes.iter().for_each(|shape| walk(shape, visit)),
            shape => visit(shape),
        }
    }
    for clipped in &harness.output().shapes {
        walk(&clipped.shape, &mut visit);
    }
}
