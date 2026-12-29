//! Un programme lancé par un outil, qui ne survit jamais à l'appli (RG-257).

use std::{
    io,
    process::{Child, Command},
};

#[cfg(test)]
#[path = "child_process_test.rs"]
mod child_process_test;

/// Arrêté dès qu'il n'est plus utilisé, même après un plantage du calcul qui l'a lancé.
pub struct GuardedChild {
    pub child: Child,
    /// Fermé par Windows avec l'appli, même tuée : le programme s'arrête alors aussi.
    #[cfg(windows)]
    _job: windows_job::Job,
}

/// Sans fenêtre de console, et en priorité basse.
#[cfg(windows)]
pub fn spawn(command: &mut Command) -> io::Result<GuardedChild> {
    use std::os::windows::process::CommandExt as _;

    use windows_sys::Win32::System::Threading::{CREATE_NO_WINDOW, IDLE_PRIORITY_CLASS};

    let job = windows_job::Job::new()?;
    let child = command
        .creation_flags(CREATE_NO_WINDOW | IDLE_PRIORITY_CLASS)
        .spawn()?;
    // Créé avant l'appel suivant : si celui-ci échoue, le programme est arrêté.
    let guarded = GuardedChild { child, _job: job };
    guarded._job.add(&guarded.child)?;
    Ok(guarded)
}

/// Linux ne sert qu'aux tests.
#[cfg(not(windows))]
pub fn spawn(command: &mut Command) -> io::Result<GuardedChild> {
    command.spawn().map(|child| GuardedChild { child })
}

impl Drop for GuardedChild {
    fn drop(&mut self) {
        // Déjà terminé : il n'y a rien à arrêter.
        let _ = self.child.kill();
        // Ses fichiers ne sont libérés qu'à sa vraie fin.
        let _ = self.child.wait();
    }
}

#[cfg(windows)]
#[expect(
    unsafe_code,
    reason = "Rust ne sait pas lier la fin d'un programme à celle de l'appli : il faut appeler Windows"
)]
mod windows_job {
    use std::{
        io, mem,
        os::windows::io::{AsRawHandle as _, FromRawHandle as _, OwnedHandle},
        process::Child,
        ptr,
    };

    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
        SetInformationJobObject,
    };

    /// Un groupe de programmes. Windows les arrête tous quand le groupe se ferme.
    pub struct Job(OwnedHandle);

    impl Job {
        pub fn new() -> io::Result<Self> {
            // SAFETY : des attributs et un nom nuls sont permis.
            let handle = unsafe { CreateJobObjectW(ptr::null(), ptr::null()) };
            if handle.is_null() {
                return Err(io::Error::last_os_error());
            }
            // SAFETY : l'objet est valide car non nul, et personne d'autre ne le fermera.
            let job = Self(unsafe { OwnedHandle::from_raw_handle(handle) });
            let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            let size = mem::size_of_val(&limits) as u32;
            // SAFETY : `limits` a le type attendu pour cette information, avec sa taille exacte, et
            // vit jusqu'au retour.
            let is_set = unsafe {
                SetInformationJobObject(
                    job.0.as_raw_handle(),
                    JobObjectExtendedLimitInformation,
                    (&raw const limits).cast(),
                    size,
                )
            };
            if is_set == 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(job)
        }

        pub fn add(&self, child: &Child) -> io::Result<()> {
            // SAFETY : les deux objets sont ouverts pendant l'appel.
            let is_added =
                unsafe { AssignProcessToJobObject(self.0.as_raw_handle(), child.as_raw_handle()) };
            if is_added == 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        }
    }
}
