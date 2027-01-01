//! Chiffre un secret avec le compte Windows de l'utilisateur (DPAPI, RG-237). Aucune clé à ranger :
//! Windows la garde, et un autre compte ou un autre PC ne peut pas le lire.

#[cfg(test)]
#[path = "user_secret_test.rs"]
mod user_secret_test;

#[cfg(windows)]
pub use windows_dpapi::{protect, unprotect};

#[cfg(windows)]
#[expect(
    unsafe_code,
    reason = "Rust ne propose pas le chiffrement lié au compte Windows : il faut appeler Windows"
)]
mod windows_dpapi {
    use std::{ptr, slice};

    use windows_sys::Win32::{
        Foundation::LocalFree,
        Security::Cryptography::{
            CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
        },
    };

    /// `None` si Windows refuse.
    pub fn protect(secret: &[u8]) -> Option<Vec<u8>> {
        let input = blob(secret)?;
        let mut output = empty();
        // SAFETY : `input` désigne `secret`, qui vit jusqu'au retour et n'est que lu. Les pointeurs nuls
        // sont permis. `output` est rempli par Windows, puis pris en charge par `take`.
        let is_done = unsafe {
            CryptProtectData(
                &raw const input,
                ptr::null(),
                ptr::null(),
                ptr::null(),
                ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &raw mut output,
            )
        };
        (is_done != 0).then(|| take(output))
    }

    /// `None` si ce n'est pas un secret de ce compte.
    pub fn unprotect(protected: &[u8]) -> Option<Vec<u8>> {
        let input = blob(protected)?;
        let mut output = empty();
        // SAFETY : comme dans `protect`.
        let is_done = unsafe {
            CryptUnprotectData(
                &raw const input,
                ptr::null_mut(),
                ptr::null(),
                ptr::null(),
                ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &raw mut output,
            )
        };
        (is_done != 0).then(|| take(output))
    }

    fn blob(bytes: &[u8]) -> Option<CRYPT_INTEGER_BLOB> {
        Some(CRYPT_INTEGER_BLOB {
            cbData: bytes.len().try_into().ok()?,
            pbData: bytes.as_ptr().cast_mut(),
        })
    }

    fn empty() -> CRYPT_INTEGER_BLOB {
        CRYPT_INTEGER_BLOB {
            cbData: 0,
            pbData: ptr::null_mut(),
        }
    }

    /// Copie ce que Windows vient d'écrire, et rend sa mémoire.
    fn take(output: CRYPT_INTEGER_BLOB) -> Vec<u8> {
        if output.pbData.is_null() {
            return Vec::new();
        }
        // SAFETY : après une réussite, `pbData` désigne `cbData` octets, à libérer une seule fois avec
        // `LocalFree`. La copie est faite avant.
        unsafe {
            let bytes = slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec();
            LocalFree(output.pbData.cast());
            bytes
        }
    }
}

/// L'appli n'existe que pour Windows. Ailleurs, elle est seulement testée : un faux chiffrement suffit
/// pour vérifier que rien n'est écrit en clair.
#[cfg(not(windows))]
const FAKE_START: &[u8] = b"fake:";

/// Pour les tests : le faux Windows refuse un secret qui contient ces mots.
#[cfg(any(test, not(windows)))]
pub const REFUSED: &str = "refusé-par-windows";

#[cfg(not(windows))]
pub fn protect(secret: &[u8]) -> Option<Vec<u8>> {
    let refused = REFUSED.as_bytes();
    if secret.windows(refused.len()).any(|part| part == refused) {
        return None;
    }
    let hidden = secret.iter().map(|byte| byte ^ 0x5a);
    Some(FAKE_START.iter().copied().chain(hidden).collect())
}

#[cfg(not(windows))]
pub fn unprotect(protected: &[u8]) -> Option<Vec<u8>> {
    let hidden = protected.strip_prefix(FAKE_START)?;
    Some(hidden.iter().map(|byte| byte ^ 0x5a).collect())
}
