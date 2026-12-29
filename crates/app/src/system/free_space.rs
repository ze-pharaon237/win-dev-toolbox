//! La place libre sur un disque (RG-291).

use std::path::Path;

/// En octets, pour mon compte. Le dossier peut ne pas exister encore. `None` si Windows ne répond pas.
#[cfg(windows)]
#[expect(
    unsafe_code,
    reason = "Rust ne donne pas la place libre d'un disque : il faut appeler Windows"
)]
pub fn of(folder: &Path) -> Option<u64> {
    use std::{os::windows::ffi::OsStrExt as _, ptr};

    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;

    let folder = folder.ancestors().find(|folder| folder.is_dir())?;
    // Windows attend de l'UTF-16 terminé par un zéro.
    let folder: Vec<u16> = folder.as_os_str().encode_wide().chain([0]).collect();
    let mut free = 0;
    // SAFETY : le chemin finit par un zéro et vit jusqu'au retour, comme `free`. Les deux autres
    // réponses ne sont pas demandées, ce que des pointeurs nuls indiquent.
    let is_known = unsafe {
        GetDiskFreeSpaceExW(folder.as_ptr(), &mut free, ptr::null_mut(), ptr::null_mut())
    };
    (is_known != 0).then_some(free)
}

/// Linux ne sert qu'aux tests, qui donnent leur propre valeur.
#[cfg(not(windows))]
pub fn of(_folder: &Path) -> Option<u64> {
    None
}
