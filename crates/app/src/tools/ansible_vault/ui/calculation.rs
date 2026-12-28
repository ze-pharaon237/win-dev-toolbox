//! Le suivi des calculs : quand les lancer, et quoi faire de leur résultat (RG-144 à RG-148, RG-176).

use std::time::Duration;

use eframe::egui::Ui;

use crate::{
    core::{
        logger::{Event, TaskEnd},
        worker::Outcome,
    },
    tools::ansible_vault::{
        MARGIN, NAME, SLOW, VaultTool,
        domain::reading::{Reading, Report, Request},
    },
    ui::components::text_field::Change,
};

/// RG-176 : la pause après la dernière frappe, en secondes.
const PAUSE: f64 = 0.3;

/// RG-146, RG-148 : pourquoi le dernier calcul n'a pas de résultat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interruption {
    Cancelled,
    Crashed,
}

impl VaultTool {
    /// Ce qui est affiché ne correspond pas encore à la dernière saisie.
    pub(in crate::tools::ansible_vault) fn is_waiting(&self) -> bool {
        self.due.is_some() || self.is_abandoned || self.worker.waiting_for().is_some()
    }

    pub(super) fn is_slow(&self) -> bool {
        self.worker.waiting_for().is_some_and(|time| time >= SLOW)
    }

    /// Le texte clair est celui du vault et du mot de passe affichés.
    pub(super) fn is_up_to_date(&self) -> bool {
        !self.is_waiting() && self.interruption.is_none()
    }

    pub(in crate::tools::ansible_vault) fn follow_worker(&mut self) {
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
                self.interruption = Some(Interruption::Crashed);
            }
        }
    }

    /// RG-177 : sans texte déchiffré, « Clair » est vide.
    fn apply(&mut self, mut report: Report) {
        let text = match &mut report.reading {
            Reading::Text(text) => std::mem::take(text),
            _ => String::new(),
        };
        self.clear.set(text);
        self.report = report;
    }

    /// RG-43 : l'outil, la durée et la fin, jamais de texte.
    pub(super) fn log(&self, end: TaskEnd, elapsed: Duration) {
        self.logger.write(Event::Task {
            tool: NAME,
            end,
            elapsed,
        });
    }

    /// Lance le calcul tout de suite, avec ce qui est à l'écran.
    pub(super) fn submit(&mut self, ui: &Ui) {
        self.due = None;
        self.is_abandoned = false;
        self.interruption = None;
        let request = Request {
            encrypted: self.encrypted.text().to_owned(),
            password: self.password.text().to_owned(),
        };
        let ctx = ui.ctx().clone();
        self.worker.submit(request, move || ctx.request_repaint());
    }

    /// RG-176 : un texte collé est lu aussitôt, un texte tapé après une pause.
    pub(super) fn follow_typing(&mut self, ui: &Ui, change: Change) {
        match change {
            Change::Pasted => self.submit(ui),
            Change::Typed => {
                // Le résultat en cours ne correspond plus à la saisie.
                self.worker.cancel();
                self.due = Some(ui.input(|input| input.time) + PAUSE);
            }
        }
    }

    /// Lance le calcul prévu quand c'est l'heure, et demande la prochaine image utile.
    pub(in crate::tools::ansible_vault) fn calculate_in_time(&mut self, ui: &Ui) {
        let now = ui.input(|input| input.time);
        if self.is_abandoned || self.due.is_some_and(|due| now >= due) {
            self.submit(ui);
        } else if let Some(due) = self.due {
            let delay = Duration::from_secs_f64(due - now);
            ui.ctx().request_repaint_after(delay + MARGIN);
        }
        if let Some(waiting) = self.worker.waiting_for()
            && waiting < SLOW
        {
            ui.ctx().request_repaint_after(SLOW - waiting + MARGIN);
        }
    }
}
