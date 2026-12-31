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

/// Ce qui donne ses couleurs à un texte clair (RG-542). Un JSON est aussi un YAML, mais ses propres couleurs
/// distinguent ses clés de ses valeurs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Structure {
    /// Un mot de passe ou une phrase.
    None,
    Yaml,
    Json,
}

impl Structure {
    /// Seules les premières lignes utiles comptent : c'est refait à chaque image.
    pub fn of(text: &str) -> Self {
        let mut lines = text.lines().map(str::trim).filter(|line| {
            let is_comment = line.starts_with('#');
            !line.is_empty() && !is_comment && *line != "---"
        });
        let Some(first) = lines.next() else {
            return Self::None;
        };
        let has_more = lines.next().is_some();
        if first.starts_with(['{', '[']) {
            let is_json = has_more || first.ends_with(['}', ']']);
            return if is_json { Self::Json } else { Self::None };
        }
        // Seule, une ligne sans espace après « : » peut être un mot de passe.
        let item = first.strip_prefix("- ");
        let is_yaml = starts_with_key(item.unwrap_or(first), has_more);
        if is_yaml || (item.is_some() && has_more) {
            Self::Yaml
        } else {
            Self::None
        }
    }
}

fn starts_with_key(line: &str, has_more: bool) -> bool {
    let key = match line.split_once(": ") {
        Some((key, _)) => Some(key),
        None => line.strip_suffix(':').filter(|_| has_more),
    };
    key.is_some_and(|key| {
        // Une phrase a des espaces, un nom de variable n'en a pas.
        let is_quoted = key.len() > 1 && key.starts_with(['"', '\'']) && key.ends_with(['"', '\'']);
        !key.is_empty() && (is_quoted || !key.contains(char::is_whitespace))
    })
}

/// Chaque fin de ligne devient celle de Windows, sans doubler celles qui le sont déjà.
pub fn with_crlf(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\n', "\r\n")
}
