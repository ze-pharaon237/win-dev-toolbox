//! Les fichiers des notes, dans `session/notes/` (F-71, F-72). Sans egui (RG-19).
//! Tout ce qui est ici attend le disque : le thread de l'outil s'en charge (RG-360).

use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{self, Read as _},
    path::{Path, PathBuf},
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::{SystemTime, UNIX_EPOCH},
};

use chrono::NaiveDate;

use super::{
    keeping::Failure,
    note_index::{Index, NoteId},
    note_list::Entry,
    outside_file::{self, FileFormat, Original, OutsideFile},
    protection::Protection,
    trash::{self, Kept, RemovedNote},
};
use crate::{
    system::{
        folder::{CACHE, SESSION},
        safe_file,
        windows_identity::Method,
    },
    tools::notepad::domain::{
        markdown::{
            note_format::{self, FormatError, LONGEST_HEADER, Note},
            source::Source,
        },
        text::note_text::Lines,
    },
};
use {backups::Backup, old_files::OLD_EXTENSION};
pub use {locks::Access, portable::PortableNotes};

mod backups;
mod locks;
mod old_files;
mod portable;

#[cfg(test)]
#[path = "note_files_test.rs"]
mod note_files_test;

const NOTES: &str = "notes";
const TRASH: &str = "trash";
const UNSAVED: &str = "unsaved";
/// RG-563 : « NgBlays Markdown ».
const EXTENSION: &str = "ngbmd";
const INDEX: &str = "index.json";
const TOOL: &str = "notepad";
const TEMPORARY: &str = "writing.tmp";

/// L'état du fichier tel que l'appli l'a lu ou écrit. RG-358 : différent, il a changé ailleurs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Stamp {
    modified: SystemTime,
    size: u64,
}

impl Stamp {
    fn of(path: &Path) -> io::Result<Self> {
        let metadata = fs::metadata(path)?;
        Ok(Self {
            modified: metadata.modified()?,
            size: metadata.len(),
        })
    }

    /// En secondes depuis 1970.
    fn seconds(self) -> i64 {
        let since = self.modified.duration_since(UNIX_EPOCH).unwrap_or_default();
        i64::try_from(since.as_secs()).unwrap_or(i64::MAX)
    }

    fn bytes(self) -> usize {
        usize::try_from(self.size).unwrap_or(usize::MAX)
    }

    fn state(self) -> FileState {
        FileState {
            modified: self.seconds(),
            bytes: self.bytes(),
        }
    }
}

/// Ce que la liste montre d'un fichier (RG-577).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FileState {
    /// En secondes depuis 1970.
    pub modified: i64,
    pub bytes: usize,
}

/// Une note lue sur le disque.
#[derive(Debug)]
pub struct Stored {
    pub note: Note,
    /// Le fichier est tel que l'appli l'a laissé (RG-420).
    pub is_unchanged: bool,
    /// RG-452 : son fichier. Vide si elle n'a jamais été enregistrée.
    pub file: Option<FileState>,
    /// RG-458 : ces lignes viennent de sa copie de secours.
    pub is_backup: bool,
}

impl Stored {
    /// En secondes depuis 1970.
    pub fn saved_at(&self) -> Option<i64> {
        self.file.map(|file| file.modified)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadProblem {
    Format(FormatError),
    /// RG-448 : un fichier externe qui n'est pas du texte en UTF-8.
    NotText,
    /// Le disque ou les droits.
    Unreachable,
    /// RG-526, RG-759 : Windows doit d'abord me reconnaître, avec cette méthode.
    Locked(Method),
}

/// Ce qui est trouvé à l'ouverture de l'outil. Le texte des notes n'est pas lu.
#[derive(Debug)]
pub struct Opening {
    pub notes: Vec<Entry>,
    pub trash: Vec<RemovedNote>,
    pub index: Index,
    /// RG-566 : des fichiers `.note` viennent d'être renommés.
    pub has_renamed_files: bool,
}

#[derive(Clone)]
pub struct NoteFiles {
    notes: PathBuf,
    trash: PathBuf,
    /// RG-458
    backups: PathBuf,
    temporary: PathBuf,
    /// RG-358 : les fichiers que l'appli a lus ou écrits. Partagé par les copies de `NoteFiles`.
    known: Arc<Mutex<BTreeMap<NoteId, Stamp>>>,
    /// RG-445 : partagé de même.
    outside: Arc<Mutex<BTreeMap<NoteId, Followed>>>,
    /// RG-565 : le nom des fichiers qui n'ont pas pu être renommés. Partagé de même.
    old_names: Arc<Mutex<BTreeMap<NoteId, String>>>,
    /// RG-526 : les notes déverrouillées, et l'heure du PIN. Partagé de même.
    unlocked: Arc<Mutex<BTreeMap<NoteId, f64>>>,
}

/// Un fichier modifié sur place, et son texte tel qu'il est sur le disque.
#[derive(Clone, Debug)]
struct Followed {
    file: OutsideFile,
    original: Arc<Original>,
}

impl NoteFiles {
    /// `root` est le dossier de l'appli, modifiable (RG-41).
    pub fn new(root: &Path) -> Self {
        let notes = root.join(SESSION).join(NOTES);
        Self {
            trash: notes.join(TRASH),
            backups: notes.join(UNSAVED),
            notes,
            temporary: root.join(CACHE).join(TOOL).join(TEMPORARY),
            known: Arc::default(),
            outside: Arc::default(),
            old_names: Arc::default(),
            unlocked: Arc::default(),
        }
    }

    fn old_names(&self) -> MutexGuard<'_, BTreeMap<NoteId, String>> {
        self.old_names
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn file_name(&self, id: NoteId) -> String {
        let old = self.old_names().get(&id).cloned();
        old.unwrap_or_else(|| name_with(id, EXTENSION))
    }

    /// Les notes d'un dossier. Tout autre fichier est ignoré.
    fn ids(&self, folder: &Path) -> Vec<NoteId> {
        let mut ids = ids_with(folder, EXTENSION);
        let old_names = self.old_names();
        let old = old_names.iter();
        let old = old.filter(|(_, name)| folder.join(name).exists());
        ids.extend(old.map(|(id, _)| *id));
        ids
    }

    fn path(&self, id: NoteId) -> PathBuf {
        match self.followed(id) {
            Some(followed) => followed.file.path().to_owned(),
            None => self.notes.join(self.file_name(id)),
        }
    }

    // --- Fichiers modifiés sur place (RG-445) ---

    fn outsides(&self) -> MutexGuard<'_, BTreeMap<NoteId, Followed>> {
        self.outside.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn followed(&self, id: NoteId) -> Option<Followed> {
        self.outsides().get(&id).cloned()
    }

    pub fn follow_outside(&self, id: NoteId, file: &OutsideFile) {
        self.outsides().insert(
            id,
            Followed {
                file: file.clone(),
                original: Arc::default(),
            },
        );
    }

    pub fn forget_outside(&self, id: NoteId) {
        self.outsides().remove(&id);
        self.known().remove(&id);
    }

    fn set_original(&self, id: NoteId, original: Original) {
        if let Some(followed) = self.outsides().get_mut(&id) {
            followed.original = Arc::new(original);
        }
    }

    /// RG-444 : le contenu d'une nouvelle note. RG-781 : un `.ngbmd` garde son nom et son chiffrement, et se
    /// déverrouille d'abord (RG-526).
    pub fn import(&self, path: &Path, access: Access) -> Result<Note, ReadProblem> {
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        if outside_file::is_note(path) {
            let bytes = fs::read(path).map_err(|_| ReadProblem::Unreachable)?;
            let note = note_format::read_import(&bytes).map_err(|problem| match problem {
                FormatError::NotANote => ReadProblem::NotText,
                problem => ReadProblem::Format(problem),
            })?;
            if let Some(method) = note.protection.method()
                && access == Access::Usual
            {
                return Err(ReadProblem::Locked(method));
            }
            let is_named = !note.name.trim().is_empty();
            return Ok(Note {
                name: if is_named {
                    note.name
                } else {
                    name.into_owned()
                },
                ..note
            });
        }
        let original = read_original(path)?;
        Ok(Note {
            name: name.into_owned(),
            lines: original.copy(FileFormat::of(path)),
            ..Note::default()
        })
    }

    /// RG-464 : le source d'un `.md` modifié sur place. `from` : le texte d'où viennent ces lignes, si ce
    /// n'est pas celui du disque.
    pub fn markdown_source(&self, id: NoteId, lines: &Lines, from: Option<&str>) -> Option<Source> {
        let original = self.followed(id)?.original;
        Some(Source::of_markdown(&original.markdown(lines, from)))
    }

    fn trash_path(&self, id: NoteId) -> PathBuf {
        self.trash.join(self.file_name(id))
    }

    fn known(&self) -> MutexGuard<'_, BTreeMap<NoteId, Stamp>> {
        self.known.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Toutes les notes et la corbeille. RG-363 : ce qui y est depuis trop longtemps est effacé.
    pub fn open(&self, today: NaiveDate, kept: Kept) -> Opening {
        let index = Index::read(fs::read(self.notes.join(INDEX)).ok());
        let has_renamed_files = self.rename_old_files(&index);
        let mut trash = Vec::new();
        for id in self.ids(&self.trash) {
            let removed_on = index.removed.get(&id).copied().unwrap_or(today);
            // Si l'effacement échoue, la note reste visible, et un nouvel essai aura lieu.
            let days_left = trash::days_left(removed_on, today, kept);
            if days_left.is_some_and(|days| days <= 0) && self.erase(id).is_ok() {
                continue;
            }
            trash.extend(
                entry(&self.trash_path(id), id).map(|entry| RemovedNote { entry, removed_on }),
            );
        }
        let mut notes: Vec<Entry> = self
            .ids(&self.notes)
            .into_iter()
            .filter_map(|id| entry(&self.path(id), id))
            .collect();
        for (id, path) in &index.outside {
            // Un numéro ne sert qu'une fois : l'index a pu être changé à la main.
            let is_taken = notes.iter().any(|note| note.id == *id);
            if let Some(file) = OutsideFile::new(Path::new(path)).filter(|_| !is_taken) {
                self.follow_outside(*id, &file);
                notes.push(outside_entry(*id, file));
            }
        }
        self.list_backups(&mut notes, &trash);
        Opening {
            notes,
            trash,
            index,
            has_renamed_files,
        }
    }

    /// Le nombre de notes et leur taille, sans la corbeille. Les réglages le demandent parfois avant la
    /// première ouverture de l'outil : les anciens fichiers comptent aussi.
    pub fn measure(&self) -> (usize, u64) {
        let names = [EXTENSION, OLD_EXTENSION]
            .into_iter()
            .flat_map(|extension| {
                let ids = ids_with(&self.notes, extension).into_iter();
                ids.map(move |id| name_with(id, extension))
            });
        let stamps = names.filter_map(|name| Stamp::of(&self.notes.join(name)).ok());
        stamps.fold((0, 0), |(count, size), stamp| {
            (count + 1, size + stamp.size)
        })
    }

    pub fn folder(&self) -> &Path {
        &self.notes
    }

    /// Pour l'afficher : à partir de là, un changement fait ailleurs sera vu (RG-358).
    pub fn read(&self, id: NoteId) -> Result<Stored, ReadProblem> {
        let path = self.path(id);
        // L'état est relevé avant la lecture : un changement entre les deux sera donc vu.
        let stamp = Stamp::of(&path).map_err(|_| ReadProblem::Unreachable)?;
        let note = match self.followed(id) {
            None => read_note(&path)?,
            Some(followed) => {
                let original = read_original(&path)?;
                let lines = original.lines(followed.file.format);
                self.set_original(id, original);
                Note {
                    name: followed.file.name(),
                    lines,
                    ..Note::default()
                }
            }
        };
        let before = self.known().insert(id, stamp);
        Ok(Stored {
            note,
            is_unchanged: before == Some(stamp),
            file: Some(stamp.state()),
            is_backup: false,
        })
    }

    /// RG-358, « Utiliser le fichier » : ma version disparaît, copie de secours comprise.
    pub fn take(&self, id: NoteId) -> Result<Stored, ReadProblem> {
        let stored = self.read(id)?;
        self.check_lock(id, stored.note.protection, Access::Usual)?;
        self.forget_backup(id);
        Ok(stored)
    }

    /// RG-352, « Dupliquer » : le contenu seul.
    pub fn read_copy(&self, id: NoteId, access: Access) -> Result<Note, ReadProblem> {
        self.check_lock(id, self.shown_protection(id), access)?;
        let note = self.read_any_copy(id)?;
        // RG-528 : ce mode-là vient de la partie chiffrée.
        self.check_lock(id, note.protection, access)?;
        Ok(note)
    }

    fn read_any_copy(&self, id: NoteId) -> Result<Note, ReadProblem> {
        let followed = self.followed(id);
        // RG-458 : la version que je vois est dans la copie de secours.
        if let Some(backup) = self.backup(id) {
            let Some(followed) = followed else {
                return Ok(backup.note);
            };
            return Ok(Note {
                name: backup.note.name,
                lines: followed.file.format.as_note(backup.note.lines),
                ..Note::default()
            });
        }
        match followed {
            None => read_note(&self.path(id)),
            Some(followed) => self.import(followed.file.path(), Access::Usual),
        }
    }

    /// La copie de secours ne sert plus (RG-458).
    pub fn save(&self, id: NoteId, note: &Note) -> Result<FileState, Failure> {
        let file = self.write(id, note)?;
        self.forget_backup(id);
        Ok(file)
    }

    fn write(&self, id: NoteId, note: &Note) -> Result<FileState, Failure> {
        let path = self.path(id);
        let known = self.known().get(&id).copied();
        match Stamp::of(&path) {
            Ok(found) if Some(found) != known => return Err(Failure::ChangedOutside),
            // Un fichier supprimé ailleurs est réécrit : rien n'est écrasé.
            _ => {}
        }
        let result = match self.followed(id) {
            None => {
                // RG-525 : jamais en clair à la place.
                let written = note_format::write(note).ok_or(Failure::NotEncrypted)?;
                safe_file::replace(&self.temporary, &path, written.as_bytes())
            }
            Some(followed) => self.save_outside(id, &followed, note),
        };
        let stamp = result
            .and_then(|()| Stamp::of(&path))
            .map_err(|error| failure(&error))?;
        self.known().insert(id, stamp);
        Ok(stamp.state())
    }

    fn save_outside(&self, id: NoteId, followed: &Followed, note: &Note) -> io::Result<()> {
        let Followed { file, original } = followed;
        // RG-468 : ce que je vois dans le source, tel quel. Chaque ligne garde sa fin de ligne.
        let written = match self.exact_source(id, note) {
            Some(source) => original.write(&source.lines, FileFormat::Text),
            None => original.write(&note.lines, file.format),
        };
        // Un raccourci vers un autre fichier : c'est cet autre fichier qui change.
        let target = fs::canonicalize(file.path()).unwrap_or_else(|_| file.path().to_owned());
        safe_file::export(&target, &written)?;
        if let Some(original) = Original::read(&written) {
            self.set_original(id, original);
        }
        Ok(())
    }

    /// RG-464 : le texte exact d'un `.md` ouvert dans le source, ou qui en revient. Rien sinon.
    fn exact_source(&self, id: NoteId, note: &Note) -> Option<Source> {
        let from = note.file_text.as_deref();
        let returned = || self.markdown_source(id, &note.lines, Some(from?));
        note.source.clone().or_else(returned)
    }

    /// Le nom est dans le fichier de la note, et change sans enregistrer le reste (RG-450). `is_open` : la
    /// note est en mémoire. Rend son fichier, ou rien si elle n'a que sa copie de secours.
    pub fn rename(
        &self,
        id: NoteId,
        name: String,
        is_open: bool,
    ) -> Result<Option<FileState>, Failure> {
        self.change(id, is_open, |note| {
            note.name.clone_from(&name);
            Ok(())
        })
    }

    /// RG-522, RG-524 : le fichier et sa copie de secours, chacun de son côté. Comme `rename`, sans
    /// enregistrer le reste.
    pub fn protect(
        &self,
        id: NoteId,
        protection: Protection,
        is_open: bool,
        access: Access,
    ) -> Result<Option<FileState>, Failure> {
        self.change(id, is_open, |note| {
            // RG-527
            if let Some(method) = self.needed_method(id, note.protection, access) {
                return Err(Failure::Locked(method));
            }
            note.protection = protection;
            Ok(())
        })
    }

    fn change(
        &self,
        id: NoteId,
        is_open: bool,
        change: impl Fn(&mut Note) -> Result<(), Failure>,
    ) -> Result<Option<FileState>, Failure> {
        let backup = self.backup(id);
        let found = Stamp::of(&self.path(id)).ok();
        let expected = match &backup {
            Some(backup) => Some(backup.base),
            None => is_open.then(|| self.known().get(&id).copied()),
        };
        // RG-358 : mes changements partent d'une autre version du fichier.
        if expected.is_some_and(|expected| expected != found) {
            return Err(Failure::ChangedOutside);
        }
        let mut file = None;
        if found.is_some() || backup.is_none() {
            let mut note = self.read(id).map_err(|_| Failure::Other)?.note;
            change(&mut note)?;
            file = Some(self.write(id, &note)?);
        }
        if let Some(Backup { mut note, .. }) = backup {
            change(&mut note)?;
            self.back_up(id, &note)?;
        }
        Ok(file)
    }

    /// RG-355. Sans gravité en cas d'échec : les notes seront toutes retrouvées.
    pub fn save_index(&self, index: &Index) {
        if let Ok(bytes) = serde_json::to_vec(index) {
            let _ = safe_file::replace(&self.temporary, &self.notes.join(INDEX), &bytes);
        }
    }

    /// RG-358, « Conserver la version affichée » : l'autre passe dans la note `other`, telle quelle. Rien si le
    /// fichier n'existe plus.
    pub fn move_aside(&self, id: NoteId, other: NoteId) -> Result<Option<Entry>, Failure> {
        if let Some(followed) = self.followed(id) {
            return self.copy_aside(id, &followed, other);
        }
        let path = self.path(other);
        match fs::rename(self.path(id), &path) {
            Ok(()) => Ok(entry(&path, other)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(failure(&error)),
        }
    }

    /// RG-445 : un fichier modifié sur place ne change pas de nom. Son autre version devient une note.
    fn copy_aside(
        &self,
        id: NoteId,
        followed: &Followed,
        other: NoteId,
    ) -> Result<Option<Entry>, Failure> {
        let path = followed.file.path();
        let stamp = match Stamp::of(path) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            stamp => stamp.map_err(|error| failure(&error))?,
        };
        let note = self
            .import(path, Access::Usual)
            .map_err(|_| Failure::Other)?;
        self.save(other, &note)?;
        // Cette version est à l'abri : la mienne peut la remplacer.
        self.known().insert(id, stamp);
        Ok(entry(&self.path(other), other))
    }

    // --- Corbeille (RG-361 à RG-363) ---

    /// `unsaved` : ce qui n'est pas encore dans son fichier. La corbeille garde ce que je voyais.
    pub fn remove(&self, id: NoteId, unsaved: Option<&Note>) -> Result<(), Failure> {
        if let Some(note) = unsaved {
            self.save(id, note)?;
        } else if self.backup(id).is_some() {
            self.save_backup(id)?;
        }
        fs::create_dir_all(&self.trash)
            .and_then(|()| fs::rename(self.path(id), self.trash_path(id)))
            .map_err(|error| failure(&error))
    }

    pub fn restore(&self, id: NoteId) -> Result<(), Failure> {
        let (path, removed) = (self.path(id), self.trash_path(id));
        if path.exists() {
            // Elle n'a jamais pu être déplacée. Sinon, un renommage remplacerait sans rien dire un
            // fichier déposé là entre-temps.
            return if removed.exists() {
                Err(Failure::Other)
            } else {
                Ok(())
            };
        }
        fs::rename(removed, path).map_err(|error| failure(&error))
    }

    pub fn erase(&self, id: NoteId) -> Result<(), Failure> {
        match fs::remove_file(self.trash_path(id)) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(failure(&error)),
            _ => Ok(()),
        }
    }
}

fn name_with(id: NoteId, extension: &str) -> String {
    format!("{id}.{extension}")
}

fn ids_with(folder: &Path, extension: &str) -> Vec<NoteId> {
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    let ids = entries.filter_map(|entry| {
        let name = entry.file_name();
        let name = name.to_str()?;
        let id = name.strip_suffix(extension)?.strip_suffix('.')?;
        // `03.ngbmd` n'est pas la note 3.
        let id = id.parse().ok();
        id.filter(|id| name_with(*id, extension) == name)
    });
    ids.collect()
}

fn read_note(path: &Path) -> Result<Note, ReadProblem> {
    let bytes = fs::read(path).map_err(|_| ReadProblem::Unreachable)?;
    note_format::read(&bytes).map_err(ReadProblem::Format)
}

/// La ligne d'une note dans la liste. Seul le début de son fichier est lu.
fn entry(path: &Path, id: NoteId) -> Option<Entry> {
    // Disparu entre-temps.
    let stamp = Stamp::of(path).ok()?;
    let start = read_name(path);
    let is_readable = start.is_some();
    let (name, protection) = start.unzip();
    Some(Entry {
        id,
        // RG-417 : sans nom lisible, celui du fichier.
        name: name
            .filter(|name| !name.trim().is_empty())
            .or_else(|| Some(path.file_name()?.to_string_lossy().into_owned()))
            .unwrap_or_default(),
        modified: stamp.seconds(),
        has_file: true,
        is_readable,
        bytes: stamp.bytes(),
        file_bytes: Some(stamp.bytes()),
        protection: protection.unwrap_or_default(),
        ..Entry::default()
    })
}

/// RG-445 : un fichier déplacé ou supprimé reste dans la liste, comme illisible.
fn outside_entry(id: NoteId, file: OutsideFile) -> Entry {
    let stamp = Stamp::of(file.path()).ok();
    Entry {
        id,
        name: file.name(),
        modified: stamp.map_or(0, Stamp::seconds),
        has_file: true,
        is_readable: stamp.is_some(),
        bytes: stamp.map_or(0, Stamp::bytes),
        file_bytes: stamp.map(Stamp::bytes),
        outside: Some(file),
        ..Entry::default()
    }
}

fn read_original(path: &Path) -> Result<Original, ReadProblem> {
    let bytes = fs::read(path).map_err(|_| ReadProblem::Unreachable)?;
    Original::read(&bytes).ok_or(ReadProblem::NotText)
}

fn read_name(path: &Path) -> Option<(String, Protection)> {
    note_format::read_name(&read_start(path)?).ok()
}

/// De quoi lire le nom, sans lire tout le fichier.
fn read_start(path: &Path) -> Option<Vec<u8>> {
    let mut start = Vec::new();
    let file = File::open(path).ok()?;
    let limit = u64::try_from(LONGEST_HEADER).ok()?;
    file.take(limit).read_to_end(&mut start).ok()?;
    Some(start)
}

fn failure(error: &io::Error) -> Failure {
    match error.kind() {
        io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded => Failure::DiskFull,
        _ => Failure::Other,
    }
}
