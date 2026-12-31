//! Ce que fait Trivy en ce moment, écrit par le thread du scan et lu par l'affichage (F-52).

use std::{
    collections::VecDeque,
    sync::{Mutex, MutexGuard, PoisonError},
    time::{Duration, Instant},
};

use super::trivy_output::Received;
use crate::tools::trivy::domain::bases::Base;

#[cfg(test)]
#[path = "progress_test.rs"]
mod progress_test;

/// RG-251 : les dernières lignes, en mémoire seulement.
const MAX_MESSAGES: usize = 1000;

/// RG-250 : l'étape en cours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Copying,
    Downloading(Base),
    /// Tout est reçu : Trivy décompresse la base, sans rien dire.
    Installing(Base),
    Analyzing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub stage: Stage,
    pub elapsed: Duration,
    pub received: Option<Received>,
}

struct Live {
    stage: Stage,
    since: Instant,
    received: Option<Received>,
    messages: VecDeque<String>,
}

pub struct Progress(Mutex<Live>);

impl Default for Progress {
    fn default() -> Self {
        Self(Mutex::new(Live {
            stage: Stage::Copying,
            since: Instant::now(),
            received: None,
            messages: VecDeque::new(),
        }))
    }
}

impl Progress {
    fn lock(&self) -> MutexGuard<'_, Live> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn start(&self, stage: Stage) {
        let mut live = self.lock();
        live.stage = stage;
        live.since = Instant::now();
        live.received = None;
    }

    pub fn receive(&self, received: Received) {
        let mut live = self.lock();
        live.received = Some(received);
        // Le temps continue : c'est toujours la même base.
        if let Stage::Downloading(base) = live.stage
            && received.bytes >= received.total
        {
            live.stage = Stage::Installing(base);
        }
    }

    pub fn add_message(&self, message: String) {
        let mut live = self.lock();
        if live.messages.len() == MAX_MESSAGES {
            live.messages.pop_front();
        }
        live.messages.push_back(message);
    }

    pub fn snapshot(&self) -> Snapshot {
        let live = self.lock();
        Snapshot {
            stage: live.stage,
            elapsed: live.since.elapsed(),
            received: live.received,
        }
    }

    /// Une ligne par message.
    pub fn all_messages(&self) -> String {
        let live = self.lock();
        let mut text = String::new();
        for (index, message) in live.messages.iter().enumerate() {
            if index > 0 {
                text.push('\n');
            }
            text.push_str(message);
        }
        text
    }
}
