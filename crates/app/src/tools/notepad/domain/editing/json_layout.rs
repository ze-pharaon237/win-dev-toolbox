//! Mettre en page un JSON (RG-442) : seuls les espaces entre ses éléments changent. Sans egui (RG-19).

use serde::de::IgnoredAny;

#[cfg(test)]
#[path = "json_layout_test.rs"]
mod json_layout_test;

/// Rend le numéro de la première ligne incorrecte si ce n'est pas du JSON.
pub fn format(text: &str, indent: &str) -> Result<String, usize> {
    serde_json::from_str::<IgnoredAny>(text).map_err(|error| error.line())?;
    let mut out = String::with_capacity(text.len() * 2);
    let mut depth = 0;
    let mut letters = text.chars().peekable();
    while let Some(letter) = letters.next() {
        match letter {
            '"' => {
                out.push(letter);
                // Un texte est recopié tel quel, jusqu'à son guillemet.
                let mut is_escaped = false;
                for inside in letters.by_ref() {
                    out.push(inside);
                    if inside == '"' && !is_escaped {
                        break;
                    }
                    is_escaped = inside == '\\' && !is_escaped;
                }
            }
            '{' | '[' => {
                out.push(letter);
                while letters.next_if(|next| next.is_ascii_whitespace()).is_some() {}
                if let Some(close) = letters.next_if(|next| matches!(next, '}' | ']')) {
                    out.push(close);
                } else {
                    depth += 1;
                    start_line(&mut out, indent, depth);
                }
            }
            '}' | ']' => {
                depth -= 1;
                start_line(&mut out, indent, depth);
                out.push(letter);
            }
            ',' => {
                out.push(letter);
                start_line(&mut out, indent, depth);
            }
            ':' => out.push_str(": "),
            _ if letter.is_ascii_whitespace() => {}
            _ => out.push(letter),
        }
    }
    Ok(out)
}

fn start_line(out: &mut String, indent: &str, depth: usize) {
    out.push('\n');
    out.push_str(&indent.repeat(depth));
}
