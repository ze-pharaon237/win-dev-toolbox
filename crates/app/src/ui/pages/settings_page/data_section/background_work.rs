//! Ce qui prend du temps pendant une sauvegarde ou une restauration, hors du fil de l'interface (RG-07).

use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

use chrono::{Local, NaiveDateTime};
use update_protocol::Version;

use crate::{
    core::{
        backup::{self, Choices, Survey},
        backup_file::{About, Backup, EXTENSION, Failure, Progress, Stop},
        i18n::DataTexts,
        kept_files::KeptFiles,
        restore,
        secret::Secret,
        worker::{Cancel, Cancelled},
    },
    system::{
        file_dialog,
        windows_identity::{self, AppWindow, Method, Verification},
    },
};

/// Les fenêtres de Windows. Un test répond à leur place.
pub trait Desktop: Send + Sync {
    fn pick_target(&self, kind: &str, proposed: &str) -> Option<PathBuf>;
    fn pick_backup(&self, kind: &str) -> Option<PathBuf>;
    fn ask(&self, method: Method, window: AppWindow, message: &str) -> Verification;
    fn is_available(&self, method: Method) -> bool;
}

pub struct WindowsDesktop;

impl Desktop for WindowsDesktop {
    fn pick_target(&self, kind: &str, proposed: &str) -> Option<PathBuf> {
        file_dialog::pick_new_file(kind, EXTENSION, proposed)
    }

    fn pick_backup(&self, kind: &str) -> Option<PathBuf> {
        file_dialog::pick_file(kind, &[EXTENSION])
    }

    fn ask(&self, method: Method, window: AppWindow, message: &str) -> Verification {
        windows_identity::ask(method, window, message)
    }

    fn is_available(&self, method: Method) -> bool {
        windows_identity::obstacle(method).is_none()
    }
}

/// Une sauvegarde contrôlée en entier (RG-773). Son mot de passe est effacé avec elle.
pub struct Checked {
    pub path: PathBuf,
    pub password: Option<Arc<Secret>>,
    pub about: About,
    pub notes: u32,
}

pub enum Job {
    Survey,
    BackUp {
        survey: Survey,
        choices: Choices,
        window: AppWindow,
        texts: &'static DataTexts,
    },
    PickBackup(&'static DataTexts),
    Check {
        path: PathBuf,
        password: Option<Arc<Secret>>,
    },
    Prepare(Checked),
}

pub enum Done {
    Surveyed(Survey),
    BackedUp(PathBuf),
    /// Vrai : elle demande un mot de passe.
    Picked(PathBuf, bool),
    Checked(Checked),
    /// RG-775 : tout est prêt, il reste à redémarrer.
    Ready,
    /// J'ai fermé une fenêtre de Windows sans rien choisir.
    GaveUp,
    /// RG-771
    NotIdentified,
    BackupFailed(Failure),
    /// Le fichier, pour redemander son mot de passe s'il est faux.
    RestoreFailed(Failure, Option<PathBuf>),
}

pub struct Ground {
    pub root: PathBuf,
    pub owners: Vec<Arc<dyn KeptFiles>>,
    pub desktop: Arc<dyn Desktop>,
    pub progress: Arc<Progress>,
}

impl Ground {
    pub fn run(&self, job: Job, cancel: &Cancel) -> Result<Done, Cancelled> {
        let (result, path) = match job {
            Job::Survey => {
                let found = backup::survey(&self.root, &self.owners, cancel);
                return unless_cancelled(found.map(Done::Surveyed), Done::BackupFailed);
            }
            Job::BackUp {
                survey,
                choices,
                window,
                texts,
            } => {
                let result = self.back_up(&survey, &choices, window, texts, cancel);
                return unless_cancelled(result, Done::BackupFailed);
            }
            Job::PickBackup(texts) => {
                let Some(path) = self.desktop.pick_backup(&texts.file_type) else {
                    return Ok(Done::GaveUp);
                };
                let result = Backup::open(&path, this_version());
                let result =
                    result.map(|backup| Done::Picked(path.clone(), backup.needs_password()));
                (result, path)
            }
            Job::Check { path, password } => {
                let result = self.check(&path, password, cancel);
                (result.map(Done::Checked), path)
            }
            Job::Prepare(checked) => {
                let result = self.prepare(&checked, cancel);
                (result.map(|()| Done::Ready), checked.path)
            }
        };
        unless_cancelled(result, |failure| Done::RestoreFailed(failure, Some(path)))
    }

    fn back_up(
        &self,
        survey: &Survey,
        choices: &Choices,
        window: AppWindow,
        texts: &DataTexts,
        cancel: &Cancel,
    ) -> Result<Done, Stop> {
        // RG-771 : d'abord, pour que rien ne soit créé après un refus.
        if let Some(method) = survey.method() {
            match self.identify(method, window, &texts.identity_message) {
                Verification::Accepted => {}
                Verification::Cancelled => return Ok(Done::GaveUp),
                _ => return Ok(Done::NotIdentified),
            }
            cancel.check()?;
        }
        let date = now();
        let proposed = format!("{}.{EXTENSION}", texts.proposed_name(date));
        let Some(target) = self.desktop.pick_target(&texts.file_type, &proposed) else {
            return Ok(Done::GaveUp);
        };
        cancel.check()?;
        let about = About {
            app: this_version(),
            date,
        };
        let work = (cancel, &*self.progress);
        backup::write(&target, survey, choices, about, &self.owners, work)?;
        Ok(Done::BackedUp(target))
    }

    /// RG-764 : l'autre méthode, si celle des notes ne peut pas servir sur ce PC.
    fn identify(&self, method: Method, window: AppWindow, message: &str) -> Verification {
        let answer = self.desktop.ask(method, window, message);
        let other = method.other();
        if matches!(answer, Verification::Impossible(_)) && self.desktop.is_available(other) {
            return self.desktop.ask(other, window, message);
        }
        answer
    }

    fn check(
        &self,
        path: &Path,
        password: Option<Arc<Secret>>,
        cancel: &Cancel,
    ) -> Result<Checked, Stop> {
        let mut backup = Backup::open(path, this_version())?;
        let (notes, _) = backup.read(password.as_deref(), cancel, &self.progress)?;
        Ok(Checked {
            path: path.to_owned(),
            password,
            about: backup.about,
            notes,
        })
    }

    /// Le fichier a pu changer depuis : `prepare` le contrôle de nouveau.
    fn prepare(&self, checked: &Checked, cancel: &Cancel) -> Result<(), Stop> {
        let mut backup = Backup::open(&checked.path, this_version())?;
        let password = checked.password.as_deref();
        let work = (cancel, &*self.progress);
        restore::prepare(&mut backup, password, &self.root, &self.owners, work)
    }
}

fn unless_cancelled(
    result: Result<Done, Stop>,
    failed: impl FnOnce(Failure) -> Done,
) -> Result<Done, Cancelled> {
    match result {
        Ok(done) => Ok(done),
        Err(Stop::Cancelled) => Err(Cancelled),
        Err(Stop::Failed(failure)) => Ok(failed(failure)),
    }
}

fn now() -> NaiveDateTime {
    Local::now().naive_local()
}

fn this_version() -> Version {
    env!("CARGO_PKG_VERSION")
        .parse()
        .expect("the app has a valid version")
}
