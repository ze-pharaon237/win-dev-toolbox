//! Le suivi d'un scan : quoi faire de sa fin (RG-256, RG-292).

use std::time::Duration;

use eframe::egui::{Popup, Ui};

use super::space_panel;
use crate::{
    core::worker::Outcome as End,
    tools::trivy::{Shown, StopReason, TrivyTool, domain::scan::Failure},
};

/// Entre deux affichages de l'avancement et du temps écoulé.
const REFRESH: Duration = Duration::from_millis(200);

impl TrivyTool {
    pub(in crate::tools::trivy) fn follow_scan(&mut self, ui: &Ui) {
        if let Some((end, _)) = self.worker.poll() {
            match end {
                End::Done(Ok(success)) => {
                    self.is_scanning = false;
                    let name = self.followed.as_ref().map(|scan| scan.name.clone());
                    self.shown = Some(Shown {
                        name: name.unwrap_or_default(),
                        success,
                    });
                }
                End::Done(Err(failure)) => {
                    self.stop(StopReason::Failed(failure));
                    // RG-292 : ce qui prend de la place est montré tout de suite.
                    if matches!(failure, Failure::NotEnoughSpace(_)) {
                        Popup::open_id(ui.ctx(), space_panel::id());
                    }
                }
                End::Crashed => self.stop(StopReason::Crashed),
            }
            self.measure_space();
        }
        if self.is_scanning {
            ui.ctx().request_repaint_after(REFRESH);
        }
    }
}
