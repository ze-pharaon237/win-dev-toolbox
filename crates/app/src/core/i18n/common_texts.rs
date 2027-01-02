//! Les textes qui ont le même sens partout : ils sont écrits une seule fois (fix-0009, RG-536).

use serde::Deserialize;

#[cfg(test)]
#[path = "common_texts_test.rs"]
mod common_texts_test;

/// « Annuler » ferme ici une question. Défaire une action a son propre texte, dans son outil.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CommonTexts {
    /// RG-696 : `−` et `+`.
    pub less: String,
    pub more: String,
    /// RG-747 : remet la valeur de départ d'un réglage.
    pub by_default: String,
    /// RG-699 : la croix d'une recherche.
    pub clear_search: String,
    pub none: String,
    pub all: String,
    pub never: String,
    pub ask: String,
    pub no_limit: String,

    pub cancel: String,
    pub close: String,
    pub hide_message: String,
    pub keep: String,
    pub do_not_keep: String,
    pub save_question: String,
    pub save: String,
    pub do_not_save: String,
    pub update: String,
    pub delete: String,
    pub rename: String,
    pub duplicate: String,
    /// `{name}` est remplacé par le nom de l'original.
    pub copy_name: String,
    pub pin: String,
    pub unpin: String,
    pub enlarge: String,
    pub reduce: String,

    pub opening: String,
    pub computing: String,
    pub crashed: String,
    /// `{limit}` est remplacé par une taille.
    pub too_long: String,
    /// Le format d'une date et son heure.
    pub date_format: String,
    /// Le même, sans l'heure.
    pub day_format: String,

    /// RG-743 : deux groupes de réglages, dans JWT et Ansible Vault. Le second aussi dans le bloc-notes.
    pub keeping_block: String,
    pub typing_block: String,
    pub on_close: String,
    pub update_delay: String,
    pub update_delay_help: String,
    pub max_text: String,
    pub millisecond: String,
    pub second: String,
}

impl CommonTexts {
    /// RG-129 : « 300 ms », « 1 s », ou « Aucun ».
    pub fn delay(&self, milliseconds: u32) -> String {
        match milliseconds {
            0 => self.none.clone(),
            _ if milliseconds.is_multiple_of(1000) => {
                format!("{} {}", milliseconds / 1000, self.second)
            }
            _ => format!("{milliseconds} {}", self.millisecond),
        }
    }
}
