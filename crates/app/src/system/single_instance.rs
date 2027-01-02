//! RG-05 : une seule fenêtre par dossier. Tout est en mémoire, aucun fichier n'est créé.

use std::{
    env,
    hash::{DefaultHasher, Hash as _, Hasher as _},
    io,
    path::Path,
    process::Command,
};

#[cfg(test)]
#[path = "single_instance_test.rs"]
mod single_instance_test;

/// Relance l'appli, qui se ferme (RG-775). Le verrou doit déjà être rendu.
pub fn open_again() -> io::Result<()> {
    Command::new(env::current_exe()?).spawn().map(drop)
}

/// Un nom par dossier. Windows ne distingue pas les majuscules, et « \ » est interdit dans un nom :
/// le chemin est donc remplacé par une empreinte.
#[cfg_attr(not(windows), allow(dead_code))]
fn name_for(folder: &Path) -> String {
    // Le même dossier peut s'écrire de plusieurs façons : lien, nom court, lecteur réseau.
    let folder = folder.canonicalize().unwrap_or_else(|_| folder.to_owned());
    let mut hasher = DefaultHasher::new();
    folder.to_string_lossy().to_lowercase().hash(&mut hasher);
    format!("NgBlays-DevToolBox-{:016x}", hasher.finish())
}

#[cfg(windows)]
pub use windows_lock::Lock;

#[cfg(windows)]
#[expect(
    unsafe_code,
    reason = "Rust n'a pas de verrou partagé entre programmes : il faut appeler Windows"
)]
mod windows_lock {
    use std::{
        io,
        os::windows::io::{AsRawHandle as _, FromRawHandle as _, OwnedHandle},
        path::Path,
        ptr, thread,
    };

    use windows_sys::Win32::{
        Foundation::{ERROR_ALREADY_EXISTS, WAIT_OBJECT_0},
        System::Threading::{CreateEventW, CreateMutexW, INFINITE, SetEvent, WaitForSingleObject},
        UI::WindowsAndMessaging::{ASFW_ANY, AllowSetForegroundWindow},
    };

    /// À garder tant que l'appli tourne. Windows libère le verrou à la fin du programme, même
    /// après un arrêt brutal.
    pub struct Lock {
        _mutex: Option<OwnedHandle>,
        /// Le signal envoyé par un second lancement.
        signal: Option<OwnedHandle>,
    }

    impl Lock {
        /// Rend `None` si une fenêtre est déjà ouverte depuis ce dossier : elle est alors appelée
        /// au premier plan. Si Windows refuse le verrou, l'appli s'ouvre quand même.
        pub fn acquire(folder: &Path) -> Option<Self> {
            let name = super::name_for(folder);
            // Windows attend de l'UTF-16 terminé par un zéro. « Local\ » : cette session seulement.
            let wide = |kind: &str| -> Vec<u16> {
                let name = format!("Local\\{name}-{kind}");
                name.encode_utf16().chain([0]).collect()
            };
            let (signal_name, mutex_name) = (wide("signal"), wide("mutex"));

            // Le signal avant le verrou : si le verrou existe, le signal existe donc aussi.
            // SAFETY : le nom finit par un zéro et vit jusqu'au retour. Des attributs nuls sont
            // permis. Le résultat est vérifié par `owned`.
            let signal = owned(unsafe { CreateEventW(ptr::null(), 0, 0, signal_name.as_ptr()) });
            // SAFETY : comme ci-dessus.
            let mutex = unsafe { CreateMutexW(ptr::null(), 0, mutex_name.as_ptr()) };
            // À lire tout de suite : l'appel suivant à Windows peut l'effacer.
            let error = io::Error::last_os_error().raw_os_error();
            let mutex = owned(mutex);
            if mutex.is_some() && error == Some(ERROR_ALREADY_EXISTS as i32) {
                if let Some(signal) = &signal {
                    call_open_window(signal);
                }
                return None;
            }
            Some(Self {
                _mutex: mutex,
                signal,
            })
        }

        /// Avant la fin du programme. « self » sans « & » : le verrou est détruit ici.
        pub fn release(self) {}

        /// Attend, sans consommer de CPU, qu'un second lancement appelle cette fenêtre.
        pub fn on_second_launch(&self, show: impl Fn() + Send + 'static) {
            let copy = self.signal.as_ref().map(OwnedHandle::try_clone);
            let Some(Ok(signal)) = copy else { return };
            thread::spawn(move || {
                // SAFETY : `signal` appartient à ce fil et reste ouvert pendant l'attente.
                while unsafe { WaitForSingleObject(signal.as_raw_handle(), INFINITE) }
                    == WAIT_OBJECT_0
                {
                    show();
                }
            });
        }
    }

    fn call_open_window(signal: &OwnedHandle) {
        // SAFETY : aucun pointeur, et `signal` est ouvert. Windows ne laisse passer au premier
        // plan que si le programme que je viens de lancer l'autorise. Un échec est sans gravité.
        unsafe {
            AllowSetForegroundWindow(ASFW_ANY);
            SetEvent(signal.as_raw_handle());
        }
    }

    /// Prend en charge un objet que Windows vient de créer. `None` si la création a échoué.
    fn owned(handle: windows_sys::Win32::Foundation::HANDLE) -> Option<OwnedHandle> {
        // SAFETY : l'objet est valide car non nul, et personne d'autre ne le fermera.
        (!handle.is_null()).then(|| unsafe { OwnedHandle::from_raw_handle(handle) })
    }
}

/// Linux ne sert qu'aux tests : pas de verrou.
#[cfg(not(windows))]
pub struct Lock;

#[cfg(not(windows))]
impl Lock {
    pub fn acquire(_folder: &Path) -> Option<Self> {
        Some(Self)
    }

    pub fn release(self) {}

    pub fn on_second_launch(&self, _show: impl Fn() + Send + 'static) {}
}
