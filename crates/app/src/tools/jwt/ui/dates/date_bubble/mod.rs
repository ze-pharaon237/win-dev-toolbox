//! La date lisible au bout d'une ligne du JSON (RG-73), et le problème d'une date non valable (RG-128).

use crate::{
    tools::jwt::domain::token::dates::{DateMark, DateValue},
    ui::components::text_field::Bubble,
};

#[cfg(test)]
#[path = "date_bubble_test.rs"]
mod date_bubble_test;

/// Une bulle par ligne qui a une date. Pendant la frappe, une date qui n'est plus sur sa ligne n'en a
/// pas, jusqu'à la lecture suivante.
pub fn bubbles(
    text: &str,
    dates: &[DateMark],
    describe_date: &dyn Fn(DateValue) -> String,
) -> Vec<Bubble> {
    let last = dates.iter().map(|mark| mark.line).max().unwrap_or(0);
    let mut start = 0;
    text.split('\n')
        .take(last)
        .enumerate()
        .filter_map(move |(index, line)| {
            let line_start = start;
            let line_end = start + line.trim_end_matches('\r').len();
            start += line.len() + 1;
            let here: Vec<_> = dates
                .iter()
                .filter(|mark| mark.line == index + 1 && line.contains(&mark.written))
                .collect();
            let describe = |are_valid: bool| {
                let texts: Vec<_> = here
                    .iter()
                    .filter(|mark| matches!(mark.value, DateValue::At(_)) == are_valid)
                    .map(|mark| {
                        let date = describe_date(mark.value);
                        // Sur une même ligne, le nom dit de quelle date il s'agit.
                        if here.len() > 1 {
                            format!("{} : {date}", mark.name)
                        } else {
                            date
                        }
                    })
                    .collect();
                (!texts.is_empty()).then(|| texts.join(" · "))
            };
            (!here.is_empty()).then(|| Bubble {
                text: describe(true),
                problem: describe(false),
                line_start,
                line_end,
            })
        })
        .collect()
}
