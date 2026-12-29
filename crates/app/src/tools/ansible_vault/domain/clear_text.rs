//! Le texte clair entre le champ et le vault : ses fins de ligne (RG-187 à RG-189). Sans egui (RG-19).

#[cfg(test)]
#[path = "clear_text_test.rs"]
mod clear_text_test;

/// Ce que montre le champ. Pas de `Debug` : ce texte ne doit jamais finir dans un message (RG-15).
#[derive(Clone, Default, PartialEq, Eq)]
#[cfg_attr(test, derive(Debug))]
pub struct ClearText {
    /// Avec `\n` seulement si `is_crlf`. Sinon, exactement le contenu du vault.
    pub text: String,
    /// RG-188 : toutes les fins de ligne du contenu sont celles de Windows.
    pub is_crlf: bool,
}

impl ClearText {
    pub fn from_content(content: String) -> Self {
        let count = |pattern: &str| content.matches(pattern).count();
        let pairs = count("\r\n");
        let is_crlf = pairs > 0 && pairs == count("\n") && pairs == count("\r");
        Self {
            text: if is_crlf {
                content.replace("\r\n", "\n")
            } else {
                content
            },
            is_crlf,
        }
    }

    /// Le contenu exact à chiffrer ou à copier.
    pub fn into_content(self) -> String {
        if self.is_crlf {
            with_crlf(&self.text)
        } else {
            self.text
        }
    }
}

/// Chaque fin de ligne devient celle de Windows, sans doubler celles qui le sont déjà.
pub fn with_crlf(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\n', "\r\n")
}
