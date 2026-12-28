//! L'outil JWT (docs/cadrage/02-jwt.md) : lire, modifier, signer et vérifier un token.
//! La logique est dans `domain/`, sans egui (RG-19), et l'affichage dans `ui/`.

use std::{sync::Arc, time::Duration};

use chrono::{DateTime, Utc};
use eframe::egui::{Id, Key, Modifiers, Ui};

use self::{
    domain::{
        algorithm::{Algorithm, Named},
        analysis::{self, ContentKind, Edited, Report, Request, Text},
        dates::{self, DateValue, Lifetime, Validity},
        secret::{Encoding, Secret},
    },
    texts::{MEGABYTE, Texts},
    ui::{
        actions::{Action, Copy, Need},
        text_field::TextField,
    },
};
use super::Tool;
use crate::{
    core::{
        i18n::Language,
        logger::{Event, Logger, TaskEnd},
        worker::{Outcome, Worker},
    },
    ui::components::splitter::{Direction, Splitter},
};

mod domain;
mod texts;
mod ui;

#[cfg(test)]
#[path = "jwt_test.rs"]
mod jwt_test;

/// RG-100 : la valeur par défaut. Elle se choisira dans les réglages à la livraison 3.
const PASTE_LIMIT: usize = MEGABYTE;
/// RG-146 : avant ce délai, un calcul ne se voit pas. RG-43 : ni ne se note au journal.
const SLOW: Duration = Duration::from_secs(1);
/// RG-129 : la valeur par défaut, en secondes. Elle se choisira dans les réglages à la livraison 3.
const DELAY: f64 = 0.3;
/// La fenêtre se réveille juste après la seconde, jamais juste avant.
const MARGIN: Duration = Duration::from_millis(20);

type Clock = Box<dyn Fn() -> DateTime<Utc>>;

/// Le dernier élément modifié : les autres le suivent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Source {
    Token,
    Json,
}

/// RG-146, RG-148 : pourquoi le dernier calcul n'a pas de résultat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Interruption {
    Cancelled,
    Crashed,
}

pub struct JwtTool {
    worker: Worker<Request, Report>,
    logger: Arc<Logger>,
    clock: Clock,
    token: TextField,
    header: TextField,
    content: TextField,
    secret: TextField,
    encoding: Encoding,
    /// RG-86 : masqué tant que je ne demande pas à le voir.
    is_secret_shown: bool,
    kind: ContentKind,
    /// Ce qu'annonce l'en-tête, au dernier état lisible (RG-90).
    algorithm: Named,
    /// Le résultat du dernier calcul terminé.
    report: Report,
    source: Source,
    /// RG-104 : le token collé, tel quel.
    original: Option<String>,
    /// Le dernier token dont la signature est bien la sienne : le JSON modifié en vient. Vide pour
    /// un token généré.
    base: String,
    is_base_signed_here: bool,
    /// Demandes à faire par le prochain calcul, gardées jusqu'à son résultat.
    wishes: Wishes,
    /// RG-129 : l'heure du prochain calcul, si une saisie vient d'avoir lieu.
    due: Option<f64>,
    /// RG-129 : une copie demandée avant que le token soit à jour.
    copy: Option<Copy>,
    /// Le champ qui avait le clavier à l'image précédente.
    focused: Option<Id>,
    interruption: Option<Interruption>,
    /// RG-147 : un calcul a été abandonné en quittant l'outil.
    resumes: bool,
    columns: Splitter,
    left_rows: Splitter,
    right_rows: Splitter,
}

/// Ce que le prochain calcul doit faire en plus de suivre le texte.
#[derive(Default)]
struct Wishes {
    /// RG-113, RG-114
    format_header: bool,
    format_content: bool,
    /// RG-90. Dans une page vide, il attend le JSON.
    algorithm: Option<Algorithm>,
    /// RG-126
    lifetime: Option<(Lifetime, i64)>,
    /// RG-107
    signs: bool,
    /// RG-110
    creates_content: bool,
}

impl JwtTool {
    pub fn new(logger: Arc<Logger>) -> Self {
        Self::with(logger, Worker::new(analysis::run), Box::new(Utc::now))
    }

    fn with(logger: Arc<Logger>, worker: Worker<Request, Report>, clock: Clock) -> Self {
        Self {
            worker,
            logger,
            clock,
            token: TextField::default(),
            header: TextField::default(),
            content: TextField::default(),
            secret: TextField::default(),
            encoding: Encoding::default(),
            is_secret_shown: false,
            kind: ContentKind::default(),
            algorithm: Named::Known(Algorithm::default()),
            report: Report::default(),
            source: Source::Token,
            original: None,
            base: String::new(),
            is_base_signed_here: false,
            wishes: Wishes::default(),
            due: None,
            copy: None,
            focused: None,
            interruption: None,
            resumes: false,
            columns: Splitter::new(Direction::Columns, 0.45),
            left_rows: Splitter::new(Direction::Rows, 0.55),
            right_rows: Splitter::new(Direction::Rows, 0.32),
        }
    }

    /// Le secret n'est pas compté : seul, il n'a rien à signer.
    fn is_empty(&self) -> bool {
        self.token.is_blank() && self.header.is_blank() && self.content.is_blank()
    }

    /// RG-79 : ce qui est affiché ne correspond pas encore à la dernière saisie.
    fn is_waiting(&self) -> bool {
        self.due.is_some() || self.worker.waiting_for().is_some()
    }

    fn is_slow(&self) -> bool {
        self.worker.waiting_for().is_some_and(|time| time >= SLOW)
    }

    /// Faux tant que les états affichés ne correspondent pas à ce qui est à l'écran.
    fn is_known(&self) -> bool {
        self.interruption.is_none() && !self.is_slow()
    }

    fn validity(&self, now: i64) -> Option<Validity> {
        let content = &self.report.content;
        let has_claims =
            self.kind == ContentKind::Json && content.error.is_none() && !self.content.is_blank();
        (has_claims && self.is_known())
            .then(|| dates::validity(&content.dates, now))
            .flatten()
    }

    fn follow_worker(&mut self, ui: &Ui) {
        let Some((outcome, elapsed)) = self.worker.poll() else {
            return;
        };
        match outcome {
            Outcome::Done(report) => {
                if elapsed >= SLOW {
                    self.log(TaskEnd::Done, elapsed);
                }
                self.apply(report);
                if let Some(copy) = self.copy.take() {
                    self.copy_now(ui, copy);
                }
            }
            Outcome::Crashed => {
                self.log(TaskEnd::Failed, elapsed);
                self.interrupt(Interruption::Crashed);
            }
        }
    }

    fn apply(&mut self, mut report: Report) {
        if let Some(text) = report.token.take() {
            self.token.set(text);
        }
        if let Some(text) = report.header.text.take() {
            self.header.set(text);
        }
        if let Some(text) = report.content.text.take() {
            self.content.set(text);
        }
        if report.is_content_created {
            self.content.mark_as_placeholder();
        }
        if self.source == Source::Token {
            self.kind = report.kind;
        }
        if let Some(algorithm) = report.algorithm {
            self.algorithm = algorithm;
        }
        // RG-105 : un token signé ici devient le nouveau point de départ. Un token généré n'en a
        // pas : sans secret, il redevient « À signer » (RG-111).
        if report.is_signed && !self.base.is_empty() {
            self.token.text().clone_into(&mut self.base);
            self.is_base_signed_here = true;
        }
        // Dans une page vide, l'algorithme choisi attend le JSON.
        let algorithm = self.wishes.algorithm.filter(|_| self.is_empty());
        self.wishes = Wishes {
            algorithm,
            ..Wishes::default()
        };
        self.interruption = None;
        self.report = report;
    }

    fn interrupt(&mut self, interruption: Interruption) {
        self.interruption = Some(interruption);
        self.copy = None;
    }

    /// RG-43 : l'outil, la durée et la fin, jamais de texte.
    fn log(&self, end: TaskEnd, elapsed: Duration) {
        self.logger.write(Event::Task {
            tool: "jwt",
            end,
            elapsed,
        });
    }

    /// Lance le calcul tout de suite, avec ce qui est à l'écran.
    fn submit(&mut self, ui: &Ui) {
        self.due = None;
        let edited = (self.source == Source::Json).then(|| Edited {
            base: self.base.clone(),
            is_base_signed_here: self.is_base_signed_here,
            header: Text {
                text: self.header.text().to_owned(),
                format: self.wishes.format_header,
            },
            content: (self.kind == ContentKind::Json).then(|| Text {
                text: self.content.text().to_owned(),
                format: self.wishes.format_content,
            }),
            algorithm: self.wishes.algorithm,
            lifetime: self.wishes.lifetime,
            signs: self.wishes.signs,
            creates_content: self.wishes.creates_content,
        });
        let request = Request {
            token: self.token.text().to_owned(),
            secret: Secret {
                text: self.secret.text().to_owned(),
                encoding: self.encoding,
            },
            listed: self.algorithm,
            edited,
        };
        self.interruption = None;
        let ctx = ui.ctx().clone();
        self.worker.submit(request, move || ctx.request_repaint());
    }

    /// RG-129 : après une saisie, le calcul attend une pause. Changer de champ le lance aussitôt.
    fn follow_typing(&mut self, ui: &Ui, need: Need) {
        let now = ui.input(|input| input.time);
        match need {
            Need::Nothing => {}
            Need::Later => {
                // Le résultat en cours ne correspond plus au texte.
                self.worker.cancel();
                self.copy = None;
                self.due = Some(now + DELAY);
            }
            Need::Now => self.submit(ui),
        }
        let focused = ui.memory(|memory| memory.focused());
        let has_moved = std::mem::replace(&mut self.focused, focused) != focused;
        if let Some(due) = self.due {
            if has_moved || now >= due {
                self.submit(ui);
            } else {
                let delay = Duration::from_secs_f64(due - now);
                ui.ctx().request_repaint_after(delay + MARGIN);
            }
        }
    }

    /// RG-75, RG-146 : la prochaine image utile. Rien n'est demandé si rien ne change.
    fn plan_next_image(&self, ui: &Ui, now: DateTime<Utc>) {
        if ui.input(|input| input.viewport().minimized == Some(true)) {
            return;
        }
        if let Some(waiting) = self.worker.waiting_for()
            && waiting < SLOW
        {
            ui.ctx().request_repaint_after(SLOW - waiting + MARGIN);
        }
        let seconds = now.timestamp();
        let changes = self.report.content.dates.iter().filter_map(|mark| {
            let DateValue::At(at) = mark.value else {
                return None;
            };
            u64::try_from(dates::gap(seconds, at).changes_in).ok()
        });
        if let Some(next) = changes.min() {
            let since_second = Duration::from_nanos(now.timestamp_subsec_nanos().into());
            let delay = Duration::from_secs(next).saturating_sub(since_second);
            ui.ctx().request_repaint_after(delay + MARGIN);
        }
    }
}

impl Tool for JwtTool {
    fn icon(&self) -> &'static str {
        egui_phosphor::regular::KEY
    }

    fn name(&self, language: Language) -> &str {
        &Texts::of(language).name
    }

    fn description(&self, language: Language) -> &str {
        &Texts::of(language).description
    }

    fn ui(&mut self, ui: &mut Ui, language: Language) {
        self.follow_worker(ui);
        let now = (self.clock)();
        let mut actions = Vec::new();
        // RG-114
        let shortcut = Modifiers::CTRL | Modifiers::SHIFT;
        if ui.input_mut(|input| input.consume_key(shortcut, Key::F)) {
            actions.push(Action::Format);
        }
        self.show(ui, Texts::of(language), now.timestamp(), &mut actions);

        let mut need = Need::Nothing;
        if std::mem::take(&mut self.resumes) {
            need = Need::Now;
        }
        for action in actions {
            need = need.max(self.act(ui, action, now.timestamp()));
        }
        self.follow_typing(ui, need);
        self.plan_next_image(ui, now);
    }

    /// RG-147 : le calcul est abandonné, puis relancé au retour. Une saisie en attente aussi.
    fn hidden(&mut self) {
        if self.is_waiting() {
            self.worker.cancel();
            self.due = None;
            self.copy = None;
            self.resumes = true;
        }
    }
}
