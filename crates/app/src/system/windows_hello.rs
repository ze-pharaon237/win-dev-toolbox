//! Windows Hello : PIN, empreinte ou visage (RG-526, ADR 0053). L'appli ne reçoit ni le PIN ni une clé,
//! seulement la réponse.
#![expect(
    unsafe_code,
    reason = "Rust ne propose ni Windows Hello, ni la version de Windows : il faut appeler Windows"
)]

use windows::{
    Security::Credentials::UI::{
        UserConsentVerificationResult as Answer, UserConsentVerifier,
        UserConsentVerifierAvailability as Availability,
    },
    Win32::{Foundation::HWND, System::WinRT::IUserConsentVerifierInterop},
    core::{HSTRING, Result, factory},
};
use windows_future::IAsyncOperation;
use windows_sys::{
    Wdk::System::SystemServices::RtlGetVersion, Win32::System::SystemInformation::OSVERSIONINFOW,
};

use super::windows_identity::{AppWindow, Obstacle, Verification};

/// La première version de Windows 11.
const WINDOWS_11: u32 = 22000;

/// Avant Windows 11, Microsoft ne prévoit pas cette demande pour une appli de bureau.
fn is_supported() -> bool {
    let mut version = OSVERSIONINFOW {
        dwOSVersionInfoSize: size_of::<OSVERSIONINFOW>() as u32,
        ..Default::default()
    };
    // SAFETY : `version` annonce sa taille et vit jusqu'au retour.
    let status = unsafe { RtlGetVersion(&raw mut version) };
    status >= 0 && version.dwBuildNumber >= WINDOWS_11
}

/// RG-758 : rien si Windows Hello peut servir.
pub fn obstacle() -> Option<Obstacle> {
    if !is_supported() {
        return Some(Obstacle::OldWindows);
    }
    let available = UserConsentVerifier::CheckAvailabilityAsync().and_then(|answer| answer.join());
    match available {
        Ok(Availability::Available) => None,
        Ok(Availability::DeviceNotPresent) => Some(Obstacle::Absent),
        Ok(Availability::NotConfiguredForUser) => Some(Obstacle::NotConfigured),
        Ok(Availability::DisabledByPolicy) => Some(Obstacle::Disabled),
        _ => Some(Obstacle::Failed),
    }
}

pub fn ask(window: AppWindow, message: &str) -> Verification {
    if !is_supported() {
        return Verification::Impossible(Obstacle::OldWindows);
    }
    match request(window, message) {
        Ok(Answer::Verified) => Verification::Accepted,
        Ok(Answer::Canceled) => Verification::Cancelled,
        Ok(Answer::RetriesExhausted) => Verification::TooManyTries,
        Ok(Answer::DeviceNotPresent) => Verification::Impossible(Obstacle::Absent),
        Ok(Answer::NotConfiguredForUser) => Verification::Impossible(Obstacle::NotConfigured),
        Ok(Answer::DisabledByPolicy) => Verification::Impossible(Obstacle::Disabled),
        _ => Verification::Impossible(Obstacle::Failed),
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
