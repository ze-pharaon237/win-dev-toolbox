//! Le suivi d'une série ou d'une base : quoi faire de sa fin (RG-256, RG-279, RG-292, RG-318).

use std::time::Duration;

use super::settings_group::base_row::BaseEnd;
use crate::{
    core::{notifications::News, worker::Outcome},
    tools::trivy::{
        End, TrivyTool,
        domain::{
            scan::{Failure, job::JobEnd},
            scan_list::Problem,
        },
    },
};

/// Entre deux affichages de l'avancement et du temps écoulé.
pub const REFRESH: Duration = Duration::from_millis(200);

impl TrivyTool {
    /// Rend de quoi prévenir. Rien après une annulation (RG-35) : le thread ne rend alors rien.
    pub(in crate::tools::trivy) fn follow_job(&mut self) -> Option<News> {
        let (outcome, _) = self.worker.poll()?;
        let downloading = self.downloading.take();
        let news = match outcome {
            Outcome::Done(JobEnd::Series(end)) => {
                self.is_scanning = false;
                let mut failures = end.failures.iter();
                // RG-292 : ce qui prend de la place est montré tout de suite, ou à mon retour.
                self.space.is_to_open =
                    failures.any(|(_, failure)| matches!(failure, Failure::NotEnoughSpace(_)));
                self.end = Some(End::Done(end));
                self.series_news()
            }
            Outcome::Done(JobEnd::Base(base, result)) => {
                self.end = Some(End::Base(match result {
                    Ok(()) => BaseEnd::Done(base),
                    Err(failure) => BaseEnd::Failed(base, failure),
                }));
                Some(self.base_news(base, result.is_ok()))
            }
            Outcome::Crashed => {
                if let Some(base) = downloading {
                    self.end = Some(End::Base(BaseEnd::Crashed));
                    Some(self.base_news(base, false))
                } else {
                    self.stop(End::Crashed, Problem::Crashed);
                    self.save_soon();
                    Some(self.crash_news())
                }
            }
        };
        self.measure_space();
        news
    }
}
