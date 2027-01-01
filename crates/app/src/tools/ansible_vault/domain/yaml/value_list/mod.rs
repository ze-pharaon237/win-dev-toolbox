//! Toutes les valeurs `!vault` d'un YAML collé (F-45, RG-204 à RG-209, RG-214, RG-229). Sans egui
//! (RG-19).

use std::sync::Arc;

use super::yaml_text;
use crate::{
    core::worker::{Cancel, Cancelled},
    tools::ansible_vault::domain::{
        linked::{Made, Secret, State},
        vault::{
            encryption::{Sealed, encrypt, new_salt},
            password,
            pasted_text::{Block, Found, Pasted, is_only_a_vault},
            progress::Progress,
            reading::{Content, Problem, open},
            shape::{Form, Shape},
        },
    },
};

#[cfg(test)]
#[path = "value_list_test.rs"]
pub mod value_list_test;

/// Le YAML collé. Il ne change plus : seuls les blocs modifiés sont remplacés à l'écriture (RG-207).
pub struct Document {
    pub text: String,
    pub entries: Vec<Entry>,
    /// RG-209 : dans l'ordre du fichier.
    pub labels: Vec<Label>,
}

/// Une valeur, telle qu'elle est dans le fichier.
pub struct Entry {
    /// La première ligne est la ligne 1.
    pub line: usize,
    /// Vide si la valeur n'a pas de nom.
    pub name: String,
    /// Sa place dans `labels`. `None` : aucune valeur lisible n'a cette étiquette.
    label: Option<usize>,
    vault: Result<Vault, Problem>,
}

struct Vault {
    pasted: Pasted,
    block: Block,
}

pub struct Label {
    /// Vide : pas de vault ID.
    pub name: String,
    /// Le nombre de valeurs, abîmées comprises.
    pub count: usize,
}

/// Une valeur et ce qui lui est arrivé depuis.
#[derive(Clone, Default)]
pub(in crate::tools::ansible_vault::domain) struct Value {
    pub opened: Option<OpenedValue>,
    /// Ce que j'ai tapé à la place du contenu.
    pub typed: Option<Arc<str>>,
    /// Le dernier chiffrement : il ressert tant que rien ne change (RG-183).
    pub made: Option<Arc<Made>>,
    /// Le bloc du fichier est remplacé par `made`.
    pub is_changed: bool,
    /// RG-190 : le texte tapé est un vault, et n'est pas chiffré.
    pub holds_a_vault: bool,
    /// RG-199 : ce qui a été copié en dernier, si ce n'est pas l'original.
    pub copied: Option<Arc<Secret>>,
    pub problem: Option<Problem>,
}

#[derive(Clone)]
pub(in crate::tools::ansible_vault::domain) struct OpenedValue {
    pub secret: Arc<Secret>,
    /// RG-229 : le champ de mot de passe qui l'a ouverte, dans l'ordre de `labels`.
    pub field: usize,
}

/// La copier est rapide : les textes sont partagés par des `Arc`.
#[derive(Clone)]
pub struct List {
    pub document: Arc<Document>,
    pub(in crate::tools::ansible_vault::domain) values: Vec<Value>,
    /// RG-214 : pour chaque étiquette, son mot de passe quand sa dernière valeur s'est ouverte.
    pub(in crate::tools::ansible_vault::domain) kept: Vec<String>,
    /// Les mots de passe du dernier calcul : ils n'ouvrent aucune des valeurs qui restent.
    pub(in crate::tools::ansible_vault::domain) tried: Vec<String>,
}

impl Document {
    /// `None` si aucun de ces vaults n'est une valeur YAML.
    pub fn new(
        text: String,
        found: Vec<Found>,
        cancel: &Cancel,
    ) -> Result<Option<Self>, Cancelled> {
        if !found.iter().any(|found| found.is_value) {
            return Ok(None);
        }
        let mut labels: Vec<Label> = Vec::new();
        let mut entries = Vec::with_capacity(found.len());
        let mut names = Vec::with_capacity(found.len());
        for found in found {
            cancel.check()?;
            let vault = check(found.vault);
            if vault.is_ok() && labels.iter().all(|label| label.name != found.label) {
                labels.push(Label {
                    name: found.label.clone(),
                    count: 0,
                });
            }
            names.push(found.label);
            entries.push(Entry {
                line: found.line,
                name: found.name,
                label: None,
                vault,
            });
        }
        // Un vault abîmé peut précéder ceux qui ont la même étiquette.
        for (entry, name) in entries.iter_mut().zip(names) {
            entry.label = labels.iter().position(|label| label.name == name);
            if let Some(label) = entry.label {
                labels[label].count += 1;
            }
        }
        Ok(Some(Self {
            text,
            entries,
            labels,
        }))
    }
}

/// Un vault abîmé est signalé même sans mot de passe, qui ne servirait à rien.
fn check(vault: Result<Pasted, Problem>) -> Result<Vault, Problem> {
    let mut pasted = vault?;
    let block = pasted.block.take().ok_or(Problem::NotAValue)?;
    if Sealed::parse(&pasted.digits).is_none() {
        return Err(Problem::Damaged);
    }
    Ok(Vault { pasted, block })
}

impl List {
    pub fn new(document: Document) -> Self {
        Self {
            values: vec![Value::default(); document.entries.len()],
            kept: vec![String::new(); document.labels.len()],
            tried: Vec::new(),
            document: Arc::new(document),
        }
    }

    pub fn len(&self) -> usize {
        self.values.len()
    }

    /// Ce qu'il y a, ou ce qu'il y aura, dans le vault. `None` tant qu'il n'est pas ouvert.
    fn bytes(&self, index: usize) -> Option<&[u8]> {
        let value = self.values.get(index)?;
        let opened = value.opened.as_ref()?;
        Some(match &value.typed {
            Some(text) => text.as_bytes(),
            None => opened.secret.content.as_bytes(),
        })
    }

    /// `None` si la valeur n'est pas ouverte, ou n'est pas du texte (RG-179).
    pub fn text(&self, index: usize) -> Option<&str> {
        let value = self.values.get(index)?;
        match (&value.typed, &value.opened.as_ref()?.secret.content) {
            (Some(text), _) => Some(text),
            (None, Content::Text(text)) => Some(text),
            (None, Content::Binary(_)) => None,
        }
    }

    /// RG-179
    pub fn binary_size(&self, index: usize) -> Option<usize> {
        match &self.values.get(index)?.opened.as_ref()?.secret.content {
            Content::Binary(bytes) => Some(bytes.len()),
            Content::Text(_) => None,
        }
    }

    /// RG-206 : pourquoi cette valeur n'est pas ouverte. `None` aussi s'il manque un mot de passe.
    pub fn problem(&self, index: usize) -> Option<&Problem> {
        match &self.document.entries.get(index)?.vault {
            Err(problem) => Some(problem),
            Ok(_) => self.values.get(index)?.problem.as_ref(),
        }
    }

    /// RG-190
    pub fn holds_a_vault(&self, index: usize) -> bool {
        let value = self.values.get(index);
        value.is_some_and(|value| value.holds_a_vault)
    }

    /// RG-207 : le texte de cette valeur, et d'aucune autre.
    pub fn set_text(&mut self, index: usize, text: &str) {
        let Some(value) = self.values.get_mut(index) else {
            return;
        };
        let Some(opened) = &value.opened else {
            return;
        };
        let is_original = opened.secret.content.as_bytes() == text.as_bytes();
        value.typed = (!is_original).then(|| text.into());
    }

    /// RG-206
    pub fn opened_count(&self) -> usize {
        let is_opened = |value: &&Value| value.opened.is_some();
        self.values.iter().filter(is_opened).count()
    }

    /// RG-227 : les valeurs dont le bloc reste chiffré dans le YAML clair.
    pub fn closed_count(&self) -> usize {
        let is_closed = |index: &usize| self.text(*index).is_none();
        (0..self.len()).filter(is_closed).count()
    }

    /// RG-182 : les lignes des blocs encore écrits avec `>`.
    pub fn folded_lines(&self) -> Vec<usize> {
        let entries = self.document.entries.iter().zip(&self.values);
        entries
            .filter(|(entry, value)| {
                let is_folded = entry
                    .vault
                    .as_ref()
                    .is_ok_and(|vault| vault.block.is_folded);
                is_folded && !value.is_changed
            })
            .map(|(entry, _)| entry.line)
            .collect()
    }

    /// RG-214 : toutes les valeurs de cette étiquette sont ouvertes.
    fn is_open(&self, label: usize) -> bool {
        let mut entries = self.document.entries.iter().zip(&self.values);
        entries.all(|(entry, value)| entry.label != Some(label) || value.opened.is_some())
    }

    /// RG-229 : les valeurs qui suivent ce champ.
    fn followers(&self, field: usize) -> impl Iterator<Item = &OpenedValue> {
        let opened = self.values.iter().filter_map(|value| value.opened.as_ref());
        opened.filter(move |opened| opened.field == field)
    }

    /// RG-186, RG-214 : pour chaque champ, le nouveau mot de passe des valeurs qui le suivent. `None` :
    /// chacune garde le sien.
    fn new_passwords<'a>(&self, passwords: &'a [String]) -> Vec<Option<&'a str>> {
        let fields = passwords.iter().zip(&self.kept).enumerate();
        fields
            .map(|(field, (typed, kept))| {
                let typed = password::clean(typed);
                let is_new = typed != kept && self.is_open(field);
                (is_new && self.followers(field).next().is_some()).then_some(typed)
            })
            .collect()
    }

    /// RG-186 : un mot de passe vidé, alors que des valeurs le suivent.
    pub fn lacks_a_password(&self, passwords: &[String]) -> bool {
        self.new_passwords(passwords).contains(&Some(""))
    }

    /// RG-214 : ce mot de passe n'est celui d'aucune valeur ouverte, et ne modifie rien.
    pub fn ignores(&self, field: usize, typed: &str) -> bool {
        let typed = password::clean(typed);
        let mut followers = self.followers(field).peekable();
        !typed.is_empty()
            && !self.is_open(field)
            && followers.peek().is_some()
            && followers.all(|opened| opened.secret.password != typed)
    }

    /// RG-199 : une valeur ou son mot de passe n'est plus celui du fichier lu ou copié.
    pub fn has_uncopied_change(&self, passwords: &[String]) -> bool {
        let new_passwords = self.new_passwords(passwords);
        self.values.iter().enumerate().any(|(index, value)| {
            let Some(opened) = &value.opened else {
                return false;
            };
            let saved = value.copied.as_ref().unwrap_or(&opened.secret);
            let password = new_passwords[opened.field].unwrap_or(&opened.secret.password);
            saved.password != password || Some(saved.content.as_bytes()) != self.bytes(index)
        })
    }

    pub fn mark_as_copied(&mut self) {
        for value in &mut self.values {
            let made = value.made.as_ref().filter(|_| value.is_changed);
            value.copied = made.map(|made| Arc::clone(&made.secret));
        }
    }

    /// Ouvre ce qui peut l'être, puis chiffre ce qui a changé.
    pub fn follow(
        &mut self,
        passwords: &[String],
        progress: &Progress,
        cancel: &Cancel,
    ) -> Result<State, Cancelled> {
        let fields = 0..self.document.labels.len();
        let was_open: Vec<_> = fields.clone().map(|field| self.is_open(field)).collect();
        self.open(passwords, progress, cancel)?;
        for field in fields {
            // Celui qui ouvre la dernière valeur ne modifie pas les autres.
            if !was_open[field] && self.is_open(field) {
                password::clean(&passwords[field]).clone_into(&mut self.kept[field]);
            }
        }
        self.encrypt(passwords, progress, cancel)?;
        Ok(self.state(passwords))
    }

    /// RG-209 : avec le mot de passe de son étiquette, puis avec les autres.
    fn open(
        &mut self,
        passwords: &[String],
        progress: &Progress,
        cancel: &Cancel,
    ) -> Result<(), Cancelled> {
        let typed: Vec<_> = passwords.iter().map(|text| password::clean(text)).collect();
        let is_known = |text: &str| self.tried.iter().any(|tried| tried == text);
        let new: Vec<_> = (0..typed.len())
            .filter(|field| !typed[*field].is_empty() && !is_known(typed[*field]))
            .collect();
        let has_password = typed.iter().any(|text| !text.is_empty());
        let entries = self.document.entries.iter().zip(&mut self.values);
        let closed: Vec<_> = entries
            .filter_map(|(entry, value)| {
                let vault = entry.vault.as_ref().ok()?;
                value
                    .opened
                    .is_none()
                    .then_some((entry.label, vault, value))
            })
            .collect();
        if !new.is_empty() {
            progress.start(closed.len());
        }
        for (label, vault, value) in closed {
            cancel.check()?;
            let own = new.iter().copied().filter(|field| Some(*field) == label);
            let others = new.iter().copied().filter(|field| Some(*field) != label);
            // Le même mot de passe dans deux champs ne s'essaie qu'une fois.
            let mut done: Vec<&str> = Vec::new();
            let known = value.problem.take().unwrap_or(Problem::WrongPassword);
            value.problem = has_password.then_some(known);
            for field in own.chain(others) {
                let password = typed[field];
                if done.contains(&password) {
                    continue;
                }
                done.push(password);
                match open(&vault.pasted.digits, password, cancel)? {
                    Ok(content) => {
                        let secret = Arc::new(Secret {
                            content,
                            password: password.to_owned(),
                        });
                        value.opened = Some(OpenedValue { secret, field });
                        value.problem = None;
                        break;
                    }
                    Err(problem) => value.problem = Some(problem),
                }
            }
            progress.step();
        }
        self.tried = typed.into_iter().map(str::to_owned).collect();
        Ok(())
    }

    /// RG-183, RG-184, RG-207 : seules les valeurs qui ont changé.
    fn encrypt(
        &mut self,
        passwords: &[String],
        progress: &Progress,
        cancel: &Cancel,
    ) -> Result<(), Cancelled> {
        let new_passwords = self.new_passwords(passwords);
        let mut to_encrypt = Vec::new();
        for (index, value) in self.values.iter_mut().enumerate() {
            cancel.check()?;
            let Some(OpenedValue { secret, field }) = &value.opened else {
                continue;
            };
            let password = new_passwords[*field].unwrap_or(&secret.password);
            value.is_changed = false;
            value.holds_a_vault = value.typed.as_deref().is_some_and(is_only_a_vault);
            let is_original = value.typed.is_none() && secret.password == password;
            // RG-186 : sans mot de passe, rien n'est chiffré.
            if is_original || value.holds_a_vault || password.is_empty() {
                continue;
            }
            value.is_changed = true;
            let content = match &value.typed {
                Some(text) => text.as_bytes(),
                None => secret.content.as_bytes(),
            };
            let is_ready = value.made.as_ref().is_some_and(|made| {
                made.secret.password == password && made.secret.content.as_bytes() == content
            });
            if !is_ready {
                to_encrypt.push((index, password.to_owned()));
            }
        }
        if !to_encrypt.is_empty() {
            progress.start(to_encrypt.len());
        }
        for (index, password) in to_encrypt {
            let bytes = self.bytes(index).unwrap_or_default();
            let digits = encrypt(bytes, &password, &new_salt(), cancel)?;
            let content = match self.text(index) {
                Some(text) => Content::Text(text.to_owned()),
                // RG-179 : un contenu qui n'est pas du texte peut changer de mot de passe.
                None => Content::Binary(bytes.to_vec()),
            };
            let secret = Arc::new(Secret { content, password });
            self.values[index].made = Some(Arc::new(Made { digits, secret }));
            progress.step();
        }
        Ok(())
    }

    /// RG-201
    fn state(&self, passwords: &[String]) -> State {
        let new_passwords = self.new_passwords(passwords);
        let is_blank = |text: &String| password::clean(text).is_empty();
        if self.values.iter().any(|value| value.holds_a_vault) {
            State::AlreadyAVault
        } else if new_passwords.contains(&Some("")) {
            State::MissingPassword
        } else if self.opened_count() == 0 {
            // Sans étiquette, toutes les valeurs sont abîmées : aucun mot de passe n'y changerait rien.
            if !passwords.is_empty() && passwords.iter().all(is_blank) {
                State::MissingPassword
            } else {
                State::NoneOpened
            }
        } else if new_passwords.iter().any(Option::is_some) {
            State::NewPassword
        } else if self.values.iter().any(|value| value.is_changed) {
            State::Encrypted
        } else {
            State::Opened
        }
    }

    /// RG-207 : le YAML à jour. Tout ce qui n'a pas changé est identique au caractère près.
    pub fn write(&self) -> String {
        self.replace_blocks(|index, vault| {
            let value = &self.values[index];
            let made = value.made.as_ref().filter(|_| value.is_changed)?;
            let shape = Shape {
                form: Form::YamlValue,
                name: vault.block.name.clone(),
                label: vault.pasted.label.clone(),
            };
            Some(shape.rewrite(&made.digits, &vault.block))
        })
    }

    /// RG-208, RG-227 : le même YAML, avec les valeurs en clair.
    pub fn write_clear(&self) -> String {
        self.replace_blocks(|index, vault| {
            let mut line = vault.block.before.clone();
            line += &yaml_text::write(self.text(index)?);
            if !vault.block.comment.is_empty() {
                line += "  ";
                line += &vault.block.comment;
            }
            Some(line)
        })
    }

    /// `replace` donne le nouveau bloc, ou `None` pour garder celui du fichier.
    fn replace_blocks(&self, replace: impl Fn(usize, &Vault) -> Option<String>) -> String {
        let source = &self.document.text;
        let mut text = String::with_capacity(source.len());
        let mut end = 0;
        for (index, entry) in self.document.entries.iter().enumerate() {
            if let Ok(vault) = &entry.vault
                && let Some(block) = replace(index, vault)
            {
                text += &source[end..vault.pasted.place.start];
                text += &block;
                end = vault.pasted.place.end;
            }
        }
        text += &source[end..];
        text
    }

    /// Le champ où ranger un mot de passe saisi avant de coller le fichier : celui de la première
    /// étiquette qu'il ouvre.
    pub fn field_for(&self, typed: &str, cancel: &Cancel) -> Result<usize, Cancelled> {
        let typed = password::clean(typed);
        if typed.is_empty() || self.document.labels.len() < 2 {
            return Ok(0);
        }
        for field in 0..self.document.labels.len() {
            let mut entries = self.document.entries.iter();
            let vault = entries.find_map(|entry| {
                let vault = entry.vault.as_ref().ok()?;
                (entry.label == Some(field)).then_some(vault)
            });
            if let Some(vault) = vault
                && open(&vault.pasted.digits, typed, cancel)?.is_ok()
            {
                return Ok(field);
            }
        }
        Ok(0)
    }

    /// RG-210 : la taille des textes clairs.
    pub fn clear_size(&self) -> usize {
        let sizes = (0..self.len()).filter_map(|index| self.bytes(index));
        sizes.map(<[u8]>::len).sum()
    }
}
