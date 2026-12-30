//! La lecture d'un fichier de langue, un texte après l'autre (RG-60).
//!
//! `#[derive(Deserialize)]` donnerait le même résultat. Mais pour une structure de plusieurs centaines de
//! champs, il produit des fonctions si grandes que le compilateur met des minutes à les optimiser.

use serde::de::{DeserializeOwned, Error as _};
use toml::de::Error;

#[cfg(test)]
#[path = "locale_file_test.rs"]
mod locale_file_test;

pub struct LocaleFile {
    /// Ce qui n'a pas encore été lu.
    left: toml::Table,
    /// La première erreur. Sortir de `parse` à chaque texte la rendrait énorme elle aussi.
    error: Option<Error>,
}

impl LocaleFile {
    pub fn new(source: &str) -> Result<Self, Error> {
        let left = toml::from_str(source)?;
        Ok(Self { left, error: None })
    }

    /// Une valeur vide si le texte manque : `finish` rendra l'erreur.
    // Une seule copie par type de texte, au lieu d'une par champ.
    #[inline(never)]
    pub fn take<T: DeserializeOwned + Default>(&mut self, name: &str) -> T {
        let missing = || Error::custom(format!("missing text: {name}"));
        let text = self.left.remove(name).ok_or_else(missing);
        text.and_then(toml::Value::try_into)
            .unwrap_or_else(|error| {
                self.error.get_or_insert(error);
                T::default()
            })
    }

    /// Un texte en trop est une erreur : c'est souvent une faute dans son nom.
    pub fn finish(self) -> Result<(), Error> {
        let unknown = |name| Error::custom(format!("unknown text: {name}"));
        let error = self.error.or_else(|| self.left.keys().next().map(unknown));
        error.map_or(Ok(()), Err)
    }
}

/// Déclare la structure des textes d'un outil, et sa fonction `parse`. Chaque champ porte le nom d'un
/// texte du fichier.
#[macro_export]
macro_rules! locale_texts {
    (
        $(#[$about:meta])*
        $visibility:vis struct $name:ident {
            $($(#[$note:meta])* $shown:vis $text:ident: $kind:ty,)*
        }
    ) => {
        $(#[$about])*
        $visibility struct $name {
            $($(#[$note])* $shown $text: $kind,)*
        }

        fn parse(source: &str) -> Result<$name, toml::de::Error> {
            let mut file = $crate::core::i18n::LocaleFile::new(source)?;
            let texts = $name {
                $($text: file.take(stringify!($text)),)*
            };
            file.finish()?;
            Ok(texts)
        }
    };
}
