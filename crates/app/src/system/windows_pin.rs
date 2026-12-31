//! Demande à Windows de vérifier que c'est bien moi : PIN, empreinte ou visage (RG-526, ADR 0053).
//! L'appli ne reçoit ni le PIN ni une clé, seulement la réponse.

/// Ce que Windows répond.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(not(any(windows, test)), expect(dead_code))]
pub enum Verification {
    Accepted,
    Cancelled,
    /// RG-529 : aucun PIN dans Windows.
    NotConfigured,
    TooManyTries,
    /// Désactivée sur ce PC, occupée, ou absente de cette version de Windows.
    Unavailable,
}

/// La fenêtre de l'appli, devant laquelle Windows affiche sa demande.
#[derive(Clone, Copy)]
pub struct AppWindow(#[cfg_attr(not(windows), expect(dead_code))] isize);

#[cfg(windows)]
pub use on_windows::{active_window, ask, is_supported};

#[cfg(windows)]
#[expect(
    unsafe_code,
    reason = "Rust ne propose ni la demande de PIN, ni la version de Windows : il faut appeler Windows"
)]
mod on_windows {
    use windows::{
        Security::Credentials::UI::{UserConsentVerificationResult as Answer, UserConsentVerifier},
        Win32::{Foundation::HWND, System::WinRT::IUserConsentVerifierInterop},
        core::{HSTRING, Result, factory},
    };
    use windows_future::IAsyncOperation;
    use windows_sys::{
        Wdk::System::SystemServices::RtlGetVersion,
        Win32::{
            System::SystemInformation::OSVERSIONINFOW, UI::Input::KeyboardAndMouse::GetActiveWindow,
        },
    };

    use super::{AppWindow, Verification};

    /// La première version de Windows 11.
    const WINDOWS_11: u32 = 22000;

    /// Avant Windows 11, Microsoft ne prévoit pas cette demande pour une appli de bureau.
    pub fn is_supported() -> bool {
        let mut version = OSVERSIONINFOW {
            dwOSVersionInfoSize: size_of::<OSVERSIONINFOW>() as u32,
            ..Default::default()
        };
        // SAFETY : `version` annonce sa taille et vit jusqu'au retour.
        let status = unsafe { RtlGetVersion(&raw mut version) };
        status >= 0 && version.dwBuildNumber >= WINDOWS_11
    }

    /// À appeler depuis le thread de l'interface : Windows ne connaît que la fenêtre de ce thread.
    pub fn active_window() -> AppWindow {
        // SAFETY : aucun paramètre. Sans fenêtre active, la réponse est nulle.
        AppWindow(unsafe { GetActiveWindow() } as isize)
    }

    /// Attend ma réponse : jamais depuis le thread de l'interface.
    pub fn ask(window: AppWindow, message: &str) -> Verification {
        match request(window, message) {
            Ok(Answer::Verified) => Verification::Accepted,
            Ok(Answer::Canceled) => Verification::Cancelled,
            Ok(Answer::NotConfiguredForUser) => Verification::NotConfigured,
            Ok(Answer::RetriesExhausted) => Verification::TooManyTries,
            _ => Verification::Unavailable,
        }
    }

    fn request(AppWindow(window): AppWindow, message: &str) -> Result<Answer> {
        let verifier = factory::<UserConsentVerifier, IUserConsentVerifierInterop>()?;
        let message = HSTRING::from(message);
        // SAFETY : Windows refuse une fenêtre nulle ou déjà fermée. `message` vit jusqu'au retour.
        let answer: IAsyncOperation<Answer> =
            unsafe { verifier.RequestVerificationForWindowAsync(HWND(window as _), &message)? };
        answer.join()
    }
}

/// L'appli n'existe que pour Windows : ailleurs, un test donne sa propre réponse.
#[cfg(not(windows))]
pub fn is_supported() -> bool {
    false
}

#[cfg(not(windows))]
pub fn active_window() -> AppWindow {
    AppWindow(0)
}

#[cfg(not(windows))]
pub fn ask(_window: AppWindow, _message: &str) -> Verification {
    Verification::Unavailable
}
