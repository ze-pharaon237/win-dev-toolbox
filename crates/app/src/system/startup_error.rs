//! RG-17 : l'appli ne se ferme jamais sans rien dire au démarrage.

/// Affiche une erreur sans egui, puisque c'est lui qui n'a pas démarré.
#[cfg(windows)]
#[expect(
    unsafe_code,
    reason = "Rust n'a pas de boîte de message : il faut appeler Windows"
)]
pub fn show(title: &str, message: &str) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        MB_ICONERROR, MB_OK, MB_SETFOREGROUND, MessageBoxW,
    };

    // Windows attend de l'UTF-16 terminé par un zéro.
    let wide = |text: &str| -> Vec<u16> { text.encode_utf16().chain([0]).collect() };
    let (title, message) = (wide(title), wide(message));
    // SAFETY : les deux textes finissent par un zéro et vivent jusqu'au retour de l'appel, qui
    // attend la fermeture du message. Un propriétaire nul est permis.
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            message.as_ptr(),
            title.as_ptr(),
            MB_OK | MB_ICONERROR | MB_SETFOREGROUND,
        );
    }
}

/// Linux ne sert qu'aux tests : le message va dans le terminal.
#[cfg(not(windows))]
pub fn show(title: &str, message: &str) {
    eprintln!("{title}\n{message}");
}
