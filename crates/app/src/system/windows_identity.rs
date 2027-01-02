//! Demande à Windows de vérifier que c'est bien moi, avec Windows Hello ou avec le mot de passe du compte
//! (RG-526, RG-758 à RG-764). L'appli ne reçoit que la réponse : ce que le mot de passe a d'inévitable est
//! dans `windows_password.rs`.

#[cfg(windows)]
use super::{windows_hello, windows_password};

/// Comment Windows vérifie mon identité, au choix pour chaque note (F-100).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    /// PIN, empreinte ou visage : c'est la fenêtre de Windows qui les propose.
    Hello,
    Password,
}

impl Method {
    /// Dans l'ordre affiché. La première disponible est déjà choisie (RG-758).
    pub const ALL: [Self; 2] = [Self::Hello, Self::Password];

    pub fn other(self) -> Self {
        match self {
            Self::Hello => Self::Password,
            Self::Password => Self::Hello,
        }
    }
}

/// Pourquoi une méthode ne peut pas servir (RG-758, RG-764).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(not(any(windows, test)), expect(dead_code))]
pub enum Obstacle {
    NotConfigured,
    /// Par l'administrateur.
    Disabled,
    /// Ce PC ne la propose pas.
    Absent,
    /// Avant Windows 11, Microsoft ne prévoit pas Windows Hello pour une appli de bureau.
    OldWindows,
    /// Occupée, ou Windows n'a pas répondu.
    Failed,
}

/// Ce que Windows répond.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(not(any(windows, test)), expect(dead_code))]
pub enum Verification {
    Accepted,
    Cancelled,
    TooManyTries,
    Impossible(Obstacle),
}

/// La fenêtre de l'appli, devant laquelle Windows affiche sa demande.
#[derive(Clone, Copy)]
pub struct AppWindow(#[cfg_attr(not(windows), expect(dead_code))] pub(super) isize);

/// À appeler depuis le thread de l'interface : Windows ne connaît que la fenêtre de ce thread.
#[cfg(windows)]
#[expect(
    unsafe_code,
    reason = "Rust ne donne pas la fenêtre active : il faut appeler Windows"
)]
pub fn active_window() -> AppWindow {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetActiveWindow;
    // SAFETY : aucun paramètre. Sans fenêtre active, la réponse est nulle.
    AppWindow(unsafe { GetActiveWindow() } as isize)
}

/// Attend ma réponse : jamais depuis le thread de l'interface.
#[cfg(windows)]
pub fn ask(method: Method, window: AppWindow, message: &str) -> Verification {
    match method {
        Method::Hello => windows_hello::ask(window, message),
        Method::Password => windows_password::ask(window, message),
    }
}

/// Rien si cette méthode peut servir. Attend la réponse de Windows, comme `ask`.
#[cfg(windows)]
pub fn obstacle(method: Method) -> Option<Obstacle> {
    match method {
        Method::Hello => windows_hello::obstacle(),
        // Un compte sans mot de passe est refusé ou accepté par Windows au moment du contrôle.
        Method::Password => None,
    }
}

/// L'appli n'existe que pour Windows : ailleurs, un test donne sa propre réponse.
#[cfg(not(windows))]
pub fn active_window() -> AppWindow {
    AppWindow(0)
}

#[cfg(not(windows))]
pub fn ask(_method: Method, _window: AppWindow, _message: &str) -> Verification {
    Verification::Impossible(Obstacle::Absent)
}

#[cfg(not(windows))]
pub fn obstacle(_method: Method) -> Option<Obstacle> {
    Some(Obstacle::Absent)
}
