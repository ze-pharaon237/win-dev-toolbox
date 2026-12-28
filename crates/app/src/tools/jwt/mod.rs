//! L'outil JWT (docs/cadrage/02-jwt.md). Livraison 1 : lire un token.
//! La logique est dans `domain/`, sans egui (RG-19), et l'affichage dans `ui/`.

use std::{sync::Arc, time::Duration};

use chrono::{DateTime, Utc};
use eframe::egui::{Key, Modifiers, Ui};

use self::{
    domain::{
        analysis::{self, ContentKind, Edited, Report, Request, Text},
        dates::{self, DateValue, Validity},
    },
    texts::{MEGABYTE, Texts},
    ui::text_field::{Change, TextField},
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

/// Ce que je viens de faire dans la page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Token(Change),
    Header(Change),
    Content(Change),
    Format,
    Cancel,
    Update,
    Clear,
}

pub struct JwtTool {
    worker: Worker<Request, Report>,
    logger: Arc<Logger>,
    clock: Clock,
    token: TextField,
    header: TextField,
    content: TextField,
    kind: ContentKind,
    /// Le résultat du dernier calcul terminé.
    report: Report,
    source: Source,
    /// Mise en forme demandée, jusqu'au prochain résultat.
    format_header: bool,
    format_content: bool,
    /// RG-93 : le token peut être copié. Faux dès que le JSON change, sans attendre le calcul.
    can_copy_token: bool,
    interruption: Option<Interruption>,
    /// RG-147 : un calcul a été abandonné en quittant l'outil.
    resumes: bool,
    columns: Splitter,
    rows: Splitter,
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
            kind: ContentKind::default(),
            report: Report::default(),
            source: Source::Token,
            format_header: false,
            format_content: false,
            can_copy_token: false,
            interruption: None,
            resumes: false,
            columns: Splitter::new(Direction::Columns, 0.45),
            rows: Splitter::new(Direction::Rows, 0.32),
        }
    }

    fn is_empty(&self) -> bool {
        self.token.is_blank() && self.header.is_blank() && self.content.is_blank()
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

    fn follow_worker(&mut self) {
        let Some((outcome, elapsed)) = self.worker.poll() else {
            return;
        };
        match outcome {
            Outcome::Done(report) => {
                if elapsed >= SLOW {
                    self.log(TaskEnd::Done, elapsed);
                }
                self.apply(report);
            }
            Outcome::Crashed => {
                self.log(TaskEnd::Failed, elapsed);
                self.interrupt(Interruption::Crashed);
            }
        }
    }

    fn apply(&mut self, mut report: Report) {
        if let Some(text) = report.header.text.take() {
            self.header.set(text);
        }
        if let Some(text) = report.content.text.take() {
            self.content.set(text);
        }
        if self.source == Source::Token {
            self.kind = report.kind;
        }
        self.can_copy_token = report.up_to_date;
        self.format_header = false;
        self.format_content = false;
        self.interruption = None;
        self.report = report;
    }

    fn interrupt(&mut self, interruption: Interruption) {
        self.interruption = Some(interruption);
        self.can_copy_token = false;
    }

    /// RG-43 : l'outil, la durée et la fin, jamais de texte.
    fn log(&self, end: TaskEnd, elapsed: Duration) {
        self.logger.write(Event::Task {
            tool: "jwt",
            end,
            elapsed,
        });
    }

    /// Rend vrai si un calcul est nécessaire.
    fn act(&mut self, action: Action) -> bool {
        match action {
            Action::Token(change) => {
                self.source = Source::Token;
                self.can_copy_token = true;
                self.format_header = false;
                self.format_content = false;
                if change == Change::Pasted && self.token.was_replaced {
                    // RG-143 : le choix est redemandé pour un autre token.
                    for field in [&mut self.token, &mut self.header, &mut self.content] {
                        field.forget_lock();
                    }
                }
            }
            Action::Header(change) => {
                self.source = Source::Json;
                self.can_copy_token = false;
                self.format_header = change == Change::Pasted;
            }
            Action::Content(change) => {
                self.source = Source::Json;
                self.can_copy_token = false;
                // RG-72 : un contenu qui n'était pas du JSON vient d'être remplacé.
                self.kind = ContentKind::Json;
                self.format_content = change == Change::Pasted;
            }
            Action::Format => {
                // Un token encore en cours de lecture passe avant : son JSON sera déjà en forme.
                let is_reading =
                    self.source == Source::Token && self.worker.waiting_for().is_some();
                if is_reading || (self.header.is_blank() && self.content.is_blank()) {
                    return false;
                }
                self.source = Source::Json;
                self.format_header = true;
                self.format_content = true;
            }
            Action::Cancel => {
                let elapsed = self.worker.waiting_for().unwrap_or_default();
                self.worker.cancel();
                self.log(TaskEnd::Cancelled, elapsed);
                self.interrupt(Interruption::Cancelled);
                return false;
            }
            Action::Update => {}
            // RG-98 : les champs sont déjà vidés.
            Action::Clear => {
                self.worker.cancel();
                self.kind = ContentKind::default();
                self.report = Report::default();
                self.source = Source::Token;
                self.format_header = false;
                self.format_content = false;
                self.can_copy_token = false;
                self.interruption = None;
                return false;
            }
        }
        true
    }

    fn submit(&mut self, ui: &Ui) {
        let edited = (self.source == Source::Json).then(|| Edited {
            header: Text {
                text: self.header.text().to_owned(),
                format: self.format_header,
            },
            content: (self.kind == ContentKind::Json).then(|| Text {
                text: self.content.text().to_owned(),
                format: self.format_content,
            }),
        });
        let request = Request {
            token: self.token.text().to_owned(),
            edited,
        };
        self.interruption = None;
        let ctx = ui.ctx().clone();
        self.worker.submit(request, move || ctx.request_repaint());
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
        self.follow_worker();
        let now = (self.clock)();
        let mut actions = Vec::new();
        // RG-114
        let shortcut = Modifiers::CTRL | Modifiers::SHIFT;
        if ui.input_mut(|input| input.consume_key(shortcut, Key::F)) {
            actions.push(Action::Format);
        }
        self.show(ui, Texts::of(language), now.timestamp(), &mut actions);

        let mut needs_computing = std::mem::take(&mut self.resumes);
        for action in actions {
            needs_computing |= self.act(action);
        }
        if needs_computing {
            self.submit(ui);
        }
        self.plan_next_image(ui, now);
    }

    /// RG-147 : le calcul est abandonné, puis relancé au retour.
    fn hidden(&mut self) {
        if self.worker.waiting_for().is_some() {
            self.worker.cancel();
            self.resumes = true;
        }
    }
}
