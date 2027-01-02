//! L'enchaînement des fenêtres d'une sauvegarde et d'une restauration (F-101, F-102). Une seule est affichée
//! à la fois, et le reste de l'appli attend.

use std::{
    mem,
    path::{Path, PathBuf},
    sync::Arc,
};

use eframe::egui::Context;

use super::{
    background_work::{Checked, Desktop, Done, Ground, Job, WindowsDesktop},
    backup_dialog::{self, BackupForm},
    confirm_dialog::{self, Answer},
    password_dialog::{self, PasswordForm},
    progress_dialog,
};
use crate::{
    core::{
        backup_file::{Failure, Progress},
        i18n::{DataTexts, Language},
        kept_files::KeptFiles,
        logger::{Event, Logger},
        restore,
        worker::{Outcome, Worker},
    },
    system::windows_identity,
    ui::components::{dialogs::dialog, messages::message},
};

#[cfg(test)]
#[path = "data_windows_test.rs"]
pub mod data_windows_test;

/// Ce que l'appli doit faire elle-même.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wanted {
    /// RG-774 : sauvegarder d'abord.
    BackUp,
    /// Confirmé. Ce qui n'est pas enregistré se demande avant.
    Restore,
    /// RG-775 : tout est prêt.
    Restart,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Work {
    Preparing,
    BackingUp,
    Checking,
    Restoring,
}

impl Work {
    fn title(self, texts: &DataTexts) -> &str {
        match self {
            Self::Preparing => &texts.preparing,
            Self::BackingUp => &texts.backing_up,
            Self::Checking => &texts.checking,
            Self::Restoring => &texts.restoring,
        }
    }
}

enum End {
    BackedUp(PathBuf),
    BackupFailed(Failure),
    NotIdentified,
    /// RG-767 : un contenu récent n'a pas pu être enregistré.
    NotSaved,
    RestoreFailed(Failure),
}

enum Step {
    Idle,
    Working(Work),
    Choosing(BackupForm),
    Password(PasswordForm),
    Confirming(Checked),
    /// L'appli demande ce qu'elle doit faire de ce qui n'est pas enregistré.
    Waiting(Checked),
    /// RG-775 : tout est prêt.
    Ready,
    /// L'appli se ferme.
    Leaving,
    Finished(End),
}

pub struct DataWindows {
    step: Step,
    /// La restauration qui attend la fin d'une sauvegarde.
    next: Option<Checked>,
    worker: Worker<Job, Done>,
    progress: Arc<Progress>,
    root: PathBuf,
    logger: Arc<Logger>,
}

impl DataWindows {
    /// Rien si Windows ne dit pas où est le dossier de l'appli.
    pub fn new(
        root: Option<&Path>,
        owners: Vec<Arc<dyn KeptFiles>>,
        logger: Arc<Logger>,
    ) -> Option<Self> {
        Some(Self::with_desktop(
            root?,
            owners,
            logger,
            Arc::new(WindowsDesktop),
        ))
    }

    fn with_desktop(
        root: &Path,
        owners: Vec<Arc<dyn KeptFiles>>,
        logger: Arc<Logger>,
        desktop: Arc<dyn Desktop>,
    ) -> Self {
        let progress = Arc::new(Progress::default());
        let ground = Ground {
            root: root.to_owned(),
            owners,
            desktop,
            progress: Arc::clone(&progress),
        };
        Self {
            step: Step::Idle,
            next: None,
            worker: Worker::new(move |job, cancel| ground.run(job, cancel)),
            progress,
            root: root.to_owned(),
            logger,
        }
    }

    /// `is_saved` : ce qui attendait d'être enregistré l'a été (RG-767).
    pub fn back_up(&mut self, ctx: &Context, is_saved: bool) {
        if !matches!(self.step, Step::Idle) {
            return;
        }
        if is_saved {
            self.start(ctx, Work::Preparing, Job::Survey);
        } else {
            self.step = Step::Finished(End::NotSaved);
        }
    }

    pub fn restore(&mut self, ctx: &Context, language: Language) {
        if matches!(self.step, Step::Idle) {
            let job = Job::PickBackup(&language.texts().data);
            self.start(ctx, Work::Checking, job);
        }
    }

    /// Plus rien ne s'oppose à la restauration confirmée.
    pub fn prepare(&mut self, ctx: &Context) {
        match mem::replace(&mut self.step, Step::Idle) {
            Step::Waiting(checked) => self.start(ctx, Work::Restoring, Job::Prepare(checked)),
            step => self.step = step,
        }
    }

    /// L'appli reste ouverte : les données ne changeront pas au lancement suivant.
    pub fn stay(&mut self) {
        if matches!(self.step, Step::Leaving) {
            self.forget_restoration();
        }
        if matches!(self.step, Step::Leaving | Step::Waiting(_)) {
            self.step = Step::Idle;
        }
    }

    /// Avant la fin de l'appli : une sauvegarde incomplète est supprimée (RG-772). Une fenêtre de Windows
    /// encore ouverte n'est pas attendue.
    pub fn close(&mut self) {
        self.worker.cancel();
        if matches!(self.step, Step::Working(_)) && self.progress.has_started() {
            self.worker.finish();
        }
    }

    fn start(&mut self, ctx: &Context, work: Work, job: Job) {
        self.progress.start(0);
        self.step = Step::Working(work);
        let ctx = ctx.clone();
        self.worker.submit(job, move || ctx.request_repaint());
    }

    fn cancel(&mut self, work: Work) {
        self.worker.cancel();
        if work == Work::Restoring {
            self.forget_restoration();
        }
        self.rest();
    }

    /// Elle a pu finir juste avant « Annuler ». Après elle, dans le même fil.
    fn forget_restoration(&mut self) {
        let root = self.root.clone();
        self.worker.queue(move || {
            let _ = restore::abandon(&root);
        });
    }

    /// Une fenêtre vient de se fermer. RG-774 : la restauration attendait peut-être une sauvegarde.
    fn rest(&mut self) {
        self.step = self.next.take().map_or(Step::Idle, Step::Confirming);
    }

    /// À chaque image, quelle que soit la page.
    pub fn show(&mut self, ctx: &Context, language: Language) -> Option<Wanted> {
        self.follow(ctx);
        let texts = &language.texts().data;
        match mem::replace(&mut self.step, Step::Idle) {
            Step::Idle => {}
            Step::Working(work) => {
                self.step = Step::Working(work);
                let title = work.title(texts);
                if progress_dialog::show(ctx, title, &self.progress, language) {
                    self.cancel(work);
                }
            }
            Step::Choosing(mut form) => match backup_dialog::show(ctx, &mut form, language) {
                None => self.step = Step::Choosing(form),
                Some(false) => self.rest(),
                Some(true) => {
                    let (survey, choices) = form.into_work();
                    let job = Job::BackUp {
                        survey,
                        choices,
                        window: windows_identity::active_window(),
                        texts,
                    };
                    self.start(ctx, Work::BackingUp, job);
                }
            },
            Step::Password(mut form) => match password_dialog::show(ctx, &mut form, language) {
                None => self.step = Step::Password(form),
                Some(false) => self.rest(),
                Some(true) => {
                    let job = Job::Check {
                        path: form.path,
                        password: Some(Arc::new(form.password)),
                    };
                    self.start(ctx, Work::Checking, job);
                }
            },
            Step::Confirming(checked) => match confirm_dialog::show(ctx, &checked, language) {
                None => self.step = Step::Confirming(checked),
                Some(Answer::Cancel) => {}
                Some(Answer::BackUpFirst) => {
                    self.next = Some(checked);
                    return Some(Wanted::BackUp);
                }
                Some(Answer::Restore) => {
                    self.step = Step::Waiting(checked);
                    return Some(Wanted::Restore);
                }
            },
            step @ (Step::Waiting(_) | Step::Leaving) => self.step = step,
            Step::Ready => {
                self.step = Step::Leaving;
                return Some(Wanted::Restart);
            }
            Step::Finished(end) => {
                if show_end(ctx, &end, language) {
                    self.rest();
                } else {
                    self.step = Step::Finished(end);
                }
            }
        }
        None
    }

    fn follow(&mut self, ctx: &Context) {
        let Some((outcome, _)) = self.worker.poll() else {
            return;
        };
        let Step::Working(work) = self.step else {
            return;
        };
        let done = match outcome {
            Outcome::Done(done) => done,
            Outcome::Crashed if matches!(work, Work::Preparing | Work::BackingUp) => {
                Done::BackupFailed(Failure::Other)
            }
            Outcome::Crashed => Done::RestoreFailed(Failure::Other, None),
        };
        match done {
            Done::Surveyed(survey) => self.step = Step::Choosing(BackupForm::new(survey)),
            Done::BackedUp(path) => {
                self.logger.write(Event::BackedUp);
                self.step = Step::Finished(End::BackedUp(path));
            }
            Done::Picked(path, true) => {
                self.step = Step::Password(PasswordForm::new(path, false));
            }
            Done::Picked(path, false) => {
                let job = Job::Check {
                    path,
                    password: None,
                };
                self.start(ctx, Work::Checking, job);
            }
            Done::Checked(checked) => self.step = Step::Confirming(checked),
            Done::Ready => {
                self.logger.write(Event::RestoreReady);
                self.step = Step::Ready;
            }
            Done::GaveUp => self.rest(),
            Done::NotIdentified => self.step = Step::Finished(End::NotIdentified),
            Done::BackupFailed(failure) => {
                self.logger.write(Event::BackupFailed(failure));
                self.step = Step::Finished(End::BackupFailed(failure));
            }
            Done::RestoreFailed(Failure::WrongPassword, Some(path)) => {
                self.step = Step::Password(PasswordForm::new(path, true));
            }
            Done::RestoreFailed(failure, _) => {
                self.logger.write(Event::RestoreFailed(failure));
                self.step = Step::Finished(End::RestoreFailed(failure));
            }
        }
        // La fenêtre précédente a été dessinée avant cette réponse.
        ctx.request_repaint();
    }
}

/// Rend vrai si la fenêtre est fermée.
fn show_end(ctx: &Context, end: &End, language: Language) -> bool {
    let texts = &language.texts().data;
    let title = match end {
        End::BackedUp(_) => &texts.backup_done,
        End::BackupFailed(_) | End::NotIdentified | End::NotSaved => &texts.backup_failed,
        End::RestoreFailed(_) => &texts.restore_failed,
    };
    let buttons = [((), &*language.texts().common.close)];
    let answer = dialog::show(ctx, title, buttons, (), |ui| match end {
        End::BackedUp(path) => {
            let path = path.display().to_string();
            message::success(ui, &texts.backup_place.replace("{path}", &path));
        }
        End::BackupFailed(failure) => message::error(ui, texts.failures.of(*failure)),
        End::NotIdentified => message::error(ui, &texts.not_identified),
        End::NotSaved => message::error(ui, &texts.not_saved),
        End::RestoreFailed(failure) => {
            message::error(ui, texts.failures.of(*failure));
            ui.label(&texts.nothing_changed);
        }
    });
    answer.is_some()
}
