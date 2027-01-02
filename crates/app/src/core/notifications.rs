//! Les notifications (F-12) : la fin d'un traitement que je n'ai pas vue. Sans egui.
//! Gardées en mémoire jusqu'à la fermeture, jamais sur le disque.

use std::collections::VecDeque;

use super::i18n::Language;

#[cfg(test)]
#[path = "notifications_test.rs"]
mod notifications_test;

/// RG-32 : les dernières seulement.
const MAX_KEPT: usize = 50;
/// RG-320 : en secondes, fenêtre au premier plan.
const MESSAGE_DURATION: f64 = 8.0;

/// RG-11 : réussi, réussi en partie, ou échoué.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Success,
    Warning,
    Error,
}

/// RG-15 : jamais un texte saisi ou collé, ni un chemin.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NewsText {
    pub title: String,
    /// Vide s'il n'y a rien à ajouter.
    pub detail: String,
}

/// Ce qu'un outil vient de terminer. Une annulation n'en est pas une (RG-35).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct News {
    pub outcome: Outcome,
    /// Un texte par langue : elle peut changer pendant que la notification est dans la cloche.
    texts: [NewsText; Language::ALL.len()],
    /// RG-67 : ni message ni ajout dans la cloche. Le repère sur l'onglet reste.
    pub is_silent: bool,
    /// RG-321, RG-710 : l'onglet de ses réglages où le résultat se voit aussi.
    pub settings_tab: Option<usize>,
}

impl News {
    pub fn new(outcome: Outcome, text: impl Fn(Language) -> NewsText) -> Self {
        Self {
            outcome,
            texts: Language::ALL.map(text),
            is_silent: false,
            settings_tab: None,
        }
    }

    pub fn text(&self, language: Language) -> &NewsText {
        &self.texts[language as usize]
    }
}

#[derive(Debug)]
pub struct Notification {
    /// La place de l'outil dans la liste.
    pub tool: usize,
    pub news: News,
    pub is_read: bool,
    number: u64,
}

/// RG-31 : le message en bas à droite.
#[derive(Debug)]
struct Message {
    /// Celui de sa notification.
    number: u64,
    /// À l'horloge de l'affichage. Vide tant que la fenêtre n'est pas revenue au premier plan.
    end: Option<f64>,
}

#[derive(Debug, Default)]
pub struct Notifications {
    /// De la plus récente à la plus ancienne.
    kept: VecDeque<Notification>,
    next: u64,
    /// RG-33 : les outils qui ont un résultat non vu, et l'onglet de leurs réglages où il se voit aussi.
    unseen: Vec<(usize, Option<usize>)>,
    message: Option<Message>,
}

impl Notifications {
    pub fn all(&self) -> impl ExactSizeIterator<Item = &Notification> {
        self.kept.iter()
    }

    pub fn unread(&self) -> usize {
        self.kept.iter().filter(|kept| !kept.is_read).count()
    }

    pub fn has_unseen(&self, tool: usize) -> bool {
        self.unseen.iter().any(|&(unseen, _)| unseen == tool)
    }

    /// Seulement si je suis ailleurs (RG-31).
    pub fn receive(&mut self, tool: usize, news: News) {
        self.unseen.push((tool, news.settings_tab));
        if news.is_silent {
            return;
        }
        let number = self.next;
        self.next += 1;
        self.kept.push_front(Notification {
            tool,
            news,
            is_read: false,
            number,
        });
        self.kept.truncate(MAX_KEPT);
        self.message = Some(Message { number, end: None });
    }

    /// RG-32, RG-279 : ce que montre la page affichée devient lu. `is_shown` reçoit l'outil, et
    /// l'onglet de ses réglages où le résultat se voit aussi.
    pub fn see(&mut self, is_shown: impl Fn(usize, Option<usize>) -> bool) {
        self.unseen
            .retain(|&(tool, settings_tab)| !is_shown(tool, settings_tab));
        for kept in &mut self.kept {
            kept.is_read |= is_shown(kept.tool, kept.news.settings_tab);
        }
        // Le message d'un résultat déjà sous mes yeux ne sert plus.
        if self.message().is_none_or(|shown| shown.is_read) {
            self.message = None;
        }
    }

    /// RG-320 : le message à afficher, et le temps qu'il lui reste. À appeler seulement si la fenêtre
    /// est affichée. `now` : l'heure de l'affichage, en secondes.
    pub fn follow_message(&mut self, now: f64, is_in_front: bool) -> Option<(&Notification, f64)> {
        let message = self.message.as_mut()?;
        if is_in_front && message.end.is_none() {
            message.end = Some(now + MESSAGE_DURATION);
        }
        let left = message.end.map_or(MESSAGE_DURATION, |end| end - now);
        if left <= 0.0 {
            self.message = None;
            return None;
        }
        self.message().map(|shown| (shown, left))
    }

    fn message(&self) -> Option<&Notification> {
        let number = self.message.as_ref()?.number;
        self.kept.iter().find(|kept| kept.number == number)
    }
}
