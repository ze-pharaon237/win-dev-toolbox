//! Le lien avec Windows : la fenêtre, le dossier de l'appli, l'instance unique, le presse-papiers, un
//! programme lancé par un outil, la place libre du disque, la mémoire à rendre, un
//! fichier de Windows lu sans copie.

pub mod child_process;
pub mod clipboard;
pub mod file_dialog;
pub mod folder;
pub mod free_space;
pub mod freed_memory;
pub mod mapped_file;
pub mod safe_file;
pub mod single_instance;
pub mod startup_error;
pub mod user_secret;
pub mod window;
#[cfg(windows)]
mod windows_hello;
pub mod windows_identity;
#[cfg(windows)]
mod windows_password;
