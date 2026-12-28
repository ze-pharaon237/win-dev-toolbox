//! Le suivi des calculs : quand les lancer, et quoi faire de leur résultat (RG-129, RG-144).

use std::time::Duration;

use eframe::egui::Ui;

use super::actions::Need;
use crate::{
    core::{
        logger::{Event, TaskEnd},
        worker::Outcome,
    },
    tools::jwt::{
        Interruption, JwtTool, MARGIN, NAME, SLOW, Source, Wishes,
        domain::{
            analysis::{ContentKind, Edited, Report, Request, Text},
            secret::Secret,
        },
    },
};

impl JwtTool {
    /// RG-79 : ce qui est affiché ne correspond pas encore à la dernière saisie.
    pub(in crate::tools::jwt) fn is_waiting(&self) -> bool {
        self.due.is_some() || self.worker.waiting_for().is_some()
    }

    pub(in crate::tools::jwt) fn is_slow(&self) -> bool {
        self.worker.waiting_for().is_some_and(|time| time >= SLOW)
    }

    pub(in crate::tools::jwt) fn follow_worker(&mut self, ui: &Ui) {
        let Some((outcome, elapsed)) = self.worker.poll() else {
            return;
        };
        match outcome {
            Outcome::Done(report) => {
                if elapsed >= SLOW {
                    self.log(TaskEnd::Done, elapsed);
                }
                // Rouvrir une page n'est pas un changement à enregistrer.
                let is_unchanged = self.is_reloading && !self.is_dirty();
                self.is_reloading = false;
                self.apply(report);
                if is_unchanged {
                    self.mark_as_saved();
                }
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

    pub(in crate::tools::jwt) fn apply(&mut self, mut report: Report) {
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

    pub(in crate::tools::jwt) fn interrupt(&mut self, interruption: Interruption) {
        self.interruption = Some(interruption);
        self.copy = None;
    }

    /// RG-43 : l'outil, la durée et la fin, jamais de texte.
    pub(in crate::tools::jwt) fn log(&self, end: TaskEnd, elapsed: Duration) {
        self.logger.write(Event::Task {
            tool: NAME,
            end,
            elapsed,
        });
    }

    /// Lance le calcul tout de suite, avec ce qui est à l'écran.
    pub(in crate::tools::jwt) fn submit(&mut self, ui: &Ui) {
        self.due = None;
        // RG-133 : d'abord le disque. Un long calcul occuperait le thread.
        if self.opened.is_some() && self.session.has_files() && self.is_dirty() {
            self.save_page();
        }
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
    pub(in crate::tools::jwt) fn follow_typing(&mut self, ui: &Ui, need: Need) {
        let now = ui.input(|input| input.time);
        match need {
            Need::Nothing => {}
            Need::Later => {
                // Le résultat en cours ne correspond plus au texte.
                self.worker.cancel();
                self.copy = None;
                self.due = Some(now + self.settings.update_delay().as_secs_f64());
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
}
