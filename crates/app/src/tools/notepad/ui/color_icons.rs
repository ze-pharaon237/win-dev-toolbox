//! RG-593 : les icônes en couleur du bloc-notes. Ce sont des emojis, dessinés avec la police de Windows.
//! Les autres icônes restent d'une seule couleur, celle du texte.

pub const NEW_NOTE: &str = "📄";
pub const OPEN_FILE: &str = "📂";
pub const TODAY: &str = "📅";
pub const LINK: &str = "🔗";
pub const PIN: &str = "📌";
/// Le caractère invisible à la fin demande la version en couleur.
pub const TRASH: &str = "🗑\u{fe0f}";
