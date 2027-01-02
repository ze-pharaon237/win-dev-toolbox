//! Le chiffrement choisi pour une note (F-85, RG-522). Sans egui (RG-19).

use crate::system::windows_identity::Method;

/// Du moins protégé au plus protégé. Les deux derniers se valent.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Protection {
    #[default]
    None,
    /// Avec le compte Windows, sans question à l'ouverture.
    Encrypted,
    /// De même, et Windows Hello vérifie que c'est moi avant d'afficher la note (RG-526).
    Hello,
    /// De même, avec le mot de passe du compte (F-100).
    Password,
}

impl Protection {
    pub fn is_encrypted(self) -> bool {
        self != Self::None
    }

    /// RG-759 : comment Windows me reconnaît avant d'afficher la note. Rien s'il ne le fait pas.
    pub fn method(self) -> Option<Method> {
        match self {
            Self::None | Self::Encrypted => None,
            Self::Hello => Some(Method::Hello),
            Self::Password => Some(Method::Password),
        }
    }

    pub fn with(method: Method) -> Self {
        match method {
            Method::Hello => Self::Hello,
            Method::Password => Self::Password,
        }
    }

    /// RG-528 : le mode chiffré avec le texte compte plus que celui de l'en-tête, qui se change à la main.
    pub fn or_stricter(self, header: Self) -> Self {
        if self.method().is_some() {
            self
        } else {
            self.max(header)
        }
    }

    /// Son nom dans le fichier : il ne change plus. Rien pour une note en clair.
    pub fn mark(self) -> Option<&'static str> {
        match self {
            Self::None => None,
            Self::Encrypted => Some("windows"),
            // D'avant le choix de la méthode.
            Self::Hello => Some("windows-pin"),
            Self::Password => Some("windows-password"),
        }
    }

    pub fn find(mark: &str) -> Option<Self> {
        let mut all = [Self::Encrypted, Self::Hello, Self::Password].into_iter();
        all.find(|protection| protection.mark() == Some(mark))
    }
}
