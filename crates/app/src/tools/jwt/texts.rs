//! Les textes de l'outil, dans les deux langues (RG-60), et ceux qui se calculent : dates et tailles.

use std::sync::LazyLock;

use chrono::{DateTime, Local};
use serde::Deserialize;

use super::domain::{
    dates::{DateValue, Gap, Unit, Validity, gap},
    key::KeySummary,
    page::Summary,
};
use crate::core::i18n::Language;

#[cfg(test)]
#[path = "texts_test.rs"]
mod texts_test;

const FRENCH_SOURCE: &str = include_str!("locales/fr.toml");
const ENGLISH_SOURCE: &str = include_str!("locales/en.toml");

static FRENCH: LazyLock<Texts> = LazyLock::new(|| built_in(FRENCH_SOURCE));
static ENGLISH: LazyLock<Texts> = LazyLock::new(|| built_in(ENGLISH_SOURCE));

/// RG-130 : au-delà, un ancien token montre sa date plutôt que son âge.
const DAY: i64 = 86_400;

pub const KILOBYTE: usize = 1024;
pub const MEGABYTE: usize = 1024 * KILOBYTE;

/// Un texte absent ou en trop dans un fichier est une erreur. `{mot}` est remplacé à l'affichage.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Texts {
    pub name: String,
    pub description: String,
    pub token: String,
    pub header: String,
    pub content: String,
    pub signature: String,
    pub copy: String,
    pub copy_bearer: String,
    pub original: String,
    pub dates: String,
    pub one_hour: String,
    pub one_day: String,
    pub already_expired: String,
    pub cut: String,
    pub paste: String,
    pub select_all: String,
    pub format: String,
    pub cancel: String,
    pub update: String,
    pub replace: String,
    pub clear: String,
    pub locked: String,
    pub unlocked: String,
    pub algorithm: String,
    pub other_algorithm: String,
    pub show_secret: String,
    pub hide_secret: String,
    pub show_key: String,
    pub hide_key: String,
    pub remove_key: String,
    pub private_key: String,
    pub public_key: String,
    pub key_size: String,
    pub secret_in: String,
    pub secret_text: String,
    pub secret_base64: String,
    pub sign: String,
    pub empty_page: String,
    pub signature_not_verified: String,
    pub signature_valid: String,
    pub signature_invalid: String,
    pub signature_stale: String,
    pub to_sign: String,
    pub to_sign_with_key: String,
    pub unsigned: String,
    pub impossible: String,
    pub out_of_date: String,
    pub current: String,
    pub expired: String,
    pub not_yet: String,
    pub no_expiry: String,
    pub date_format: String,
    pub date: String,
    pub milliseconds: String,
    pub invalid_date: String,
    pub now: String,
    pub future: String,
    pub past: String,
    pub second: String,
    pub minute: String,
    pub hour: String,
    pub day: String,
    pub year: String,
    pub years: String,
    pub computing: String,
    pub cancelled: String,
    pub crashed: String,
    pub part_count: String,
    pub header_not_base64: String,
    pub content_not_base64: String,
    pub signature_not_base64: String,
    pub header_not_text: String,
    pub unsupported_algorithm: String,
    pub missing_algorithm: String,
    pub critical: String,
    pub no_secret_needed: String,
    pub secret_not_base64: String,
    pub secret_is_key: String,
    pub secret_too_short: String,
    pub secret_outer_space: String,
    pub key_expected: String,
    pub key_unreadable: String,
    pub key_is_certificate: String,
    pub key_is_jwk: String,
    pub key_is_encrypted: String,
    pub key_of_other_type: String,
    pub key_of_wrong_type: String,
    pub key_too_large: String,
    pub key_too_small: String,
    pub key_weak: String,
    pub key_is_public: String,
    pub json_error: String,
    pub not_an_object: String,
    pub duplicate: String,
    pub not_json: String,
    pub binary: String,
    pub encrypted: String,
    pub too_long: String,
    pub large: String,
    pub bytes: String,
    pub kilobytes: String,
    pub megabytes: String,
    pub decimal_mark: String,
    pub old_tokens: String,
    pub old_tokens_help: String,
    pub delete: String,
    pub new_page: String,
    pub hide_pages: String,
    pub show_pages: String,
    pub page_name: String,
    pub page_copy: String,
    pub rename: String,
    pub duplicate_page: String,
    pub pin: String,
    pub unpin: String,
    pub blank_page: String,
    pub short_current: String,
    pub short_expired: String,
    pub short_not_yet: String,
    pub short_no_expiry: String,
    pub opening: String,
    pub dismiss: String,
    pub restored: String,
    pub set_aside: String,
    pub not_saved: String,
    pub secrets_lost: String,
    pub delete_pinned_title: String,
    pub delete_pinned: String,
    pub disable_history_title: String,
    pub disable_history: String,
    pub disable_and_delete: String,
    pub history: String,
    pub history_help: String,
    pub enabled: String,
    pub disabled: String,
    pub on_close: String,
    pub on_close_help: String,
    pub ask: String,
    pub keep: String,
    pub discard: String,
    pub keep_secrets: String,
    pub keep_secrets_help: String,
    pub yes: String,
    pub no: String,
    pub update_delay: String,
    pub update_delay_help: String,
    pub no_delay: String,
    pub millisecond: String,
    pub max_text: String,
    pub max_text_help: String,
    pub no_limit: String,
    pub old_date_format: String,
}

impl Texts {
    pub fn of(language: Language) -> &'static Self {
        match language {
            Language::French => &FRENCH,
            Language::English => &ENGLISH,
        }
    }

    /// RG-73, RG-128 : le texte d'une bulle.
    pub fn date_value(&self, value: DateValue, now: i64) -> String {
        match value {
            DateValue::At(at) => {
                let text = self.date.replace("{date}", &self.local_date(at));
                text.replace("{gap}", &self.gap(gap(now, at)))
            }
            DateValue::Milliseconds(at) => {
                self.milliseconds.replace("{date}", &self.local_date(at))
            }
            DateValue::Invalid => self.invalid_date.clone(),
        }
    }

    /// RG-74
    pub fn validity(&self, validity: Validity, now: i64) -> String {
        let (text, at) = match validity {
            Validity::Current { until } => (&self.current, until),
            Validity::Expired { since } => (&self.expired, since),
            Validity::NotYet { from } => (&self.not_yet, from),
            Validity::NoExpiry => return self.no_expiry.clone(),
        };
        text.replace("{gap}", &self.gap(gap(now, at)))
    }

    /// RG-86 : « Clé privée RSA, 2048 bits ».
    pub fn key_summary(&self, summary: KeySummary) -> String {
        let text = if summary.is_private {
            &self.private_key
        } else {
            &self.public_key
        };
        let key = text.replace("{type}", summary.key_type.name());
        match summary.bits {
            Some(bits) => {
                let text = self.key_size.replace("{key}", &key);
                text.replace("{bits}", &bits.to_string())
            }
            None => key,
        }
    }

    /// RG-117 : sous le nom d'une page, son algorithme et son état dans le temps.
    pub fn page_details(&self, summary: &Summary, now: i64) -> String {
        if !summary.has_text {
            return self.blank_page.clone();
        }
        let algorithm = summary.algorithm.as_ref().unwrap_or(&self.other_algorithm);
        let state = match summary.validity(now) {
            Some(Validity::Current { .. }) => &self.short_current,
            Some(Validity::Expired { .. }) => &self.short_expired,
            Some(Validity::NotYet { .. }) => &self.short_not_yet,
            Some(Validity::NoExpiry) => &self.short_no_expiry,
            None => return algorithm.clone(),
        };
        format!("{algorithm} · {state}")
    }

    /// RG-116 : le numéro d'un nom donné par l'outil, dans cette langue.
    pub fn page_number(&self, name: &str) -> Option<u32> {
        let (start, end) = self.page_name.split_once("{number}")?;
        name.strip_prefix(start)?.strip_suffix(end)?.parse().ok()
    }

    /// RG-130 : l'âge d'un ancien token, ou sa date au bout d'un jour.
    pub fn replaced_at(&self, at: i64, now: i64) -> String {
        // L'horloge a pu reculer : jamais « dans 5 min ».
        let at = at.min(now);
        if now - at < DAY {
            return self.gap(gap(now, at));
        }
        self.local_time(at, &self.old_date_format)
    }

    /// RG-129
    pub fn delay(&self, milliseconds: u32) -> String {
        match milliseconds {
            0 => self.no_delay.clone(),
            _ if milliseconds.is_multiple_of(1000) => {
                format!("{} {}", milliseconds / 1000, self.second)
            }
            _ => format!("{milliseconds} {}", self.millisecond),
        }
    }

    fn local_date(&self, at: i64) -> String {
        self.local_time(at, &self.date_format)
    }

    fn local_time(&self, at: i64, format: &str) -> String {
        match DateTime::from_timestamp(at, 0) {
            Some(date) => date.with_timezone(&Local).format(format).to_string(),
            None => self.invalid_date.clone(),
        }
    }

    fn gap(&self, gap: Gap) -> String {
        if gap.count == 0 {
            return self.now.clone();
        }
        let unit = match gap.unit {
            Unit::Second => &self.second,
            Unit::Minute => &self.minute,
            Unit::Hour => &self.hour,
            Unit::Day => &self.day,
            Unit::Year if gap.count == 1 => &self.year,
            Unit::Year => &self.years,
        };
        let text = if gap.is_future {
            &self.future
        } else {
            &self.past
        };
        text.replace("{count}", &gap.count.to_string())
            .replace("{unit}", unit)
    }

    /// Une décimale au plus, et seulement pour les Mo.
    pub fn size(&self, bytes: usize) -> String {
        if bytes < KILOBYTE {
            return format!("{bytes} {}", self.bytes);
        }
        if bytes < MEGABYTE {
            return format!("{} {}", bytes / KILOBYTE, self.kilobytes);
        }
        let tenths = bytes / (MEGABYTE / 10);
        let mut number = (tenths / 10).to_string();
        if !tenths.is_multiple_of(10) {
            number += &format!("{}{}", self.decimal_mark, tenths % 10);
        }
        format!("{number} {}", self.megabytes)
    }
}

fn parse(source: &str) -> Result<Texts, toml::de::Error> {
    toml::from_str(source)
}

/// Le fichier fait partie de l'exe et les tests le vérifient : une erreur ici est un bug.
fn built_in(source: &str) -> Texts {
    parse(source).expect("built-in locale file is valid")
}
