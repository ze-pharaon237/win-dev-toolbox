//! Sauvegarder les données de l'appli dans un seul fichier (F-101, RG-767 à RG-772). Sans egui (RG-19).

use std::{
    ffi::OsString,
    fs::{self, File},
    io::{self, BufWriter, Write as _},
    path::{Path, PathBuf},
    process,
    sync::Arc,
};

use super::{
    backup_file::{About, Entry, Failure, Progress, Stop, Writer},
    kept_files::{KeptFiles, Sealing},
    secret::Secret,
    worker::Cancel,
};
use crate::system::{
    folder::{SESSION, SETTINGS_FILE},
    windows_identity::Method,
};

#[cfg(test)]
#[path = "backup_test.rs"]
pub mod backup_test;

/// Les outils qui ont quelque chose à dire de leurs fichiers.
pub type Owners = [Arc<dyn KeptFiles>];

struct Found {
    /// Depuis le dossier de l'appli, avec des « / ».
    name: String,
    path: PathBuf,
    sealing: Option<Sealing>,
}

/// RG-767, RG-768 : ce qui sera dans la sauvegarde.
pub struct Survey {
    files: Vec<Found>,
    bytes: u64,
    pub notes: u32,
}

impl Survey {
    /// RG-770 : le nombre de fichiers chiffrés avec le compte Windows.
    pub fn sealed(&self) -> usize {
        let files = self.files.iter();
        files.filter(|file| file.sealing.is_some()).count()
    }

    /// RG-771 : comment Windows doit me reconnaître, une seule fois pour toutes les notes.
    pub fn method(&self) -> Option<Method> {
        let needs = |method| {
            let mut sealings = self.files.iter().filter_map(|file| file.sealing);
            sealings.any(|sealing| sealing.method == Some(method))
        };
        Method::ALL.into_iter().find(|method| needs(*method))
    }
}

pub fn survey(root: &Path, owners: &Owners, cancel: &Cancel) -> Result<Survey, Stop> {
    let mut survey = Survey {
        files: Vec::new(),
        bytes: 0,
        notes: 0,
    };
    let settings = root.join(SETTINGS_FILE);
    if settings.is_file() {
        add(&mut survey, SETTINGS_FILE.to_owned(), settings, owners)?;
    }
    let session = root.join(SESSION);
    if session.is_dir() {
        walk(&mut survey, SESSION, &session, owners, cancel)?;
    }
    Ok(survey)
}

fn walk(
    survey: &mut Survey,
    name: &str,
    folder: &Path,
    owners: &Owners,
    cancel: &Cancel,
) -> Result<(), Stop> {
    let mut entries = fs::read_dir(folder)?.collect::<io::Result<Vec<_>>>()?;
    entries.sort_by_key(fs::DirEntry::file_name);
    for entry in entries {
        cancel.check()?;
        // L'appli n'écrit jamais un nom illisible. L'oublier en silence serait pire qu'une erreur.
        let own = entry.file_name().into_string();
        let name = format!("{name}/{}", own.map_err(|_| Failure::Other)?);
        let kind = entry.file_type()?;
        if kind.is_dir() {
            walk(survey, &name, &entry.path(), owners, cancel)?;
        } else if kind.is_file() {
            add(survey, name, entry.path(), owners)?;
        }
    }
    Ok(())
}

fn add(survey: &mut Survey, name: String, path: PathBuf, owners: &Owners) -> io::Result<()> {
    survey.bytes += fs::metadata(&path)?.len();
    survey.notes += u32::from(owners.iter().any(|owner| owner.is_note(&name)));
    let sealing = owners.iter().find_map(|owner| owner.sealing(&name, &path));
    survey.files.push(Found {
        name,
        path,
        sealing,
    });
    Ok(())
}

/// Ce que j'ai choisi dans la fenêtre.
pub struct Choices {
    /// RG-769
    pub password: Option<Arc<Secret>>,
    /// RG-770 : « Garder le chiffrement ».
    pub keeps_encryption: bool,
}

/// RG-772 : écrit à côté, puis renommé. Après une erreur ou une annulation, il ne reste rien, et un ancien
/// fichier du même nom est toujours entier.
pub fn write(
    target: &Path,
    survey: &Survey,
    choices: &Choices,
    about: About,
    owners: &Owners,
    (cancel, progress): (&Cancel, &Progress),
) -> Result<(), Stop> {
    if survey.sealed() > 0 && choices.password.is_none() {
        return Err(Failure::NeedsPassword.into());
    }
    let mut temporary = target.file_name().map_or(OsString::new(), OsString::from);
    temporary.push(format!(".{}.tmp", process::id()));
    let temporary = target.with_file_name(temporary);
    progress.start(survey.bytes);
    let file = File::create(&temporary)?;
    let result = fill(file, survey, choices, about, owners, (cancel, progress));
    let result = result.and_then(|()| Ok(fs::rename(&temporary, target)?));
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

fn fill(
    file: File,
    survey: &Survey,
    choices: &Choices,
    about: About,
    owners: &Owners,
    (cancel, progress): (&Cancel, &Progress),
) -> Result<(), Stop> {
    let password = choices.password.as_deref();
    let mut writer = Writer::new(BufWriter::new(file), about, survey.notes, password)?;
    for Found { name, path, .. } in &survey.files {
        cancel.check()?;
        let mut content = File::open(path)?;
        // Du fichier ouvert : l'appli peut en mettre un nouveau à sa place pendant ce temps.
        let metadata = content.metadata()?;
        let mut entry = Entry {
            name: name.clone(),
            modified: metadata.modified()?,
            size: metadata.len(),
            is_sealed: false,
        };
        let mut taken_out = None;
        for owner in owners {
            if let Some(found) = owner.take_out(name, path, choices.keeps_encryption)? {
                taken_out = Some(found);
                break;
            }
        }
        let Some(taken_out) = taken_out else {
            writer.add(&entry, &mut content, cancel, progress)?;
            continue;
        };
        // Chiffré depuis le relevé : jamais en clair dans un fichier sans mot de passe.
        if taken_out.is_sealed && password.is_none() {
            return Err(Failure::NeedsPassword.into());
        }
        entry.size = taken_out.content.len() as u64;
        entry.is_sealed = taken_out.is_sealed;
        writer.add(&entry, &mut &*taken_out.content, cancel, progress)?;
    }
    let mut out = writer.finish()?;
    out.flush()?;
    out.get_ref().sync_all()?;
    Ok(())
}
