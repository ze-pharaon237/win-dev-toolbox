//! Ce que l'outil annonce à la fin d'un traitement (F-12, RG-279, RG-318, RG-319). L'appli n'en fait une
//! notification que si je suis ailleurs.

use crate::{
    core::notifications::{News, NewsText, Outcome},
    tools::trivy::{
        TrivyTool,
        domain::{bases::Base, scan::series_summary},
        texts::Texts,
        ui::settings_group::BASE_TAB,
    },
};

impl TrivyTool {
    /// Une seule pour toute la série.
    pub(super) fn series_news(&self) -> Option<News> {
        let (followed, scans) = (self.followed.as_ref()?, self.scans.as_ref()?);
        let summary = series_summary::sum_up(&scans.list(), &followed.ids);
        let outcome = match summary.failures {
            0 => Outcome::Success,
            failures if failures == summary.files => Outcome::Error,
            _ => Outcome::Warning,
        };
        Some(self.news(outcome, |texts| texts.series_news(&summary)))
    }

    pub(super) fn crash_news(&self) -> News {
        self.news(Outcome::Error, Texts::crash_news)
    }

    pub(super) fn base_news(&self, base: Base, is_done: bool) -> News {
        let outcome = if is_done {
            Outcome::Success
        } else {
            Outcome::Error
        };
        let mut news = self.news(outcome, |texts| texts.base_news(base, is_done));
        // RG-321, RG-710
        news.settings_tab = Some(BASE_TAB);
        news
    }

    fn news(&self, outcome: Outcome, text: impl Fn(&Texts) -> NewsText) -> News {
        let mut news = News::new(outcome, |language| text(Texts::of(language)));
        // RG-67
        news.is_silent = !self.settings.notifications;
        news
    }
}
