//! Le mot de passe du compte Windows, demandé et contrôlé par Windows (RG-760 à RG-763).
//!
//! La fenêtre de Windows demande, mais ne contrôle pas : elle rend un bloc qui contient le mot de passe.
//! L'appli le transmet à Windows sans le lire, puis l'efface. `CREDUIWIN_GENERIC`, qui rendrait le mot de
//! passe en clair, n'est jamais utilisé.
#![expect(
    unsafe_code,
    reason = "Rust ne propose ni la fenêtre de mot de passe, ni son contrôle : il faut appeler Windows"
)]

use std::{ffi::c_void, ptr};

use windows_sys::Win32::{
    Foundation::{
        CloseHandle, ERROR_ACCESS_DENIED, ERROR_ACCOUNT_LOCKED_OUT, ERROR_CANCELLED,
        ERROR_INVALID_PASSWORD, ERROR_LOGON_FAILURE, ERROR_SUCCESS, HANDLE, LUID,
    },
    Security::{
        Authentication::Identity::{
            LSA_STRING, LsaConnectUntrusted, LsaDeregisterLogonProcess, LsaFreeReturnBuffer,
            LsaLogonUser, LsaNtStatusToWinError, SECURITY_LOGON_TYPE,
        },
        Credentials::{
            CREDUI_INFOW, CREDUIWIN_ENUMERATE_CURRENT_USER, CredUIPromptForWindowsCredentialsW,
        },
        EqualSid, GetTokenInformation, QUOTA_LIMITS, TOKEN_QUERY, TOKEN_SOURCE, TOKEN_USER,
        TokenUser,
    },
    System::{
        Com::CoTaskMemFree,
        Threading::{GetCurrentProcess, OpenProcessToken},
    },
};
use zeroize::Zeroize;

use super::windows_identity::{AppWindow, Obstacle, Verification};

/// RG-763 : un échec peut compter pour le blocage du compte, sur un PC d'entreprise.
const TRIES: u32 = 3;
/// Qui demande le contrôle, pour le journal de sécurité de Windows.
const ORIGIN: &[u8] = b"NgBlays";
const SOURCE: &[u8; 8] = b"NgBlays ";

/// Ce que rend la fenêtre de Windows. Effacé puis rendu dès qu'il ne sert plus, même après une erreur
/// (RG-762).
struct Sealed {
    bytes: *mut c_void,
    length: u32,
    /// Le programme de Windows qui sait contrôler ce bloc.
    package: u32,
}

impl Drop for Sealed {
    fn drop(&mut self) {
        if self.bytes.is_null() {
            return;
        }
        // SAFETY : Windows a rendu `length` octets à cette adresse, et l'appli est seule à les utiliser.
        // `zeroize` écrit vraiment ses zéros : le compilateur ne peut pas les juger inutiles.
        unsafe {
            std::slice::from_raw_parts_mut(self.bytes.cast::<u8>(), self.length as usize).zeroize();
            CoTaskMemFree(self.bytes);
        }
    }
}

/// Un accès donné par Windows, fermé à la fin.
struct Handle(HANDLE);

impl Drop for Handle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY : ouvert par l'appli, et fermé une seule fois.
            unsafe { CloseHandle(self.0) };
        }
    }
}

pub fn ask(window: AppWindow, message: &str) -> Verification {
    // Windows explique lui-même pourquoi la tentative précédente a échoué.
    let mut error = ERROR_SUCCESS;
    for _ in 0..TRIES {
        let sealed = match prompt(window, message, error) {
            Ok(sealed) => sealed,
            Err(ERROR_CANCELLED) => return Verification::Cancelled,
            Err(_) => return Verification::Impossible(Obstacle::Failed),
        };
        let result = check(&sealed);
        // RG-762 : avant toute autre chose, et avant de rouvrir la fenêtre.
        drop(sealed);
        error = match result {
            Ok(()) => return Verification::Accepted,
            Err(ERROR_ACCOUNT_LOCKED_OUT) => return Verification::TooManyTries,
            Err(wrong @ (ERROR_LOGON_FAILURE | ERROR_INVALID_PASSWORD | ERROR_ACCESS_DENIED)) => {
                wrong
            }
            // Un nouvel essai n'y changerait rien : compte sans mot de passe, serveur injoignable…
            Err(_) => return Verification::Impossible(Obstacle::Failed),
        };
    }
    Verification::TooManyTries
}

/// RG-760 : la fenêtre de Windows, avec le compte de la session. `error` : ce qu'elle doit expliquer.
fn prompt(AppWindow(window): AppWindow, message: &str, error: u32) -> Result<Sealed, u32> {
    let message: Vec<u16> = message.encode_utf16().chain([0]).collect();
    let info = CREDUI_INFOW {
        cbSize: size_of::<CREDUI_INFOW>() as u32,
        hwndParent: window as _,
        pszMessageText: ptr::null(),
        pszCaptionText: message.as_ptr(),
        hbmBanner: ptr::null_mut(),
    };
    let mut sealed = Sealed {
        bytes: ptr::null_mut(),
        length: 0,
        package: 0,
    };
    // SAFETY : `info` annonce sa taille, et vit jusqu'au retour comme `message`. Windows remplit les trois
    // champs de `sealed`. Il refuse une fenêtre déjà fermée, et accepte une fenêtre nulle.
    let status = unsafe {
        CredUIPromptForWindowsCredentialsW(
            &raw const info,
            error,
            &raw mut sealed.package,
            ptr::null(),
            0,
            &raw mut sealed.bytes,
            &raw mut sealed.length,
            ptr::null_mut(),
            CREDUIWIN_ENUMERATE_CURRENT_USER,
        )
    };
    match status {
        ERROR_SUCCESS if !sealed.bytes.is_null() => Ok(sealed),
        ERROR_SUCCESS => Err(ERROR_CANCELLED),
        status => Err(status),
    }
}

/// Windows contrôle le bloc, puis l'appli vérifie que c'est le compte de la session (RG-761).
fn check(sealed: &Sealed) -> Result<(), u32> {
    let mut lsa = ptr::null_mut();
    // SAFETY : Windows écrit un accès dans `lsa`, rendu plus bas.
    status(unsafe { LsaConnectUntrusted(&raw mut lsa) })?;
    let result = log_on(lsa, sealed);
    // SAFETY : ouvert juste au-dessus.
    unsafe { LsaDeregisterLogonProcess(lsa) };
    let verified = owner(result?)?;
    let mut mine = ptr::null_mut();
    // SAFETY : l'accès au programme en cours est toujours valable. Windows écrit dans `mine`.
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &raw mut mine) } == 0 {
        return Err(ERROR_ACCESS_DENIED);
    }
    let mine = owner(Handle(mine))?;
    // SAFETY : les deux blocs, lus par `owner`, contiennent l'identifiant que leur début désigne.
    let is_mine = unsafe { EqualSid(account(&verified), account(&mine)) } != 0;
    if is_mine {
        Ok(())
    } else {
        Err(ERROR_ACCESS_DENIED)
    }
}

fn log_on(lsa: HANDLE, sealed: &Sealed) -> Result<Handle, u32> {
    let origin = LSA_STRING {
        Length: ORIGIN.len() as u16,
        MaximumLength: ORIGIN.len() as u16,
        // Windows ne fait que le lire.
        Buffer: ORIGIN.as_ptr().cast_mut(),
    };
    let source = TOKEN_SOURCE {
        SourceName: SOURCE.map(|byte| byte as i8),
        ..Default::default()
    };
    let (mut profile, mut profile_length) = (ptr::null_mut(), 0);
    let mut token = Handle(ptr::null_mut());
    let (mut logon, mut quotas, mut detail) = (LUID::default(), QUOTA_LIMITS::default(), 0);
    // SAFETY : tout ce qui est donné vit jusqu'au retour, et `sealed` annonce sa vraie taille. Windows écrit
    // le reste, et `profile` lui est rendu aussitôt.
    let result = unsafe {
        let result = LsaLogonUser(
            lsa,
            &raw const origin,
            SECURITY_LOGON_TYPE::Interactive,
            sealed.package,
            sealed.bytes,
            sealed.length,
            ptr::null(),
            &raw const source,
            &raw mut profile,
            &raw mut profile_length,
            &raw mut logon,
            &raw mut token.0,
            &raw mut quotas,
            &raw mut detail,
        );
        if !profile.is_null() {
            LsaFreeReturnBuffer(profile);
        }
        result
    };
    status(result).map(|()| token)
}

/// Le compte d'un accès, tel que Windows l'écrit : un `TOKEN_USER` suivi de l'identifiant qu'il désigne. En
/// mots de 64 bits, pour être aligné.
fn owner(token: Handle) -> Result<Vec<u64>, u32> {
    let mut length = 0;
    // SAFETY : sans place donnée, Windows ne rend que la taille nécessaire.
    unsafe { GetTokenInformation(token.0, TokenUser, ptr::null_mut(), 0, &raw mut length) };
    let words = (length as usize)
        .max(size_of::<TOKEN_USER>())
        .div_ceil(size_of::<u64>());
    let mut user = vec![0_u64; words];
    let room = (words * size_of::<u64>()) as u32;
    // SAFETY : `user` a la place annoncée.
    let is_read = unsafe {
        let user = user.as_mut_ptr().cast();
        GetTokenInformation(token.0, TokenUser, user, room, &raw mut length)
    };
    if is_read == 0 {
        Err(ERROR_ACCESS_DENIED)
    } else {
        Ok(user)
    }
}

/// L'identifiant désigné par un bloc de `owner`, et valable tant que ce bloc existe.
fn account(user: &[u64]) -> *mut c_void {
    // SAFETY : `owner` rend au moins la taille d'un `TOKEN_USER`, aligné et rempli par Windows.
    unsafe { (*user.as_ptr().cast::<TOKEN_USER>()).User.Sid }
}

fn status(status: i32) -> Result<(), u32> {
    if status >= 0 {
        Ok(())
    } else {
        // SAFETY : un simple calcul sur un nombre.
        Err(unsafe { LsaNtStatusToWinError(status) })
    }
}
