//! Le fichier `.ngbbackup` : lu et écrit par morceaux, sans jamais être entier en mémoire (F-101, ADR 0057).
//! Sans egui (RG-19).
//!
//! Un en-tête lisible, puis le contrôle de cet en-tête s'il y a un mot de passe, puis les fichiers à la suite,
//! puis le contrôle du tout.

use std::{
    fs::File,
    io::{self, BufReader, Read, Seek as _, SeekFrom, Write},
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use aes::Aes256;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use chrono::NaiveDateTime;
use ctr::{
    Ctr128BE,
    cipher::{KeyIvInit as _, StreamCipher as _},
};
use hmac::{Hmac, KeyInit as _, Mac as _};
use pbkdf2::pbkdf2_hmac;
use sha2::{Digest as _, Sha256};
use update_protocol::Version;
use zeroize::Zeroizing;

use super::{
    secret::Secret,
    worker::{Cancel, Cancelled},
};

#[cfg(test)]
#[path = "backup_file_test.rs"]
mod backup_file_test;

pub const EXTENSION: &str = "ngbbackup";
const MAGIC: &str = "ngblays-backup: ";
const VERSION: u32 = 1;
const APP: &str = "app: ";
const DATE: &str = "date: ";
const DATE_FORMAT: &str = "%Y-%m-%d %H:%M:%S";
const SALT: &str = "salt: ";
const ROUNDS: &str = "rounds: ";
const HEADER_END: &str = "---\n";
const LONGEST_HEADER: usize = 1024;
/// Le conseil de l'OWASP pour PBKDF2 avec SHA-256. Un test n'a rien à protéger.
const WRITTEN_ROUNDS: u32 = if cfg!(test) { 10 } else { 600_000 };
/// Un fichier piégé ferait sinon calculer l'appli pendant des heures.
const MOST_ROUNDS: u32 = 10_000_000;
const SALT_SIZE: usize = 32;
const TAG_SIZE: usize = 32;
/// Un morceau lu, chiffré et écrit à la fois.
const BLOCK: usize = 64 * 1024;
const LONGEST_NAME: usize = 4096;

const END: u8 = 0;
const PLAIN: u8 = 1;
const SEALED: u8 = 2;

/// Pourquoi une sauvegarde ou une restauration s'est arrêtée (RG-773). RG-15 : sans aucun contenu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    NotABackup,
    /// D'une version plus récente de l'appli.
    Newer,
    WrongPassword,
    Damaged,
    /// Un de ses fichiers sortirait du dossier de l'appli.
    Outside,
    DiskFull,
    /// Windows a refusé de chiffrer de nouveau une note.
    NotEncrypted,
    /// RG-770 : du contenu chiffré, et pas de mot de passe.
    NeedsPassword,
    /// Le disque ou les droits.
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    Cancelled,
    Failed(Failure),
}

impl From<Cancelled> for Stop {
    fn from(_: Cancelled) -> Self {
        Self::Cancelled
    }
}

impl From<Failure> for Stop {
    fn from(failure: Failure) -> Self {
        Self::Failed(failure)
    }
}

impl From<io::Error> for Stop {
    fn from(error: io::Error) -> Self {
        Self::Failed(match error.kind() {
            io::ErrorKind::UnexpectedEof => Failure::Damaged,
            io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded => Failure::DiskFull,
            _ => Failure::Other,
        })
    }
}

/// Où en est le travail, en octets. Lu par l'interface pendant que l'autre fil avance.
#[derive(Default)]
pub struct Progress {
    done: AtomicU64,
    total: AtomicU64,
}

impl Progress {
    pub fn start(&self, total: u64) {
        self.done.store(0, Ordering::Relaxed);
        self.total.store(total, Ordering::Relaxed);
    }

    fn add(&self, bytes: usize) {
        self.done.fetch_add(bytes as u64, Ordering::Relaxed);
    }

    /// Un fichier est en cours d'écriture ou de lecture.
    pub fn has_started(&self) -> bool {
        self.total.load(Ordering::Relaxed) > 0
    }

    /// De 0 à 1.
    pub fn part(&self) -> f32 {
        let total = self.total.load(Ordering::Relaxed).max(1);
        (self.done.load(Ordering::Relaxed) as f32 / total as f32).min(1.0)
    }
}

/// Ce que l'en-tête dit à tout le monde.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct About {
    pub app: Version,
    pub date: NaiveDateTime,
}

/// Ce qui précède le contenu d'un fichier.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// Avec des « / », depuis le dossier de l'appli.
    pub name: String,
    pub modified: SystemTime,
    pub size: u64,
    /// RG-776 : à chiffrer de nouveau avec le compte Windows.
    pub is_sealed: bool,
}

/// Le contrôle du fichier : avec le mot de passe, personne d'autre ne peut le refaire.
enum Check {
    Digest(Sha256),
    Mac(Box<Hmac<Sha256>>),
}

impl Check {
    fn update(&mut self, bytes: &[u8]) {
        match self {
            Self::Digest(digest) => digest.update(bytes),
            Self::Mac(mac) => mac.update(bytes),
        }
    }

    fn finish(self) -> [u8; TAG_SIZE] {
        match self {
            Self::Digest(digest) => digest.finalize().into(),
            Self::Mac(mac) => mac.finalize().into_bytes().into(),
        }
    }
}

type Cipher = Ctr128BE<Aes256>;

struct Keys {
    encryption: Zeroizing<[u8; 32]>,
    check: Zeroizing<[u8; 32]>,
}

impl Keys {
    fn new(password: &Secret, salt: &[u8], rounds: u32) -> Self {
        let mut main = Zeroizing::new([0; 32]);
        pbkdf2_hmac::<Sha256>(password.bytes(), salt, rounds, &mut *main);
        // Deux clés sans lien entre elles, tirées de la première.
        let derived = |name: &[u8]| {
            let mut mac = mac_of(&main);
            mac.update(name);
            Zeroizing::new(mac.finalize().into_bytes().into())
        };
        Self {
            encryption: derived(b"encryption"),
            check: derived(b"check"),
        }
    }

    /// Le sel donne une nouvelle clé à chaque sauvegarde : le compteur peut toujours partir de zéro.
    fn cipher(&self) -> Cipher {
        Cipher::new(&(*self.encryption).into(), &[0; 16].into())
    }

    fn header_tag(&self, header: &[u8]) -> [u8; TAG_SIZE] {
        let mut mac = mac_of(&self.check);
        mac.update(b"header");
        mac.update(header);
        mac.finalize().into_bytes().into()
    }
}

fn mac_of(key: &[u8; 32]) -> Hmac<Sha256> {
    Hmac::new_from_slice(key).expect("HMAC accepts any key size")
}

// --- Écriture ---

pub struct Writer<W> {
    out: W,
    cipher: Option<Cipher>,
    check: Check,
    buffer: Vec<u8>,
}

impl<W: Write> Writer<W> {
    /// `notes` : leur nombre, pour la confirmation de RG-774.
    pub fn new(
        mut out: W,
        about: About,
        notes: u32,
        password: Option<&Secret>,
    ) -> io::Result<Self> {
        let About { app, date } = about;
        let date = date.format(DATE_FORMAT);
        let mut header = format!("{MAGIC}{VERSION}\n{APP}{app}\n{DATE}{date}\n");
        let mut keys = None;
        if let Some(password) = password {
            let mut salt = [0; SALT_SIZE];
            getrandom::fill(&mut salt).map_err(io::Error::other)?;
            let written = STANDARD.encode(salt);
            header += &format!("{SALT}{written}\n{ROUNDS}{WRITTEN_ROUNDS}\n");
            keys = Some(Keys::new(password, &salt, WRITTEN_ROUNDS));
        }
        header += HEADER_END;
        out.write_all(header.as_bytes())?;
        let mut writer = match keys {
            None => Self {
                out,
                cipher: None,
                check: Check::Digest(Sha256::new()),
                buffer: Vec::with_capacity(BLOCK),
            },
            Some(keys) => {
                out.write_all(&keys.header_tag(header.as_bytes()))?;
                Self {
                    out,
                    cipher: Some(keys.cipher()),
                    check: Check::Mac(Box::new(mac_of(&keys.check))),
                    buffer: Vec::with_capacity(BLOCK),
                }
            }
        };
        writer.check.update(header.as_bytes());
        writer.put(&notes.to_le_bytes())?;
        Ok(writer)
    }

    fn put(&mut self, bytes: &[u8]) -> io::Result<()> {
        for part in bytes.chunks(BLOCK) {
            self.buffer.clear();
            self.buffer.extend_from_slice(part);
            if let Some(cipher) = &mut self.cipher {
                cipher.apply_keystream(&mut self.buffer);
            }
            // Le contrôle porte sur ce qui est chiffré : il se vérifie sans rien déchiffrer.
            self.check.update(&self.buffer);
            self.out.write_all(&self.buffer)?;
        }
        Ok(())
    }

    pub fn add(
        &mut self,
        entry: &Entry,
        content: &mut dyn Read,
        cancel: &Cancel,
        progress: &Progress,
    ) -> Result<(), Stop> {
        let name = entry.name.as_bytes();
        let length = u16::try_from(name.len()).map_err(|_| Failure::Other)?;
        let since = entry.modified.duration_since(UNIX_EPOCH);
        let since = since.unwrap_or_default();
        self.put(&[if entry.is_sealed { SEALED } else { PLAIN }])?;
        self.put(&length.to_le_bytes())?;
        self.put(name)?;
        self.put(&since.as_secs().to_le_bytes())?;
        self.put(&since.subsec_nanos().to_le_bytes())?;
        self.put(&entry.size.to_le_bytes())?;
        let mut block = vec![0; BLOCK];
        let mut left = entry.size;
        while left > 0 {
            cancel.check()?;
            let part = &mut block[..size_of_block(left)];
            // Un fichier plus court que prévu : la sauvegarde serait illisible.
            content.read_exact(part).map_err(|_| Failure::Other)?;
            self.put(part)?;
            progress.add(part.len());
            left -= part.len() as u64;
        }
        Ok(())
    }

    /// Sans cet appel, le fichier est refusé à la lecture.
    pub fn finish(mut self) -> io::Result<W> {
        self.put(&[END])?;
        self.out.write_all(&self.check.finish())?;
        Ok(self.out)
    }
}

fn size_of_block(left: u64) -> usize {
    usize::try_from(left).map_or(BLOCK, |left| left.min(BLOCK))
}

// --- Lecture ---

/// Une sauvegarde dont seul l'en-tête est lu.
pub struct Backup {
    file: File,
    pub about: About,
    header: Vec<u8>,
    /// Le sel, le nombre de tours, et le contrôle de l'en-tête.
    lock: Option<(Vec<u8>, u32, [u8; TAG_SIZE])>,
    /// Entre l'en-tête et le contrôle final.
    size: u64,
}

impl Backup {
    /// `app` : la version de l'appli, qui ne sait pas lire les données d'une plus récente.
    pub fn open(path: &Path, app: Version) -> Result<Self, Stop> {
        let mut file = File::open(path)?;
        let mut start = Vec::new();
        (&file)
            .take(LONGEST_HEADER as u64)
            .read_to_end(&mut start)?;
        let (about, lock, length) = read_header(&start)?;
        if about.app > app {
            return Err(Failure::Newer.into());
        }
        let mut header = start;
        header.truncate(length);
        file.seek(SeekFrom::Start(length as u64))?;
        let lock = match lock {
            None => None,
            Some((salt, rounds)) => {
                let mut tag = [0; TAG_SIZE];
                file.read_exact(&mut tag)?;
                Some((salt, rounds, tag))
            }
        };
        let around = header.len() + TAG_SIZE * (1 + usize::from(lock.is_some()));
        let size = file.metadata()?.len().checked_sub(around as u64);
        Ok(Self {
            size: size.ok_or(Failure::Damaged)?,
            file,
            about,
            header,
            lock,
        })
    }

    pub fn needs_password(&self) -> bool {
        self.lock.is_some()
    }

    fn keys(&self, password: Option<&Secret>) -> Result<Option<Keys>, Stop> {
        let Some((salt, rounds, tag)) = &self.lock else {
            return Ok(None);
        };
        let password = password.ok_or(Failure::WrongPassword)?;
        let keys = Keys::new(password, salt, *rounds);
        // Un en-tête abîmé donne le même message : rien ne permet de les distinguer.
        if keys.header_tag(&self.header) != *tag {
            return Err(Failure::WrongPassword.into());
        }
        Ok(Some(keys))
    }

    fn contents(&mut self, keys: Option<&Keys>) -> Result<Contents<'_>, Stop> {
        let mut check = match keys {
            None => Check::Digest(Sha256::new()),
            Some(keys) => Check::Mac(Box::new(mac_of(&keys.check))),
        };
        check.update(&self.header);
        let start = self.header.len() + if keys.is_some() { TAG_SIZE } else { 0 };
        self.file.seek(SeekFrom::Start(start as u64))?;
        Ok(Contents {
            input: BufReader::with_capacity(BLOCK, &self.file),
            cipher: keys.map(Keys::cipher),
            check,
            left: self.size,
        })
    }

    /// RG-773 : contrôle le fichier entier avant d'en déchiffrer la moindre partie, puis le rend prêt à lire.
    pub fn read(
        &mut self,
        password: Option<&Secret>,
        cancel: &Cancel,
        progress: &Progress,
    ) -> Result<(u32, Contents<'_>), Stop> {
        let keys = self.keys(password)?;
        // Une fois pour contrôler, une fois pour lire.
        progress.start(2 * self.size);
        let mut whole = self.contents(keys.as_ref())?;
        whole.cipher = None;
        whole.copy(whole.left, &mut io::sink(), cancel, progress)?;
        whole.finish()?;
        let mut contents = self.contents(keys.as_ref())?;
        let mut notes = [0; 4];
        contents.take(&mut notes)?;
        Ok((u32::from_le_bytes(notes), contents))
    }
}

type Lock = Option<(Vec<u8>, u32)>;

/// Rend aussi la taille de l'en-tête.
fn read_header(start: &[u8]) -> Result<(About, Lock, usize), Failure> {
    let rest = start.strip_prefix(MAGIC.as_bytes());
    let rest = rest.ok_or(Failure::NotABackup)?;
    let end = HEADER_END.as_bytes();
    let length = start.windows(end.len()).position(|part| part == end);
    let version = rest.split(|byte| *byte == b'\n').next();
    let version = version.and_then(|version| str::from_utf8(version).ok()?.parse::<u32>().ok());
    match version {
        // Seule cette ligne garde son sens dans toutes les versions.
        Some(version) if version > VERSION => return Err(Failure::Newer),
        Some(VERSION) => {}
        _ => return Err(Failure::Damaged),
    }
    let length = length.ok_or(Failure::Damaged)?;
    let header = str::from_utf8(&start[..length]).map_err(|_| Failure::Damaged)?;
    let find = |name: &str| header.lines().find_map(|line| line.strip_prefix(name));
    let app = find(APP).and_then(|app| app.parse().ok());
    let date = find(DATE).and_then(|date| NaiveDateTime::parse_from_str(date, DATE_FORMAT).ok());
    let about = About {
        app: app.ok_or(Failure::Damaged)?,
        date: date.ok_or(Failure::Damaged)?,
    };
    let lock = match (find(SALT), find(ROUNDS)) {
        (None, None) => None,
        (Some(salt), Some(rounds)) => {
            let salt = STANDARD.decode(salt).map_err(|_| Failure::Damaged)?;
            let rounds = rounds.parse().ok();
            let rounds = rounds.filter(|rounds| (1..=MOST_ROUNDS).contains(rounds));
            Some((salt, rounds.ok_or(Failure::Damaged)?))
        }
        _ => return Err(Failure::Damaged),
    };
    Ok((about, lock, length + end.len()))
}

/// Les fichiers d'une sauvegarde, l'un après l'autre.
pub struct Contents<'a> {
    input: BufReader<&'a File>,
    cipher: Option<Cipher>,
    check: Check,
    left: u64,
}

impl Contents<'_> {
    fn take(&mut self, bytes: &mut [u8]) -> Result<(), Stop> {
        let size = bytes.len() as u64;
        self.left = self.left.checked_sub(size).ok_or(Failure::Damaged)?;
        self.input.read_exact(bytes)?;
        self.check.update(bytes);
        if let Some(cipher) = &mut self.cipher {
            cipher.apply_keystream(bytes);
        }
        Ok(())
    }

    fn number<const SIZE: usize>(&mut self) -> Result<[u8; SIZE], Stop> {
        let mut bytes = [0; SIZE];
        self.take(&mut bytes)?;
        Ok(bytes)
    }

    /// Le fichier suivant, dont `copy` donne ensuite le contenu. Rien à la fin.
    pub fn next_entry(&mut self) -> Result<Option<Entry>, Stop> {
        let [kind] = self.number()?;
        if kind == END {
            let is_whole = self.left == 0;
            return if is_whole {
                Ok(None)
            } else {
                Err(Failure::Damaged.into())
            };
        }
        if kind != PLAIN && kind != SEALED {
            return Err(Failure::Damaged.into());
        }
        let length = usize::from(u16::from_le_bytes(self.number()?));
        if length > LONGEST_NAME {
            return Err(Failure::Damaged.into());
        }
        let mut name = vec![0; length];
        self.take(&mut name)?;
        let seconds = Duration::from_secs(u64::from_le_bytes(self.number()?));
        let nanos = Duration::from_nanos(u32::from_le_bytes(self.number()?).into());
        let modified = seconds
            .checked_add(nanos)
            .and_then(|since| UNIX_EPOCH.checked_add(since));
        let size = u64::from_le_bytes(self.number()?);
        if size > self.left {
            return Err(Failure::Damaged.into());
        }
        Ok(Some(Entry {
            name: String::from_utf8(name).map_err(|_| Failure::Damaged)?,
            modified: modified.ok_or(Failure::Damaged)?,
            size,
            is_sealed: kind == SEALED,
        }))
    }

    pub fn copy(
        &mut self,
        size: u64,
        out: &mut dyn Write,
        cancel: &Cancel,
        progress: &Progress,
    ) -> Result<(), Stop> {
        let mut block = vec![0; BLOCK];
        let mut left = size;
        while left > 0 {
            cancel.check()?;
            let part = &mut block[..size_of_block(left)];
            self.take(part)?;
            out.write_all(part)?;
            progress.add(part.len());
            left -= part.len() as u64;
        }
        Ok(())
    }

    /// Contrôle le tout : le fichier a aussi pu changer entre les deux lectures.
    pub fn finish(mut self) -> Result<(), Stop> {
        let mut tag = [0; TAG_SIZE];
        self.input.read_exact(&mut tag)?;
        if self.left == 0 && self.check.finish() == tag {
            Ok(())
        } else {
            Err(Failure::Damaged.into())
        }
    }
}
