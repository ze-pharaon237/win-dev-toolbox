//! Ce qui reste de la page d'une ouverture à l'autre, et ce qu'il faut dire avant de fermer (RG-199,
//! RG-230 à RG-232, RG-236).

use eframe::egui::Context;

use super::status_bar::label_passwords::LabelPassword;
use crate::{
    core::calculation_settings::OnClose,
    tools::{Answer, ansible_vault::VaultTool},
};

/// Ce que la fermeture doit savoir de la page.
#[derive(Clone, Copy)]
pub struct Leftover {
    pub has_uncopied_change: bool,
    /// RG-231 : « Chiffré » contient un vault reconnu.
    pub can_be_kept: bool,
    /// RG-232 : « Chiffré » contient ma dernière modification.
    pub is_up_to_date: bool,
}

impl VaultTool {
    /// RG-230, RG-236 : la première fois que l'outil est affiché. Le vault est relu, avec ses mots de
    /// passe s'ils sont gardés.
    pub(in crate::tools::ansible_vault) fn bring_back_kept_page(&mut self) {
        if self.was_shown {
            return;
        }
        self.was_shown = true;
        if let Some(text) = self.kept.read() {
            self.encrypted.set(text);
            let passwords = self.kept.read_passwords().unwrap_or_default();
            self.password.set(passwords.single);
            // La lecture du vault les range par étiquette.
            for (name, password) in passwords.by_label {
                let mut row = LabelPassword {
                    name,
                    ..LabelPassword::default()
                };
                row.field.set(password);
                self.label_passwords.push(row);
            }
            self.must_read = true;
            // Lu à la fin de cette image, comme au retour dans l'outil.
            self.is_abandoned = true;
        }
    }

    pub(in crate::tools::ansible_vault) fn leftover(&self) -> Leftover {
        // Son contenu est ailleurs : la réponse a été préparée avant de partir.
        if let Some(away) = &self.away {
            return away.leftover;
        }
        Leftover {
            has_uncopied_change: self.has_uncopied_change(),
            can_be_kept: !self.must_read && !self.encrypted.is_blank(),
            is_up_to_date: self.is_up_to_date() && self.can_copy_encrypted(),
        }
    }

    /// RG-102 : la question n'est utile que s'il y a un vault à garder.
    pub(in crate::tools::ansible_vault) fn asks_to_keep(&self) -> bool {
        self.was_shown
            && self.kept.can_keep()
            && self.settings.on_close == OnClose::Ask
            && self.leftover().can_be_kept
    }

    /// RG-199, RG-232 : une modification sera perdue, quelle que soit la réponse.
    pub(in crate::tools::ansible_vault) fn loses_a_change(&self) -> bool {
        let leftover = self.leftover();
        let can_save = self.kept.can_keep()
            && self.settings.on_close != OnClose::Discard
            && leftover.can_be_kept
            && leftover.is_up_to_date;
        leftover.has_uncopied_change && !can_save
    }

    /// RG-161 : rend faux si un contenu à garder n'est pas enregistré.
    pub(in crate::tools::ansible_vault) fn keep_or_remove(
        &mut self,
        ctx: &Context,
        answer: Option<Answer>,
    ) -> bool {
        if let Some(answer) = answer.filter(|answer| answer.is_remembered) {
            // RG-103
            self.settings.on_close = if answer.keeps {
                OnClose::Keep
            } else {
                OnClose::Discard
            };
        }
        // RG-162 : jamais affiché, le contenu gardé reste, sauf avec « Ne pas conserver ».
        if !self.was_shown {
            return match self.settings.on_close {
                OnClose::Discard => self.kept.remove(),
                _ => self.apply_password_settings(),
            };
        }
        self.come_back_now(ctx);
        let keeps = match answer {
            Some(answer) => answer.keeps,
            None => self.settings.on_close == OnClose::Keep,
        };
        if !(keeps && self.kept.can_keep() && self.leftover().can_be_kept) {
            return self.kept.remove();
        }
        self.kept.write(self.encrypted.text()).is_ok() && self.keep_passwords()
    }

    /// RG-767 : le contenu est gardé à la fermeture, si je l'ai choisi. Une sauvegarde le garde dès maintenant.
    pub(in crate::tools::ansible_vault) fn keep_now(&mut self, ctx: &Context) -> bool {
        let is_wanted = self.was_shown && self.settings.on_close == OnClose::Keep;
        if !is_wanted || !self.kept.can_keep() || !self.leftover().can_be_kept {
            return true;
        }
        self.come_back_now(ctx);
        self.kept.write(self.encrypted.text()).is_ok() && self.keep_passwords()
    }

    /// RG-239 : met ce qui est déjà gardé en accord avec les réglages. Rend faux en cas d'échec.
    pub(in crate::tools::ansible_vault) fn apply_password_settings(&self) -> bool {
        let result = if self.settings.keep_password {
            self.kept.convert_passwords(self.settings.encrypt_password)
        } else {
            self.kept.remove_passwords()
        };
        result.is_ok()
    }

    fn keep_passwords(&self) -> bool {
        let passwords = self.passwords();
        let result = if self.settings.keep_password && !passwords.is_empty() {
            let is_encrypted = self.settings.encrypt_password;
            self.kept.write_passwords(passwords, is_encrypted)
        } else {
            self.kept.remove_passwords()
        };
        result.is_ok()
    }
}
