//! Un titre sans les noms qui répètent sa bibliothèque (RG-554).

#[cfg(test)]
#[path = "short_title_test.rs"]
mod short_title_test;

/// En dessous, un nom se retrouverait par hasard dans un autre mot.
const LEAST_LETTERS: usize = 3;

/// « vite: vite-plus: Vite: Remote code… » devient « Remote code… » pour `vite`. Un autre nom reste, une
/// seule fois : il dit d'où vient la vulnérabilité.
pub fn of<'a>(title: &'a str, library: &str) -> &'a str {
    // « org.apache:log4j-core » et « @babel/traverse » : seule la fin est répétée.
    let name = library.rsplit([':', '/']).next().unwrap_or(library);
    let name = name.to_lowercase();
    let mut rest = title.trim();
    while let Some((first, after)) = split_name(rest) {
        let first = first.to_lowercase();
        let is_library =
            first == name || (name.chars().count() >= LEAST_LETTERS && first.contains(&name));
        let is_repeated = split_name(after).is_some_and(|(next, _)| next.to_lowercase() == first);
        if !is_library && !is_repeated {
            break;
        }
        rest = after;
    }
    rest
}

/// Un nom sans espace, suivi de « : » et d'autre chose.
fn split_name(text: &str) -> Option<(&str, &str)> {
    let (name, after) = text.split_once(": ")?;
    let after = after.trim_start();
    let is_name = !name.is_empty() && !name.contains(char::is_whitespace) && !after.is_empty();
    is_name.then_some((name, after))
}
