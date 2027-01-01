//! La forme écrite d'un vault : un fichier complet ou une valeur YAML, son nom et son étiquette
//! (F-41, F-42, RG-191 à RG-194). La changer ne chiffre rien. Sans egui (RG-19).

use super::pasted_text::{Block, CIPHER, MARKER, Pasted, TAG};

#[cfg(test)]
#[path = "shape_test.rs"]
mod shape_test;

/// RG-192 : comme `ansible-vault encrypt_string`.
const NEW_INDENTATION: usize = 10;
/// Imposé par le format, comme le fait Ansible.
const LINE_WIDTH: usize = 80;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Form {
    File,
    /// RG-191 : celle d'une page vide.
    #[default]
    YamlValue,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Shape {
    pub form: Form,
    /// Sans effet pour un fichier.
    pub name: String,
    /// F-42 : vide, le vault n'a pas d'étiquette.
    pub label: String,
}

/// Le vault collé, et le texte où il était (RG-184, RG-223).
pub struct Original {
    pub text: String,
    pub pasted: Pasted,
    /// RG-191 : la forme du vault collé.
    pub shape: Shape,
}

impl Original {
    pub fn new(text: String, pasted: Pasted) -> Self {
        let shape = Shape {
            form: if pasted.block.is_some() {
                Form::YamlValue
            } else {
                Form::File
            },
            name: pasted
                .block
                .as_ref()
                .map(|block| block.name.clone())
                .unwrap_or_default(),
            label: pasted.label.clone(),
        };
        Self {
            text,
            pasted,
            shape,
        }
    }
}

impl Shape {
    /// RG-192, RG-224 : le nom collé reste permis tant qu'il ne change pas.
    pub fn is_name_allowed(&self, original: Option<&Original>) -> bool {
        let is_allowed = |byte: u8| byte.is_ascii_alphanumeric() || b"_-.".contains(&byte);
        self.form == Form::File
            || self.name.bytes().all(is_allowed)
            || original.is_some_and(|original| original.shape.name == self.name)
    }

    /// RG-194
    pub fn is_label_allowed(&self) -> bool {
        let is_allowed = |byte: u8| byte == b' ' || (byte.is_ascii_graphic() && byte != b';');
        self.label.bytes().all(is_allowed)
    }

    pub fn is_allowed(&self, original: Option<&Original>) -> bool {
        self.is_name_allowed(original) && self.is_label_allowed()
    }

    /// RG-193 : la version dépend de l'étiquette. Ansible ignore les espaces autour.
    fn header(&self) -> String {
        match self.label.trim() {
            "" => format!("{MARKER};1.1;{CIPHER}"),
            label => format!("{MARKER};1.2;{CIPHER};{label}"),
        }
    }

    /// Le vault et son écriture d'origine sont gardés : au plus, l'étiquette change.
    pub fn keeps_writing(&self, digits: &str, original: &Original) -> bool {
        self.form == original.shape.form
            && (self.form == Form::File || self.name == original.shape.name)
            && digits == original.pasted.digits
    }

    /// Le texte de « Chiffré ».
    pub fn write(&self, digits: &str, original: Option<&Original>) -> String {
        let block = original.and_then(|original| {
            let block = original.pasted.block.as_ref()?;
            Some((original, block))
        });
        match original {
            // RG-184
            Some(original) if self.keeps_writing(digits, original) => {
                let mut text = original.text.clone();
                // RG-193 : rien d'autre ne change.
                if self.label.trim() != original.shape.label {
                    text.replace_range(original.pasted.header.clone(), &self.header());
                }
                text
            }
            _ => match (self.form, block) {
                (Form::File, _) => self.lines(digits, "", "\n") + "\n",
                (Form::YamlValue, None) => {
                    let first = if self.name.is_empty() {
                        String::new()
                    } else {
                        format!("{}: ", self.name)
                    };
                    let indentation = " ".repeat(NEW_INDENTATION);
                    let lines = self.lines(digits, &indentation, "\n");
                    format!("{first}{TAG} |\n{lines}\n")
                }
                // RG-223
                (Form::YamlValue, Some((original, block))) => {
                    let mut text = original.text.clone();
                    let place = original.pasted.place.clone();
                    text.replace_range(place, &self.rewrite(digits, block));
                    text
                }
            },
        }
    }

    /// RG-192 : le bloc collé, avec d'autres chiffres ou un autre nom.
    pub(in crate::tools::ansible_vault::domain) fn rewrite(
        &self,
        digits: &str,
        block: &Block,
    ) -> String {
        let mut first = block.before.clone();
        let mut indentation = block.indentation.clone();
        if self.name != block.name {
            first.truncate(block.name_start);
            if !self.name.is_empty() {
                first += &format!("{}: ", self.name);
                // Le YAML veut le vault plus à droite que son nom, même ajouté dans une liste.
                if indentation.len() <= block.name_start {
                    indentation = " ".repeat(block.name_start + 2);
                }
            }
        }
        first += TAG;
        first += " |";
        if !block.comment.is_empty() {
            first += "  ";
            first += &block.comment;
        }
        first += block.line_end;
        first + &self.lines(digits, &indentation, block.line_end)
    }

    /// La première ligne, puis les chiffres, sans retour à la ligne à la fin.
    fn lines(&self, digits: &str, indentation: &str, line_end: &str) -> String {
        let rows = digits.len().div_ceil(LINE_WIDTH);
        let margin = indentation.len() + line_end.len();
        let mut text = String::with_capacity(digits.len() + (rows + 2) * margin + LINE_WIDTH);
        text += indentation;
        text += &self.header();
        let mut rest = digits;
        while !rest.is_empty() {
            // Uniquement des chiffres hexadécimaux : un octet par caractère.
            let (row, next) = rest.split_at(LINE_WIDTH.min(rest.len()));
            text += line_end;
            text += indentation;
            text += row;
            rest = next;
        }
        text
    }
}
