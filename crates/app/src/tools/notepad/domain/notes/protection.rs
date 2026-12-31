//! Le chiffrement choisi pour une note (F-85, RG-522). Sans egui (RG-19).

/// Du moins protégé au plus protégé.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Protection {
    #[default]
    None,
    /// Avec le compte Windows, sans question à l'ouverture.
    Encrypted,
    /// De même, et Windows vérifie que c'est moi avant d'afficher la note (RG-526).
    Pin,
}

impl Protection {
    pub fn is_encrypted(self) -> bool {
        self != Self::None
    }

    /// Son nom dans le fichier : il ne change plus. Rien pour une note en clair.
    pub fn mark(self) -> Option<&'static str> {
        match self {
            Self::None => None,
            Self::Encrypted => Some("windows"),
            Self::Pin => Some("windows-pin"),
        }
    }

    pub fn find(mark: &str) -> Option<Self> {
        let mut all = [Self::Encrypted, Self::Pin].into_iter();
        all.find(|protection| protection.mark() == Some(mark))
    }
}
