//! Le suivi d'une série : quoi faire de sa fin (RG-256, RG-292).

use std::time::Duration;

use eframe::egui::{Popup, Ui};

use super::space_panel;
use crate::{
    core::worker::Outcome,
    tools::trivy::{
        End, TrivyTool,
        domain::{scan::Failure, scan_list::Problem},
    },
};

/// Entre deux affichages de l'avancement et du temps écoulé.
const REFRESH: Duration = Duration::from_millis(200);

impl TrivyTool {
    pub(in crate::tools::trivy) fn follow_scan(&mut self, ui: &Ui) {
        if let Some((outcome, _)) = self.worker.poll() {
            match outcome {
                Outcome::Done(end) => {
                    self.is_scanning = false;
                    let mut failures = end.failures.iter();
                    // RG-292 : ce qui prend de la place est montré tout de suite.
                    if failures.any(|(_, failure)| matches!(failure, Failure::NotEnoughSpace(_))) {
                        Popup::open_id(ui.ctx(), space_panel::id());
                    }
                    self.end = Some(End::Done(end));
                }
                Outcome::Crashed => {
                    self.stop(End::Crashed, Problem::Crashed);
                    self.save_soon();
                }
            }
            self.measure_space();
        }
        if self.is_scanning {
            ui.ctx().request_repaint_after(REFRESH);
        }
    }
}
