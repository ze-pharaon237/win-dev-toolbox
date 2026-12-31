//! Les noms des couleurs d'un thème (RG-604). Chaque outil décrit les siennes (RG-603).

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::core::themes::Role;

/// Par section, puis par clé, comme dans un fichier de thème.
#[derive(Default, Deserialize)]
pub struct ColorTexts(BTreeMap<String, BTreeMap<String, ColorText>>);

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ColorText {
    pub name: String,
    pub help: String,
}

impl ColorTexts {
    pub fn of(&self, role: Role) -> Option<&ColorText> {
        self.0.get(role.section)?.get(role.key)
    }
}
