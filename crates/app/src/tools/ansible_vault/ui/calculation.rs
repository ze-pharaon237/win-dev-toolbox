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
        domain::{
            clear_text::ClearText,
            linked::{Known, Report, Request, State},
            reading::Content,
            shape::Shape,
        },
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

    pub(in crate::tools::ansible_vault) fn follow_worker(&mut self, ui: &Ui) {
        let Some((outcome, elapsed)) = self.worker.poll() else {
            return;
        };
        match outcome {
            Outcome::Done(report) => {
                if elapsed >= SLOW {
                    self.log(TaskEnd::Done, elapsed);
                }
                self.apply(report);
                if std::mem::take(&mut self.copies_when_ready) {
                    self.copy_encrypted(ui);
                }
            }
            Outcome::Crashed => {
                self.log(TaskEnd::Failed, elapsed);
                self.interrupt(Interruption::Crashed);
            }
        }
    }

    pub(super) fn interrupt(&mut self, interruption: Interruption) {
        self.interruption = Some(interruption);
        self.copies_when_ready = false;
    }

    fn apply(&mut self, report: Report) {
        self.known = report.known;
        self.state = report.state;
        // Un texte où aucun vault n'est trouvé sera relu en entier au prochain changement.
        self.must_read = self.known.original.is_none() && matches!(self.state, State::Failed(_));
        if let Some(text) = report.encrypted {
            self.encrypted.set(text);
        }
        if let Some(clear) = report.clear {
            self.clear.set(clear.text);
            self.is_crlf = clear.is_crlf;
            // RG-143 : le choix est redemandé pour un autre texte.
            self.clear.set_lock(None);
            // RG-199 : un vault qui vient d'être lu n'a rien à perdre.
            self.saved = self.known.opened.clone();
        }
        if let Some(Shape { form, name, label }) = report.shape {
            self.form = form;
            self.name.set(name);
            self.label.set(label);
        }
    }

    /// Aucun vault n'a été trouvé dans « Chiffré ».
    pub(super) fn has_unreadable_vault(&self) -> bool {
        self.must_read && !self.is_waiting() && !self.encrypted.is_blank()
    }

    pub(super) fn shape(&self) -> Shape {
        Shape {
            form: self.form,
            name: self.name.text().to_owned(),
            label: self.label.text().to_owned(),
        }
    }

    /// RG-179
    pub(super) fn binary_size(&self) -> Option<usize> {
        match &self.known.opened.as_ref()?.content {
            Content::Binary(bytes) => Some(bytes.len()),
            Content::Text(_) => None,
        }
    }

    /// RG-179, RG-222 : seul un texte connu se modifie.
    pub(super) fn can_edit_clear(&self) -> bool {
        !self.must_read && !self.known.is_closed() && self.binary_size().is_none()
    }

    /// Exactement ce qui est, ou serait, dans le vault.
    pub(super) fn clear_text(&self) -> ClearText {
        ClearText {
            text: self.clear.text().to_owned(),
            is_crlf: self.is_crlf,
        }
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
        self.copies_when_ready = false;
        let password = self.password.text().to_owned();
        let request = if self.must_read {
            Request::Read {
                encrypted: self.encrypted.text().to_owned(),
                password,
            }
        } else {
            Request::Follow {
                known: Known::clone(&self.known),
                clear: self.can_edit_clear().then(|| self.clear_text()),
                password,
                shape: self.shape(),
            }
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
                self.copies_when_ready = false;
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
