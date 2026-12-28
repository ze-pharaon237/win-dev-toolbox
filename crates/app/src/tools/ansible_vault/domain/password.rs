//! Le mot de passe tel qu'Ansible le lit (RG-195). Sans egui (RG-19).

#[cfg(test)]
#[path = "password_test.rs"]
mod password_test;

/// Les espaces que Python retire, et seulement ceux-là. `trim` en retirerait d'autres, comme l'espace
/// insécable : le mot de passe ne serait plus le même que dans Ansible.
const SPACES: [char; 6] = [' ', '\t', '\n', '\r', '\x0b', '\x0c'];

/// Sans les espaces du début et de la fin.
pub fn clean(typed: &str) -> &str {
    typed.trim_matches(SPACES)
}

pub fn has_outer_space(typed: &str) -> bool {
    clean(typed).len() != typed.len()
}
