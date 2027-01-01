//! Un fichier lu directement là où Windows le garde, sans copie dans la mémoire de l'appli (evol-0008).
//! Seulement pour un fichier de Windows que personne ne modifie, comme une police.

use std::path::Path;

/// Le contenu du fichier. Sous Linux, qui ne sert qu'aux tests, une copie suffit.
pub struct MappedFile(
    #[cfg(windows)] windows_view::View,
    #[cfg(not(windows))] Vec<u8>,
);

impl MappedFile {
    /// Rien si le fichier manque, est vide ou ne s'ouvre pas.
    pub fn open(path: &Path) -> Option<Self> {
        #[cfg(windows)]
        let content = windows_view::View::open(path);
        #[cfg(not(windows))]
        let content = std::fs::read(path).ok().filter(|bytes| !bytes.is_empty());
        content.map(Self)
    }
}

impl AsRef<[u8]> for MappedFile {
    fn as_ref(&self) -> &[u8] {
        #[cfg(windows)]
        return self.0.bytes();
        #[cfg(not(windows))]
        return &self.0;
    }
}

#[cfg(windows)]
#[expect(
    unsafe_code,
    reason = "Rust ne sait pas lire un fichier sans le copier : il faut appeler Windows"
)]
mod windows_view {
    use std::{
        fs::{File, OpenOptions},
        os::windows::{
            fs::OpenOptionsExt as _,
            io::{AsRawHandle as _, FromRawHandle as _, OwnedHandle},
        },
        path::Path,
        ptr, slice,
    };

    use windows_sys::Win32::{
        Storage::FileSystem::{FILE_SHARE_DELETE, FILE_SHARE_READ},
        System::Memory::{
            CreateFileMappingW, FILE_MAP_READ, MEMORY_MAPPED_VIEW_ADDRESS, MapViewOfFile,
            PAGE_READONLY, UnmapViewOfFile,
        },
    };

    pub struct View {
        address: MEMORY_MAPPED_VIEW_ADDRESS,
        length: usize,
        /// Tant qu'il est ouvert, Windows refuse qu'un programme écrive dedans.
        _file: File,
    }

    // SAFETY : la vue est en lecture seule, et rien ne la change avant `drop`. Plusieurs fils peuvent
    // donc la lire en même temps.
    unsafe impl Send for View {}
    // SAFETY : comme ci-dessus.
    unsafe impl Sync for View {}

    impl View {
        pub fn open(path: &Path) -> Option<Self> {
            let file = OpenOptions::new()
                .read(true)
                .share_mode(FILE_SHARE_READ | FILE_SHARE_DELETE)
                .open(path)
                .ok()?;
            let length = usize::try_from(file.metadata().ok()?.len()).ok()?;
            // SAFETY : le fichier est ouvert, et les pointeurs nuls demandent les choix par défaut. Zéro
            // pour la taille : celle du fichier. Un fichier vide est refusé.
            let mapping = unsafe {
                let handle = file.as_raw_handle();
                CreateFileMappingW(handle, ptr::null(), PAGE_READONLY, 0, 0, ptr::null())
            };
            if mapping.is_null() {
                return None;
            }
            // SAFETY : Windows vient de donner ce numéro, et personne d'autre ne le ferme.
            let mapping = unsafe { OwnedHandle::from_raw_handle(mapping) };
            // SAFETY : le numéro est valable. La vue le garde en vie elle-même une fois créée.
            let address = unsafe { MapViewOfFile(mapping.as_raw_handle(), FILE_MAP_READ, 0, 0, 0) };
            (!address.Value.is_null()).then_some(Self {
                address,
                length,
                _file: file,
            })
        }

        pub fn bytes(&self) -> &[u8] {
            // SAFETY : la vue couvre tout le fichier, dont `length` est la taille. Elle vit autant que
            // `self`, et personne ne peut écrire dans le fichier.
            unsafe { slice::from_raw_parts(self.address.Value.cast(), self.length) }
        }
    }

    impl Drop for View {
        fn drop(&mut self) {
            // SAFETY : l'adresse vient de `MapViewOfFile`, et n'est rendue qu'une fois.
            unsafe { UnmapViewOfFile(self.address) };
        }
    }
}
