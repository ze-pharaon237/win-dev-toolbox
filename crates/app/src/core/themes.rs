//! Les thèmes personnalisés (F-18, RG-595 à RG-609) : leurs couleurs, leurs fichiers et leur historique.
//! Sans affichage.

use std::{
    collections::HashMap,
    fs::{self, File},
    io::{self, Read as _},
    path::{Path, PathBuf},
};

use crate::{
    core::{
        i18n::{ColorText, ColorTexts},
        settings::ThemeChoice,
    },
    system::{
        file_dialog,
        folder::{AppFolder, CACHE, SESSION},
        safe_file,
    },
    tools,
};

#[cfg(test)]
#[path = "themes_test.rs"]
mod themes_test;

/// RG-615 : la version du format. À augmenter quand une couleur est ajoutée, retirée ou renommée.
pub const SCHEMA: u32 = 1;

/// RG-612 : en caractères.
pub const MAX_NAME: usize = 40;

/// Un thème fait 2 Ko. Au-delà, ce fichier n'en est pas un (RG-612).
const MAX_BYTES: u64 = 64 * 1024;
const FOLDER: &str = "themes";
const EXTENSION: &str = "toml";
/// RG-606
const MAX_HISTORY: usize = 30;

/// Windows refuse ces noms de fichier, même suivis d'un point et d'autre chose.
const RESERVED: [&str; 4] = ["con", "prn", "aux", "nul"];
const RESERVED_PORTS: [&str; 2] = ["com", "lpt"];

/// Les thèmes livrés avec l'appli (RG-595).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeTheme {
    Light,
    Dark,
    /// RG-594
    Dark2,
}

/// Rouge, vert, bleu.
pub type Rgb = [u8; 3];

/// Une couleur d'un thème : sa section et sa clé, comme dans `dark.toml`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Role {
    pub section: &'static str,
    pub key: &'static str,
}

impl Role {
    pub const fn new(section: &'static str, key: &'static str) -> Self {
        Self { section, key }
    }
}

/// RG-627 : les couleurs générales dont un outil a besoin.
pub const TEXT: Role = Role::new("colors", "text");
pub const INFO: Role = Role::new("colors", "info");
pub const BACKGROUND: Role = Role::new("colors", "background");
pub const SURFACE: Role = Role::new("colors", "surface");
pub const BORDER: Role = Role::new("colors", "border");
/// La section de la coloration du code, commune à plusieurs outils.
pub const SYNTAX: &str = "syntax";

/// RG-626 : les couleurs d'un outil. Tout est dans son dossier `themes/`.
pub struct ToolColors {
    /// Ses sections pour chaque thème natif, sans l'en-tête d'un fichier de thème.
    pub light: &'static str,
    pub dark: &'static str,
    pub dark_2: &'static str,
    /// RG-607 : les fonds où il affiche ce texte, qui peut être un texte général.
    pub backgrounds: fn(Role) -> Vec<Role>,
    /// RG-616 : la couleur générale à prendre dans un thème créé avant cette section.
    pub replaced_by: &'static [(Role, Role)],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CustomTheme {
    /// RG-595 : le nom de son fichier, sans l'extension. Lui seul désigne un thème : deux thèmes peuvent
    /// avoir le même nom affiché.
    pub id: String,
    pub name: String,
    pub base: ThemeChoice,
    /// Toutes, dans l'ordre du thème natif.
    pub colors: Vec<(Role, Rgb)>,
}

/// Une rubrique des Réglages et les couleurs qu'elle montre (RG-602, RG-603).
pub struct Rubric<'a> {
    pub name: &'a str,
    pub colors: &'a ColorTexts,
}

/// RG-741 : des couleurs du même sujet, réglées ensemble.
pub struct ColorGroup {
    pub title: &'static str,
    pub colors: &'static [Role],
}

/// `#rrggbb`
pub fn to_hex([red, green, blue]: Rgb) -> String {
    format!("#{red:02x}{green:02x}{blue:02x}")
}

pub fn from_hex(text: &str) -> Option<Rgb> {
    let digits = text.strip_prefix('#')?;
    if digits.len() != 6 || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let [_, red, green, blue] = u32::from_str_radix(digits, 16).ok()?.to_be_bytes();
    Some([red, green, blue])
}

impl NativeTheme {
    /// Dans l'ordre de l'écran.
    pub const ALL: [Self; 3] = [Self::Light, Self::Dark, Self::Dark2];

    /// Les couleurs générales, puis celles de chaque outil (RG-627).
    fn parts(self) -> impl Iterator<Item = &'static str> {
        let general = match self {
            Self::Light => include_str!("../../themes/light.toml"),
            Self::Dark => include_str!("../../themes/dark.toml"),
            Self::Dark2 => include_str!("../../themes/dark-2.toml"),
        };
        let of_tools = tools::COLORS.into_iter().map(move |tool| match self {
            Self::Light => tool.light,
            Self::Dark => tool.dark,
            Self::Dark2 => tool.dark_2,
        });
        std::iter::once(general).chain(of_tools)
    }

    /// Le thème entier, comme dans un fichier.
    pub fn source(self) -> String {
        self.parts().collect::<Vec<_>>().join("\n")
    }

    pub fn base(self) -> ThemeChoice {
        match self {
            Self::Light => ThemeChoice::Light,
            Self::Dark | Self::Dark2 => ThemeChoice::Dark,
        }
    }

    /// Dans l'ordre de ses fichiers.
    pub fn colors(self) -> Vec<(Role, Rgb)> {
        self.parts().flat_map(colors_in).collect()
    }
}

/// Une partie d'un thème natif peut venir d'un export : un commentaire peut suivre la valeur (RG-600).
fn colors_in(source: &'static str) -> Vec<(Role, Rgb)> {
    let mut colors = Vec::new();
    let mut section = "";
    for line in source.lines() {
        if let Some(name) = line.strip_prefix('[').and_then(|it| it.strip_suffix(']')) {
            section = name;
        } else if let Some((key, value)) = line.split_once(" = \"")
            && let Some((value, _)) = value.split_once('"')
            && let Some(rgb) = from_hex(value)
        {
            colors.push((Role { section, key }, rgb));
        }
    }
    colors
}

impl From<ThemeChoice> for NativeTheme {
    fn from(base: ThemeChoice) -> Self {
        match base {
            ThemeChoice::Light => Self::Light,
            ThemeChoice::Dark => Self::Dark,
        }
    }
}

/// `light` ou `dark`, comme dans un fichier de thème.
pub fn read_base(text: &str) -> Option<ThemeChoice> {
    match text {
        "light" => Some(ThemeChoice::Light),
        "dark" => Some(ThemeChoice::Dark),
        _ => None,
    }
}

/// Le texte d'un fichier de thème. `Ok(None)` : trop gros pour en être un.
pub fn read_file(path: &Path) -> io::Result<Option<String>> {
    let mut text = String::new();
    // Un octet de plus que permis suffit pour le savoir.
    File::open(path)?
        .take(MAX_BYTES + 1)
        .read_to_string(&mut text)?;
    Ok((text.len() as u64 <= MAX_BYTES).then_some(text))
}

fn is_reserved(file_name: &str) -> bool {
    let name = file_name.split('.').next().unwrap_or_default().trim_end();
    let name = name.to_lowercase();
    let is_port = |port: &str| {
        let number = name.strip_prefix(port);
        number.is_some_and(|number| matches!(number.as_bytes(), [b'1'..=b'9']))
    };
    RESERVED.contains(&&*name) || RESERVED_PORTS.into_iter().any(is_port)
}

impl CustomTheme {
    /// RG-600 : le même format que les thèmes natifs.
    pub fn to_toml(&self) -> String {
        self.to_commented_toml(&[])
    }

    /// RG-600 : pour comprendre le fichier sans l'appli, la rubrique des Réglages au-dessus de chaque section,
    /// puis le nom et le rôle de chaque couleur sur sa ligne.
    pub fn to_commented_toml(&self, rubrics: &[Rubric<'_>]) -> String {
        let name = toml::Value::String(self.name.clone());
        let base = match self.base {
            ThemeChoice::Light => "light",
            ThemeChoice::Dark => "dark",
        };
        let mut text = format!("schema = {SCHEMA}\nname = {name}\nbase = \"{base}\"\n");
        let mut section = "";
        for (role, rgb) in &self.colors {
            let mut found = rubrics
                .iter()
                .filter_map(|it| Some((it, it.colors.of(*role)?)));
            let found = found.next();
            if role.section != section {
                section = role.section;
                let title = found.map(|(rubric, _)| format!("# {}\n", rubric.name));
                text += &format!("\n{}[{section}]\n", title.unwrap_or_default());
            }
            text += &format!("{} = \"{}\"", role.key, to_hex(*rgb));
            if let Some((_, ColorText { name, help })) = found {
                text += &format!(" # {name} - {help}");
            }
            text.push('\n');
        }
        text
    }

    /// RG-609 : une couleur absente prend celle du thème natif de même base.
    fn read(id: &str, text: &str) -> Option<Self> {
        let table: toml::Table = toml::from_str(text).ok()?;
        let schema = table.get("schema")?.as_integer()?;
        if schema > i64::from(SCHEMA) {
            return None;
        }
        let base = read_base(table.get("base")?.as_str()?)?;
        let mut colors = NativeTheme::from(base).colors();
        for (role, rgb) in &mut colors {
            let value = table.get(role.section).and_then(|it| it.get(role.key));
            if let Some(value) = value {
                *rgb = from_hex(value.as_str()?)?;
            }
        }
        // RG-616 : un thème d'avant cette section garde l'aspect qu'il avait.
        for (role, model) in tools::COLORS.iter().flat_map(|tool| tool.replaced_by) {
            if !table.contains_key(role.section) {
                let model = colors.iter().find(|(it, _)| it == model)?.1;
                colors.iter_mut().find(|(it, _)| it == role)?.1 = model;
            }
        }
        Some(Self {
            id: id.to_owned(),
            name: table.get("name")?.as_str()?.to_owned(),
            base,
            colors,
        })
    }

    pub fn color(&self, role: Role) -> Option<Rgb> {
        let found = self.colors.iter().find(|(it, _)| *it == role);
        found.map(|(_, rgb)| *rgb)
    }
}

/// Tous les thèmes personnalisés.
pub struct Themes {
    /// Le dossier de l'appli.
    root: Option<PathBuf>,
    /// RG-611 : faux si ce dossier n'est pas modifiable. Les thèmes sont lus quand même.
    can_save: bool,
    list: Vec<CustomTheme>,
    /// RG-610 : les fichiers illisibles, par leur nom.
    unreadable: Vec<String>,
    /// RG-606 : par thème et par couleur, la plus récente en premier. Jamais enregistré.
    history: HashMap<(String, Role), Vec<Rgb>>,
}

impl Themes {
    pub fn load(folder: &AppFolder) -> Self {
        let mut themes = Self {
            root: folder.root().map(Path::to_owned),
            can_save: folder.writable_root().is_some(),
            list: Vec::new(),
            unreadable: Vec::new(),
            history: HashMap::new(),
        };
        themes.reload();
        themes
    }

    /// RG-617 : relit tous les fichiers. L'historique reste.
    pub fn reload(&mut self) {
        self.list.clear();
        self.unreadable.clear();
        let folder = self
            .root
            .as_ref()
            .map(|root| root.join(SESSION).join(FOLDER));
        let files = folder.and_then(|folder| fs::read_dir(folder).ok());
        for path in files.into_iter().flatten().flatten().map(|it| it.path()) {
            if path.extension().is_some_and(|it| it == EXTENSION)
                && let Some(id) = path.file_stem().and_then(|it| it.to_str())
            {
                let text = read_file(&path).ok().flatten();
                match text.and_then(|text| CustomTheme::read(id, &text)) {
                    Some(theme) => self.list.push(theme),
                    None => self.unreadable.push(format!("{id}.{EXTENSION}")),
                }
            }
        }
        self.unreadable.sort();
        self.sort();
    }

    /// Par nom affiché. Deux thèmes du même nom se suivent, dans l'ordre de leurs fichiers.
    fn sort(&mut self) {
        self.list
            .sort_by_cached_key(|theme| (theme.name.to_lowercase(), theme.id.clone()));
    }

    pub fn unreadable(&self) -> &[String] {
        &self.unreadable
    }

    pub fn can_save(&self) -> bool {
        self.can_save
    }

    pub fn list(&self) -> &[CustomTheme] {
        &self.list
    }

    pub fn get(&self, id: &str) -> Option<&CustomTheme> {
        self.list.iter().find(|theme| theme.id == id)
    }

    /// RG-597 : sans tenir compte des majuscules. `except` : le thème qui change de nom.
    pub fn is_name_taken(&self, name: &str, except: Option<&str>) -> bool {
        let name = name.to_lowercase();
        let mut others = self.list.iter().filter(|it| Some(&*it.id) != except);
        others.any(|theme| theme.name.to_lowercase() == name)
    }

    /// RG-597, RG-614 : un nouveau thème, avec ces couleurs. Rend son `id`.
    pub fn create(
        &mut self,
        name: String,
        base: ThemeChoice,
        colors: Vec<(Role, Rgb)>,
    ) -> io::Result<String> {
        // RG-597 : le nom du thème, sans ce que Windows refuse dans un nom de fichier.
        let wanted = file_dialog::allowed_name(&name);
        let wanted = match wanted.trim_matches([' ', '.']) {
            "" => "theme".to_owned(),
            wanted if is_reserved(wanted) => format!("theme-{wanted}"),
            wanted => wanted.to_owned(),
        };
        let mut number = 1;
        let mut id = wanted.clone();
        // Un fichier illisible n'est pas dans la liste, mais il ne faut pas l'écraser (RG-610).
        while self.get(&id).is_some() || self.file(&id).is_some_and(|file| file.exists()) {
            number += 1;
            id = format!("{wanted}-{number}");
        }
        self.list.push(CustomTheme {
            id: id.clone(),
            name,
            base,
            colors,
        });
        self.sort();
        if let Err(error) = self.save(&id) {
            // Il disparaîtrait à la fermeture : mieux vaut ne pas le montrer.
            self.list.retain(|theme| theme.id != id);
            return Err(error);
        }
        Ok(id)
    }

    /// RG-598 : seul le nom affiché change. Le fichier garde le sien, qui désigne le thème (RG-595).
    pub fn rename(&mut self, id: &str, name: String) -> io::Result<()> {
        let Some(theme) = self.list.iter_mut().find(|theme| theme.id == id) else {
            return Ok(());
        };
        let before = std::mem::replace(&mut theme.name, name);
        let result = self.save(id);
        if result.is_err()
            && let Some(theme) = self.list.iter_mut().find(|theme| theme.id == id)
        {
            theme.name = before;
        }
        self.sort();
        result
    }

    /// RG-599
    pub fn delete(&mut self, id: &str) -> io::Result<()> {
        if let Some(file) = self.file(id) {
            match fs::remove_file(file) {
                // Déjà supprimé à la main.
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                result => result?,
            }
        }
        self.list.retain(|theme| theme.id != id);
        self.history.retain(|(theme, _), _| theme != id);
        Ok(())
    }

    /// Change une couleur sans l'enregistrer : c'est l'aperçu (RG-605).
    pub fn preview(&mut self, id: &str, role: Role, rgb: Rgb) {
        let theme = self.list.iter_mut().find(|theme| theme.id == id);
        let color = theme.and_then(|theme| theme.colors.iter_mut().find(|(it, _)| *it == role));
        if let Some((_, color)) = color {
            *color = rgb;
        }
    }

    /// RG-605, RG-606 : la couleur est choisie. `before` : celle d'avant l'aperçu.
    pub fn keep(&mut self, id: &str, role: Role, before: Rgb) -> io::Result<()> {
        let Some(now) = self.get(id).and_then(|theme| theme.color(role)) else {
            return Ok(());
        };
        let history = self.history.entry((id.to_owned(), role)).or_default();
        // Celle d'avant manque au premier changement, et après une modification du fichier (RG-617).
        history.retain(|rgb| *rgb != now && *rgb != before);
        history.insert(0, before);
        history.insert(0, now);
        history.truncate(MAX_HISTORY);
        self.save(id)
    }

    /// RG-606 : vide tant que la couleur n'a pas changé depuis l'ouverture de l'appli.
    pub fn history(&self, id: &str, role: Role) -> &[Rgb] {
        let history = self.history.get(&(id.to_owned(), role));
        history.map_or(&[], Vec::as_slice)
    }

    fn file(&self, id: &str) -> Option<PathBuf> {
        let folder = self.root.as_ref()?.join(SESSION).join(FOLDER);
        Some(folder.join(format!("{id}.{EXTENSION}")))
    }

    fn save(&self, id: &str) -> io::Result<()> {
        let root = self.root.as_ref().filter(|_| self.can_save);
        let (Some(root), Some(file), Some(theme)) = (root, self.file(id), self.get(id)) else {
            return Ok(());
        };
        let temporary = root.join(CACHE).join("theme.toml");
        safe_file::replace(&temporary, &file, theme.to_toml().as_bytes())
    }
}
