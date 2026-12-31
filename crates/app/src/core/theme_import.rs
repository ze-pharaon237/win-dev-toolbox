//! Contrôle un fichier de thème avant de l'importer (RG-612, RG-613, RG-615). Tout ou rien. Un problème ne
//! cite jamais le contenu du fichier, seulement une ligne ou le nom d'une clé attendue.

use toml::de::{DeInteger, DeTable, DeValue};

use crate::core::{
    settings::ThemeChoice,
    themes::{self, MAX_NAME, NativeTheme, Rgb, Role, SCHEMA},
};

#[cfg(test)]
#[path = "theme_import_test.rs"]
mod theme_import_test;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportedTheme {
    pub name: String,
    pub base: ThemeChoice,
    pub colors: Vec<(Role, Rgb)>,
}

/// `line` : à partir de 1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImportProblem {
    Unreadable,
    TooBig,
    /// Aussi une clé en double.
    NotToml {
        line: usize,
    },
    /// RG-615 : la version du format trouvée dans le fichier.
    Obsolete {
        found: i64,
    },
    TooRecent {
        found: i64,
    },
    WrongValue {
        line: usize,
    },
    WrongColor {
        line: usize,
    },
    UnknownKey {
        line: usize,
    },
    /// Une clé que l'appli attend, comme `colors.text`.
    Missing(String),
}

pub fn read(text: &str) -> Result<ImportedTheme, ImportProblem> {
    let line_at = |at: usize| {
        let before = text.as_bytes().iter().take(at);
        1 + before.filter(|byte| **byte == b'\n').count()
    };
    let table = DeTable::parse(text).map_err(|error| ImportProblem::NotToml {
        line: line_at(error.span().map_or(0, |span| span.start)),
    })?;
    let table = table.get_ref();
    check_schema(table, line_at)?;

    let mut name = None;
    let mut base = None;
    let mut colors: Vec<(Role, Option<Rgb>)> = NativeTheme::Dark
        .colors()
        .into_iter()
        .map(|(role, _)| (role, None))
        .collect();
    // La table est rangée par clé : le premier problème du fichier est cherché à part.
    let mut problems = Vec::new();
    for (key, value) in table {
        let line = line_at(value.span().start);
        match (&**key.get_ref(), value.get_ref()) {
            ("schema", _) => {}
            ("name", value) => {
                name = value.as_str().and_then(read_name);
                if name.is_none() {
                    problems.push((line, ImportProblem::WrongValue { line }));
                }
            }
            ("base", value) => {
                base = value.as_str().and_then(themes::read_base);
                if base.is_none() {
                    problems.push((line, ImportProblem::WrongValue { line }));
                }
            }
            (section, DeValue::Table(section_colors))
                if colors.iter().any(|(role, _)| role.section == section) =>
            {
                for (key, value) in section_colors {
                    let wanted = &**key.get_ref();
                    let mut roles = colors.iter_mut();
                    let color =
                        roles.find(|(role, _)| role.section == section && role.key == wanted);
                    let Some((_, color)) = color else {
                        let line = line_at(key.span().start);
                        problems.push((line, ImportProblem::UnknownKey { line }));
                        continue;
                    };
                    *color = value.get_ref().as_str().and_then(themes::from_hex);
                    if color.is_none() {
                        let line = line_at(value.span().start);
                        problems.push((line, ImportProblem::WrongColor { line }));
                    }
                }
            }
            _ => {
                let line = line_at(key.span().start);
                problems.push((line, ImportProblem::UnknownKey { line }));
            }
        }
    }
    if let Some((_, problem)) = problems.into_iter().min_by_key(|(line, _)| *line) {
        return Err(problem);
    }
    let missing = |key: &str| ImportProblem::Missing(key.to_owned());
    let colors = colors.into_iter().map(|(role, rgb)| {
        let rgb = rgb.ok_or_else(|| missing(&format!("{}.{}", role.section, role.key)))?;
        Ok((role, rgb))
    });
    Ok(ImportedTheme {
        name: name.ok_or_else(|| missing("name"))?,
        base: base.ok_or_else(|| missing("base"))?,
        colors: colors.collect::<Result<_, _>>()?,
    })
}

/// RG-615 : contrôlée en premier. Avec une autre version, le reste n'aurait pas de sens.
fn check_schema(
    table: &DeTable<'_>,
    line_at: impl Fn(usize) -> usize,
) -> Result<(), ImportProblem> {
    let schema = table.get("schema");
    let schema = schema.ok_or_else(|| ImportProblem::Missing("schema".to_owned()))?;
    let number = schema.get_ref().as_integer().and_then(read_number);
    let found = number.ok_or_else(|| ImportProblem::WrongValue {
        line: line_at(schema.span().start),
    })?;
    match found.cmp(&i64::from(SCHEMA)) {
        std::cmp::Ordering::Less => Err(ImportProblem::Obsolete { found }),
        std::cmp::Ordering::Equal => Ok(()),
        std::cmp::Ordering::Greater => Err(ImportProblem::TooRecent { found }),
    }
}

fn read_number(number: &DeInteger<'_>) -> Option<i64> {
    i64::from_str_radix(number.as_str(), number.radix()).ok()
}

fn read_name(name: &str) -> Option<String> {
    let name = name.trim();
    let is_allowed = !name.is_empty()
        && name.chars().count() <= MAX_NAME
        && !name.contains(|letter: char| letter.is_control());
    is_allowed.then(|| name.to_owned())
}
