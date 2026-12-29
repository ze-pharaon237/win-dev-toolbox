//! Copie d'un secret hors de l'historique du presse-papiers de Windows (F-43, RG-198). egui ne le
//! propose pas.

/// Rend faux si la copie a échoué. RG-218 : c'est alors à l'outil de faire une copie ordinaire, et de
/// prévenir.
#[cfg(windows)]
pub fn copy_private(text: &str) -> bool {
    use arboard::{Clipboard, SetExtWindows};

    // Ce format écarte à la fois l'historique (`Win` + `V`) et la synchronisation.
    Clipboard::new()
        .and_then(|mut clipboard| clipboard.set().exclude_from_monitoring().text(text))
        .is_ok()
}

/// L'appli n'existe que pour Windows : ailleurs, elle est seulement compilée et testée.
#[cfg(not(windows))]
pub fn copy_private(_text: &str) -> bool {
    false
}
