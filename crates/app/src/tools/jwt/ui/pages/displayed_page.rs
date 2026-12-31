//! La page affichée : la prendre à la session, l'enregistrer et la rendre (RG-122, RG-132, RG-133).

use std::time::{Duration, Instant};

use eframe::egui::{Context, Ui};

use crate::{
    core::calculation_settings::OnClose,
    tools::jwt::{
        JwtTool, Source, Wishes,
        domain::{
            analysis::{ContentKind, Report},
            pages::{
                old_tokens::{OldTokens, is_same_token},
                page::{Draft, Edits, Locks, Page, Summary},
                page_list::PageId,
            },
            signing::{
                algorithm::{Algorithm, Named},
                secret::{Encoding, Secret},
            },
        },
        texts::Texts,
        ui::{
            actions::Need,
            blocks::{content_block, header_block, signature_block, token_block},
        },
    },
    ui::components::text_field::TextField,
};

/// RG-133 : deux secondes au plus après un changement, écriture comprise.
const SAVE_DELAY: Duration = Duration::from_millis(1500);
/// RG-07 : le temps laissé au disque avant d'afficher « Ouverture… ».
const PATIENCE: Duration = Duration::from_millis(40);

/// Ce qui change quand la page change. Le comparer dit s'il faut enregistrer, sans relire les textes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fingerprint {
    revisions: [u64; 6],
    locks: Locks,
    encoding: Encoding,
    algorithm: Named,
    source: Source,
    is_base_signed_here: bool,
    has_placeholder: bool,
}

impl JwtTool {
    fn fingerprint(&self) -> Fingerprint {
        let [token, header, content, secret, key] = [
            &self.token,
            &self.header,
            &self.content,
            &self.secret,
            &self.key,
        ]
        .map(TextField::revision);
        Fingerprint {
            revisions: [token, header, content, secret, key, self.old_revision],
            locks: self.locks(),
            encoding: self.encoding,
            algorithm: self.algorithm,
            source: self.source,
            is_base_signed_here: self.is_base_signed_here,
            has_placeholder: self.content.is_placeholder(),
        }
    }

    fn locks(&self) -> Locks {
        Locks {
            token: self.token.lock(),
            header: self.header.lock(),
            content: self.content.lock(),
        }
    }

    pub(in crate::tools::jwt) fn is_dirty(&self) -> bool {
        self.saved != Some(self.fingerprint())
    }

    /// Ce qui est affiché n'est pas un changement de ma part : rien à enregistrer.
    pub(in crate::tools::jwt) fn mark_as_saved(&mut self) {
        self.saved = Some(self.fingerprint());
        self.save_at = None;
    }

    pub(in crate::tools::jwt) fn keeps_all(&self) -> bool {
        self.settings.on_close == OnClose::Keep
    }

    /// Ouvre la page à afficher. Rend faux tant que le disque n'a pas répondu.
    pub(in crate::tools::jwt) fn prepare_page(&mut self, ui: &Ui, texts: &Texts) -> bool {
        // Une page illisible laisse la place à sa voisine, d'où plusieurs essais.
        for _ in 0..3 {
            if !self.session.is_open() {
                let keeps_all = self.keeps_all();
                self.session.open(&mut self.worker, keeps_all);
                self.session.wait_for_page(PATIENCE);
                if !self.session.is_open() {
                    return false;
                }
            }
            if self.session.list.is_empty() {
                self.add_page(texts);
            }
            let current = self.session.list.current;
            if self.opened == Some(current) {
                return true;
            }
            self.close_page(ui.ctx());
            self.session.request_page(&mut self.worker);
            self.session.wait_for_page(PATIENCE);
            if let Some(loaded) = self.session.take_page() {
                self.show_page(ui, current, loaded.page);
                if loaded.is_unsaved {
                    self.saved = None;
                }
                return true;
            }
        }
        false
    }

    /// RG-116 : « Token 1 », puis « Token 2 ».
    pub(super) fn add_page(&mut self, texts: &Texts) {
        let number = self
            .session
            .list
            .next_number(|name| texts.page_number(name));
        let name = texts.page_name.replace("{number}", &number.to_string());
        self.session.list.current = self.session.add(Page::new(name), None);
    }

    /// RG-122 : chaque champ revient tel quel. Le calcul est toujours refait.
    fn show_page(&mut self, ui: &Ui, id: PageId, mut page: Page) {
        if page.secret.is_none() {
            page.draft.survive_without_secret();
        }
        let is_blank = page.draft.is_blank();
        let Secret {
            text,
            encoding,
            key,
        } = page.secret.unwrap_or_default();
        self.opened = Some(id);
        self.show_draft(page.draft);
        self.token.set_lock(page.locks.token);
        self.header.set_lock(page.locks.header);
        self.content.set_lock(page.locks.content);
        if page.has_placeholder {
            self.content.mark_as_placeholder();
        }
        self.secret.set(text);
        self.key.set(key);
        self.encoding = encoding;
        self.old_tokens = page.old_tokens;
        let algorithm = page.algorithm.as_deref().and_then(Algorithm::named);
        self.algorithm = Named::Known(algorithm.unwrap_or_default());
        self.wishes = self.stash.remove(&id).unwrap_or_default();
        // RG-90 : dans une page vide, l'algorithme choisi attend le JSON.
        if is_blank && self.wishes.algorithm.is_none() {
            self.wishes.algorithm = algorithm.filter(|chosen| *chosen != Algorithm::default());
        }
        self.mark_as_saved();
        if !is_blank || self.has_secret() {
            self.is_reloading = true;
            self.follow_typing(ui, Need::Now);
        }
    }

    /// Affiche un token et ses modifications, sans toucher à la clé.
    pub(in crate::tools::jwt::ui) fn show_draft(&mut self, draft: Draft) {
        self.token.set(draft.token);
        self.original = draft.original;
        self.wishes = Wishes::default();
        // Pas encore calculé ne veut pas dire « pas à jour ».
        self.report = Report {
            up_to_date: true,
            ..Report::default()
        };
        if let Some(edits) = draft.edits {
            self.source = Source::Json;
            self.base = edits.base;
            self.is_base_signed_here = edits.is_base_signed_here;
            self.header.set(edits.header);
            self.content.set(edits.content);
            self.kind = edits.kind;
        } else {
            self.source = Source::Token;
            self.base = String::new();
            self.is_base_signed_here = false;
        }
    }

    /// Le token affiché avec ses modifications. `token` : son texte.
    fn draft(&self, token: String) -> Draft {
        Draft {
            token,
            original: self.original.clone(),
            edits: (self.source == Source::Json).then(|| Edits {
                base: self.base.clone(),
                is_base_signed_here: self.is_base_signed_here,
                header: self.header.text().to_owned(),
                content: self.content.text().to_owned(),
                kind: self.kind,
            }),
        }
    }

    /// RG-118, RG-130 : le token affiché rejoint les anciens. `replacement` va prendre sa place.
    pub(in crate::tools::jwt::ui) fn archive(
        &mut self,
        token: String,
        replacement: &str,
        now: i64,
    ) {
        let draft = self.draft(token);
        // Quelques lettres sans point ne sont pas un token à garder.
        let is_token = draft.token.contains('.');
        if self.settings.has_history && is_token && !is_same_token(&draft, replacement) {
            self.old_tokens.push(draft, now);
            self.old_revision += 1;
        }
    }

    /// Le secret et la clé, tels qu'ils sont saisis (RG-112).
    pub(in crate::tools::jwt::ui) fn typed_secret(&self) -> Secret {
        Secret {
            text: self.secret.text().to_owned(),
            encoding: self.encoding,
            key: self.key.text().to_owned(),
        }
    }

    /// Même s'il ne sert pas à l'algorithme affiché, il serait perdu (RG-140).
    pub(in crate::tools::jwt) fn has_secret(&self) -> bool {
        !self.secret.text().is_empty() || !self.key.text().is_empty()
    }

    /// RG-117
    pub(in crate::tools::jwt) fn summary(&self) -> Summary {
        let has_old_tokens = !self.old_tokens.is_empty();
        let has_text = !self.is_empty() || self.has_secret() || has_old_tokens;
        let (algorithm, period) = if self.is_waiting() || self.interruption.is_some() {
            // Le calcul n'a pas encore parlé : le dernier état connu reste.
            let known = self.opened.and_then(|id| self.session.list.get(id));
            known.map_or((None, None), |entry| {
                (entry.summary.algorithm.clone(), entry.summary.period)
            })
        } else {
            (self.algorithm_name(), self.period())
        };
        Summary {
            has_text,
            has_old_tokens,
            algorithm,
            period,
        }
    }

    fn algorithm_name(&self) -> Option<String> {
        match self.algorithm {
            Named::Known(algorithm) => Some(algorithm.name().to_owned()),
            Named::Unsupported | Named::Missing => None,
        }
    }

    /// RG-133 : enregistre la page, et réessaie celles qui ont échoué (RG-135).
    pub(in crate::tools::jwt) fn save_page(&mut self) {
        let Some(id) = self.opened else {
            return;
        };
        let page = Page {
            // Le nom et l'épingle sont dans la liste.
            summary: self.summary(),
            draft: self.draft(self.token.text().to_owned()),
            algorithm: self.algorithm_name(),
            locks: self.locks(),
            has_placeholder: self.content.is_placeholder(),
            secret: Some(self.typed_secret()),
            old_tokens: self.old_tokens.clone(),
            ..Page::default()
        };
        let (keeps_secrets, keeps_all) = (self.settings.keep_secrets, self.keeps_all());
        self.session
            .save(&mut self.worker, id, page, keeps_secrets, keeps_all);
        self.session
            .save_held(&mut self.worker, keeps_secrets, keeps_all);
        self.mark_as_saved();
    }

    /// RG-133 : enregistre quand le délai est passé. Appelé même si la fenêtre est réduite.
    pub(in crate::tools::jwt) fn save_in_time(&mut self, ctx: &Context) {
        if self.opened.is_none() || !self.session.has_files() || !self.is_dirty() {
            return;
        }
        let now = Instant::now();
        let at = *self.save_at.get_or_insert(now + SAVE_DELAY);
        if now >= at {
            self.save_page();
        } else {
            ctx.request_repaint_after(at - now);
        }
    }

    /// RG-132 : enregistre la page et la retire de la mémoire. RG-147 : son calcul est abandonné, et
    /// refait à la prochaine ouverture.
    pub(in crate::tools::jwt) fn close_page(&mut self, ctx: &Context) {
        if let Some(id) = self.opened {
            self.worker.cancel();
            if self.is_dirty() || !self.session.has_files() {
                self.save_page();
            }
            if self.wishes != Wishes::default() {
                self.stash.insert(id, std::mem::take(&mut self.wishes));
            }
        }
        self.empty_page(ctx);
        self.opened = None;
    }

    /// RG-98 : vide tous les champs, historique d'annulation compris.
    pub(in crate::tools::jwt) fn empty_page(&mut self, ctx: &Context) {
        self.worker.cancel();
        self.token.erase(ctx, token_block::id());
        self.header.erase(ctx, header_block::id());
        self.content.erase(ctx, content_block::id());
        self.secret.erase(ctx, signature_block::secret_id());
        self.key.erase(ctx, signature_block::key_id());
        self.encoding = Encoding::default();
        self.is_secret_shown = false;
        self.kind = ContentKind::default();
        self.algorithm = Named::Known(Algorithm::default());
        self.report = Report::default();
        self.source = Source::Token;
        self.original = None;
        self.base = String::new();
        self.is_base_signed_here = false;
        self.old_tokens = OldTokens::default();
        self.old_revision += 1;
        self.wishes = Wishes::default();
        self.due = None;
        self.copy = None;
        self.interruption = None;
        self.is_reloading = false;
        self.save_at = None;
    }
}
