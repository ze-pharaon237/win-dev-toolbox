//! Lit au fil de l'eau ce que Trivy écrit pendant qu'il travaille (RG-250, RG-251).
//! Ses messages finissent par un retour à la ligne. Son avancement, lui, n'a aucun séparateur :
//! « 8.97 MiB / 149.44 MiB [--->___] 6.00% ? p/s ?19.80 MiB / 149.44 MiB [… ».

#[cfg(test)]
#[path = "trivy_output_test.rs"]
mod trivy_output_test;

/// Entre les Mo reçus et le total.
const SLASH: &str = " / ";
/// L'avancement non terminé est relu avec la suite. Au-delà, ce n'est plus un avancement.
const LONGEST_REST: usize = 64 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Received {
    pub bytes: u64,
    pub total: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Heard {
    Message(String),
    Received(Received),
}

#[derive(Default)]
pub struct TrivyOutput {
    /// La fin du dernier morceau lu, pas encore comprise.
    rest: Vec<u8>,
}

impl TrivyOutput {
    /// Un morceau peut s'arrêter n'importe où, même au milieu d'une lettre accentuée.
    pub fn read(&mut self, bytes: &[u8]) -> Vec<Heard> {
        self.rest.extend_from_slice(bytes);
        let mut heard = Vec::new();
        while let Some(end) = self.rest.iter().position(|&byte| byte == b'\n') {
            let line: Vec<u8> = self.rest.drain(..=end).collect();
            read_line(&String::from_utf8_lossy(&line), &mut heard);
        }
        let text = String::from_utf8_lossy(&self.rest).into_owned();
        if let Some((received, start)) = last_received(&text) {
            heard.push(Heard::Received(received));
            // Le texte peut contenir des caractères remplacés : seul un texte intact est raccourci.
            if text.len() == self.rest.len() {
                self.rest.drain(..start);
            }
        } else if self.rest.len() > LONGEST_REST {
            self.rest.clear();
        }
        heard
    }

    /// Trivy s'est arrêté : une dernière ligne peut ne pas être terminée.
    pub fn finish(&mut self) -> Vec<Heard> {
        self.read(b"\n")
    }
}

/// Un message peut suivre l'avancement sur la même ligne.
fn read_line(line: &str, heard: &mut Vec<Heard>) {
    let start = time_position(line);
    let received = last_received(&line[..start.unwrap_or(line.len())]);
    if let Some((received, _)) = received {
        heard.push(Heard::Received(received));
    }
    let message = match (start, received) {
        (Some(start), _) => &line[start..],
        (None, None) => line,
        (None, Some(_)) => return,
    };
    let message = message.replace('\t', " ");
    if !message.trim().is_empty() {
        heard.push(Heard::Message(message.trim_end().to_owned()));
    }
}

/// Où commence l'heure d'un message, par exemple « 2026-12-29T14:02:30Z ».
fn time_position(line: &str) -> Option<usize> {
    const SHAPE: &[u8] = b"0000-00-00T00:00:00";
    let has_shape = |bytes: &[u8]| {
        bytes.iter().zip(SHAPE).all(|(byte, shape)| match shape {
            b'0' => byte.is_ascii_digit(),
            other => byte == other,
        })
    };
    line.as_bytes().windows(SHAPE.len()).position(has_shape)
}

/// Le dernier avancement complet, et sa place dans le texte.
fn last_received(text: &str) -> Option<(Received, usize)> {
    text.rmatch_indices(SLASH).find_map(|(place, _)| {
        let (before, after) = (&text[..place], &text[place + SLASH.len()..]);
        // Sans la barre qui suit, le total est peut-être encore coupé.
        let total = size(&after[..after.find(" [")?])?;
        let (number, _) = before.rsplit_once(' ')?;
        let is_number = |char: char| char.is_ascii_digit() || char == '.';
        let start = number.trim_end_matches(is_number).len();
        let bytes = size(&before[start..])?;
        Some((Received { bytes, total }, start))
    })
}

/// Une taille écrite par Trivy, par exemple « 149.44 MiB ».
fn size(text: &str) -> Option<u64> {
    let (number, unit) = text.split_once(' ')?;
    let unit = match unit {
        "B" => 1_u32,
        "KiB" => 1 << 10,
        "MiB" => 1 << 20,
        "GiB" => 1 << 30,
        _ => return None,
    };
    let number: f64 = number.parse().ok()?;
    Some((number * f64::from(unit)) as u64)
}
