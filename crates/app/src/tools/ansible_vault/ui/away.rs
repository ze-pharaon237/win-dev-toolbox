//! Quitter l'outil et y revenir : un gros contenu passe par le cache chiffré (F-48, RG-210 à RG-213).

use std::sync::Arc;

use eframe::egui::Context;

use super::{
    clear_block, clear_yaml, encrypted_block, form_rows, keeping::Leftover, vault_id_field,
};
use crate::{
    tools::ansible_vault::{
        VaultTool,
        domain::{
            page_cache::{AwayPage, CACHE_THRESHOLD},
            page_content::PageContent,
        },
    },
    ui::components::text_field::TextField,
};

/// L'outil n'est pas affiché, et son contenu est peut-être sur le disque.
pub struct Away {
    pub page: Arc<AwayPage>,
    /// RG-199 : préparé avant de partir, pour répondre sans relire le cache.
    pub leftover: Leftover,
    /// RG-143 : mon choix avec le cadenas de « Chiffré », puis de « Clair ».
    locks: [Option<bool>; 2],
    /// Le retour est déjà demandé.
    is_returning: bool,
}

impl VaultTool {
    /// RG-210 : la taille de ce qui est dans « Chiffré » et dans « Clair ».
    fn content_size(&self) -> usize {
        let clear = match &self.list {
            Some(list) => list.clear_size(),
            None => self.clear.text().len(),
        };
        self.encrypted.text().len() + clear
    }

    /// RG-210 : en dessous de la limite, rien ne bouge.
    pub(in crate::tools::ansible_vault) fn go_away(&mut self, ctx: &Context) {
        if self.away.is_none() {
            if self.content_size() <= CACHE_THRESHOLD {
                return;
            }
            let leftover = self.leftover();
            let locks = [self.encrypted.lock(), self.clear.lock()];
            let content = self.take_content(ctx);
            self.away = Some(Away {
                page: Arc::new(AwayPage::new(content)),
                leftover,
                locks,
                is_returning: false,
            });
        }
        // Reparti avant la fin d'un retour : le contenu retourne dans le cache.
        if let Some(away) = &mut self.away {
            away.is_returning = false;
            let (page, cache) = (Arc::clone(&away.page), Arc::clone(&self.cache));
            self.worker.queue(move || page.store(&cache));
        }
    }

    /// Rend faux tant que le contenu n'est pas revenu.
    pub(in crate::tools::ansible_vault) fn come_back(&mut self, ctx: &Context) -> bool {
        let Some(away) = &mut self.away else {
            return true;
        };
        if !away.is_returning {
            away.is_returning = true;
            let (page, cache) = (Arc::clone(&away.page), Arc::clone(&self.cache));
            let ctx = ctx.clone();
            self.worker.queue(move || {
                page.restore(&cache);
                ctx.request_repaint();
            });
        }
        let Some(content) = away.page.take() else {
            return false;
        };
        let locks = away.locks;
        self.away = None;
        match content {
            Some(content) => self.put_content(content, locks),
            None => {
                self.erase(ctx);
                self.is_cache_lost = true;
            }
        }
        true
    }

    /// À la fermeture, une fois le thread arrêté : le contenu revient tout de suite.
    pub(super) fn come_back_now(&mut self, ctx: &Context) {
        if let Some(away) = &mut self.away {
            away.is_returning = true;
            away.page.restore(&self.cache);
            self.come_back(ctx);
        }
    }

    /// L'historique d'annulation part aussi : il contient les mêmes textes.
    fn take_content(&mut self, ctx: &Context) -> PageContent {
        let take = |field: &mut TextField, id| {
            let text = field.text().to_owned();
            field.erase(ctx, id);
            text
        };
        self.clear_yaml.erase(ctx, clear_yaml::id());
        PageContent {
            encrypted: take(&mut self.encrypted, encrypted_block::id()),
            clear: take(&mut self.clear, clear_block::id()),
            label: take(&mut self.label, vault_id_field::id()),
            name: take(&mut self.name, form_rows::name_id()),
            known: std::mem::take(&mut self.known),
            saved: self.saved.take(),
            list: self.list.take(),
        }
    }

    fn put_content(&mut self, content: PageContent, locks: [Option<bool>; 2]) {
        self.encrypted.set(content.encrypted);
        self.clear.set(content.clear);
        self.label.set(content.label);
        self.name.set(content.name);
        self.encrypted.set_lock(locks[0]);
        self.clear.set_lock(locks[1]);
        self.known = content.known;
        self.saved = content.saved;
        self.list = content.list;
        self.write_clear_yaml();
    }
}
