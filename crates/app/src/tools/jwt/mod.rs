//! L'outil JWT (docs/cadrage/02-jwt.md) : lire, modifier, signer et vérifier un token.
//! La logique est dans `domain/`, sans egui (RG-19), et l'affichage dans `ui/`.

use std::{
    collections::HashMap,
    path::Path,
    sync::Arc,
    time::{Duration, Instant},
};

use chrono::{DateTime, Utc};
use eframe::egui::{Context, Id, Key, Modifiers, Ui};

use super::{Answer, Closing, InvalidSettings, Tool};
use crate::{
    core::{
        calculation_settings::OnClose,
        gap,
        i18n::{ColorTexts, Language},
        kept_data::{self, KeptData},
        kept_files::KeptFiles,
        logger::{Event, Logger},
        themes::ColorGroup,
        tool_settings::ToolSettings,
        worker::Worker,
    },
    ui::components::text_field::TextField,
};
use {
    domain::{
        analysis::{self, ContentKind, Report},
        pages::{
            old_tokens::OldTokens,
            page_files::PortablePages,
            page_list::PageId,
            session::{Calculator, News, Session},
        },
        settings::JwtSettings,
        signing::{
            algorithm::{Algorithm, Named},
            secret::Encoding,
        },
        token::dates::{self, DateValue, Lifetime, Period, Validity},
    },
    texts::Texts,
    ui::{
        actions::{Action, Copy, Need},
        confirmation::Confirmation,
        page::Splitters,
        pages::{displayed_page::Fingerprint, page_row::Renaming},
    },
};

mod domain;
mod texts;
pub mod themes;
mod ui;

#[cfg(test)]
#[path = "tests/jwt_test.rs"]
mod jwt_test;

/// Son nom dans le journal et dans `settings.toml`.
const NAME: &str = "jwt";
/// RG-146 : avant ce délai, un calcul ne se voit pas. RG-43 : ni ne se note au journal.
const SLOW: Duration = Duration::from_secs(1);
/// La fenêtre se réveille juste après la seconde, jamais juste avant.
const MARGIN: Duration = Duration::from_millis(20);

type Clock = Box<dyn Fn() -> DateTime<Utc>>;

/// Le dernier élément modifié : les autres le suivent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Source {
    Token,
    Json,
}

/// RG-146, RG-148 : pourquoi le dernier calcul n'a pas de résultat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Interruption {
    Cancelled,
    Crashed,
}

/// Les champs de la page affichée, puis ce qui vaut pour tout l'outil.
pub struct JwtTool {
    worker: Calculator,
    logger: Arc<Logger>,
    clock: Clock,
    token: TextField,
    header: TextField,
    content: TextField,
    secret: TextField,
    /// RG-84, RG-112 : la clé PEM, à part du secret.
    key: TextField,
    encoding: Encoding,
    /// RG-86 : masqué tant que je ne demande pas à le voir.
    is_secret_shown: bool,
    kind: ContentKind,
    /// Ce qu'annonce l'en-tête, au dernier état lisible (RG-90).
    algorithm: Named,
    /// Le résultat du dernier calcul terminé.
    report: Report,
    source: Source,
    /// RG-104 : le token collé, tel quel.
    original: Option<String>,
    /// Le dernier token dont la signature est bien la sienne : le JSON modifié en vient. Vide pour
    /// un token généré.
    base: String,
    is_base_signed_here: bool,
    /// Demandes à faire par le prochain calcul, gardées jusqu'à son résultat.
    wishes: Wishes,
    /// RG-129 : l'heure du prochain calcul, si une saisie vient d'avoir lieu.
    due: Option<f64>,
    /// RG-129 : une copie demandée avant que le token soit à jour.
    copy: Option<Copy>,
    /// Le champ qui avait le clavier à l'image précédente.
    focused: Option<Id>,
    interruption: Option<Interruption>,
    /// RG-118, RG-130 : les anciens tokens de la page, et le nombre de fois où la liste a changé.
    old_tokens: OldTokens,
    old_revision: u64,
    /// RG-132 : la page qui est en mémoire. `None` quand l'outil n'est pas affiché.
    opened: Option<PageId>,
    /// La page telle qu'elle est enregistrée. `None` si elle ne l'est pas encore.
    saved: Option<Fingerprint>,
    /// RG-133 : l'heure du prochain enregistrement.
    save_at: Option<Instant>,
    /// La page vient d'être rouverte : son calcul la remplit, sans rien changer à enregistrer.
    is_reloading: bool,
    /// RG-147 : ce que le calcul abandonné devait encore faire, par page.
    stash: HashMap<PageId, Wishes>,
    session: Session,
    /// Ce que le journal sait déjà de la session.
    logged: News,
    /// RG-162 : l'outil a été affiché depuis le lancement.
    was_shown: bool,
    renaming: Option<Renaming>,
    confirmation: Option<Confirmation>,
    settings: ToolSettings<JwtSettings>,
    splitters: Splitters,
    /// RG-166 : ce qu'il faut au bloc « Signature » avec un secret sur une ligne.
    signature_height: Option<f32>,
    /// RG-502 : ce qu'il faut au bloc « Token » pour son texte et ses messages.
    token_height: Option<f32>,
    /// RG-544
    is_token_enlarged: bool,
}

/// Ce que le prochain calcul doit faire en plus de suivre le texte.
#[derive(Default, PartialEq)]
struct Wishes {
    /// RG-113, RG-114
    format_header: bool,
    format_content: bool,
    /// RG-90. Dans une page vide, il attend le JSON.
    algorithm: Option<Algorithm>,
    /// RG-126
    lifetime: Option<(Lifetime, i64)>,
    /// RG-107
    signs: bool,
    /// RG-110
    creates_content: bool,
}

impl JwtTool {
    /// `root` est le dossier de l'appli, s'il est modifiable (RG-41).
    pub fn new(logger: Arc<Logger>, root: Option<&Path>) -> Self {
        let worker = Worker::new(analysis::run);
        Self::with(logger, root, worker, Box::new(Utc::now))
    }

    fn with(logger: Arc<Logger>, root: Option<&Path>, worker: Calculator, clock: Clock) -> Self {
        let settings = ToolSettings::<JwtSettings>::default();
        Self {
            worker,
            logger,
            clock,
            token: TextField::default(),
            header: TextField::default(),
            content: TextField::default(),
            secret: TextField::default(),
            key: TextField::default(),
            encoding: Encoding::default(),
            is_secret_shown: false,
            kind: ContentKind::default(),
            algorithm: Named::Known(Algorithm::default()),
            report: Report::default(),
            source: Source::Token,
            original: None,
            base: String::new(),
            is_base_signed_here: false,
            wishes: Wishes::default(),
            due: None,
            copy: None,
            focused: None,
            interruption: None,
            old_tokens: OldTokens::default(),
            old_revision: 0,
            opened: None,
            saved: None,
            save_at: None,
            is_reloading: false,
            stash: HashMap::new(),
            session: Session::new(root),
            logged: News::default(),
            was_shown: false,
            renaming: None,
            confirmation: None,
            signature_height: None,
            token_height: None,
            is_token_enlarged: false,
            splitters: Splitters::new(&settings.sizes),
            settings,
        }
    }

    /// Les champs de la page affichée.
    fn fields(&self) -> [&TextField; 5] {
        [
            &self.token,
            &self.header,
            &self.content,
            &self.secret,
            &self.key,
        ]
    }

    fn fields_mut(&mut self) -> [&mut TextField; 5] {
        [
            &mut self.token,
            &mut self.header,
            &mut self.content,
            &mut self.secret,
            &mut self.key,
        ]
    }

    /// Le secret n'est pas compté : seul, il n'a rien à signer.
    fn is_empty(&self) -> bool {
        self.token.is_blank() && self.header.is_blank() && self.content.is_blank()
    }

    /// Faux tant que les états affichés ne correspondent pas à ce qui est à l'écran.
    fn is_known(&self) -> bool {
        self.interruption.is_none() && !self.is_slow()
    }

    fn validity(&self, now: i64) -> Option<Validity> {
        self.period().map(|period| period.validity(now))
    }

    fn period(&self) -> Option<Period> {
        let content = &self.report.content;
        let has_claims =
            self.kind == ContentKind::Json && content.error.is_none() && !self.content.is_blank();
        (has_claims && self.is_known())
            .then(|| dates::period(&content.dates))
            .flatten()
    }

    /// RG-43 : les échecs du disque, sans nom ni texte.
    fn log_news(&mut self) {
        let news = self.session.news;
        if news.is_failing && !self.logged.is_failing {
            self.logger.write(Event::ContentNotSaved { tool: NAME });
        }
        if news.set_aside > self.logged.set_aside {
            self.logger.write(Event::ContentSetAside { tool: NAME });
        }
        self.logged = news;
    }

    /// RG-75, RG-146 : la prochaine image utile. Rien n'est demandé si rien ne change.
    fn plan_next_image(&self, ui: &Ui, now: DateTime<Utc>) {
        if ui.input(|input| input.viewport().minimized == Some(true)) {
            return;
        }
        if let Some(waiting) = self.worker.waiting_for()
            && waiting < SLOW
        {
            ui.ctx().request_repaint_after(SLOW - waiting + MARGIN);
        }
        let seconds = now.timestamp();
        let changes = self.report.content.dates.iter().filter_map(|mark| {
            let DateValue::At(at) = mark.value else {
                return None;
            };
            u64::try_from(gap::gap(seconds, at).changes_in).ok()
        });
        // RG-117 : l'état des autres pages change aussi avec le temps.
        let entries = self.session.list.iter().filter_map(|entry| {
            let period = entry.summary.period?;
            u64::try_from(period.changes_in(seconds)?).ok()
        });
        let entries = entries.filter(|_| self.settings.has_history && self.settings.is_panel_open);
        if let Some(next) = changes.chain(entries).min() {
            let since_second = Duration::from_nanos(now.timestamp_subsec_nanos().into());
            let delay = Duration::from_secs(next).saturating_sub(since_second);
            ui.ctx().request_repaint_after(delay + MARGIN);
        }
    }
}

impl Tool for JwtTool {
    fn icon(&self) -> &'static str {
        egui_phosphor::regular::KEY
    }

    fn name(&self, language: Language) -> &str {
        &Texts::of(language).name
    }

    fn description(&self, language: Language) -> &str {
        &Texts::of(language).description
    }

    fn ui(&mut self, ui: &mut Ui, language: Language) {
        let texts = Texts::of(language);
        self.was_shown = true;
        if self.opened.is_none() {
            let ctx = ui.ctx().clone();
            self.session.wake_with(move || ctx.request_repaint());
        }
        self.session.poll();
        let is_ready = self.prepare_page(ui, texts);
        self.follow_worker(ui);
        let now = (self.clock)();
        let mut actions = Vec::new();
        // RG-114
        let shortcut = Modifiers::CTRL | Modifiers::SHIFT;
        if ui.input_mut(|input| input.consume_key(shortcut, Key::F)) {
            actions.push(Action::Format);
        }
        let seconds = now.timestamp();
        let mut page_actions = Vec::new();
        self.show(
            ui,
            texts,
            seconds,
            is_ready,
            &mut actions,
            &mut page_actions,
        );
        self.show_confirmation(ui, texts);
        if is_ready && self.opened.is_some() {
            let mut need = Need::Nothing;
            for action in actions {
                need = need.max(self.act(ui, action, seconds));
            }
            self.follow_typing(ui, need);
            let summary = self.summary();
            if let Some(entry) = self.opened.and_then(|id| self.session.list.get_mut(id)) {
                entry.summary = summary;
            }
        }
        for action in page_actions {
            self.act_on_pages(ui.ctx(), action, texts);
        }
        self.keep_sizes(ui);
        self.save_in_time(ui.ctx());
        self.log_news();
        self.plan_next_image(ui, now);
    }

    /// RG-133 : l'enregistrement a lieu à temps, même fenêtre réduite.
    fn tick(&mut self, ctx: &Context) {
        self.save_in_time(ctx);
    }

    /// RG-132, RG-147 : la page est enregistrée puis retirée de la mémoire, et son calcul abandonné.
    fn hidden(&mut self, _ctx: &Context) {
        self.close_page();
        self.renaming = None;
        self.confirmation = None;
    }

    fn kept_data(&self, language: Language) -> Vec<KeptData> {
        let bytes = self.fields().map(TextField::undo_memory);
        vec![kept_data::undo_history(language, bytes.into_iter().sum())]
    }

    fn forget(&mut self, key: &'static str) {
        if key == kept_data::UNDO_HISTORY {
            self.fields_mut()
                .into_iter()
                .for_each(TextField::forget_undo);
        }
    }

    fn settings_name(&self) -> Option<&'static str> {
        Some(NAME)
    }

    fn load_settings(&mut self, values: &toml::Value) -> Result<(), InvalidSettings> {
        self.settings.load(values)?;
        self.splitters = Splitters::new(&self.settings.sizes);
        Ok(())
    }

    fn reset_settings(&mut self) {
        let kept_secrets = self.settings.keep_secrets;
        *self.settings = JwtSettings {
            keep_secrets: kept_secrets,
            ..JwtSettings::default()
        };
        self.splitters = Splitters::new(&self.settings.sizes);
        self.keep_secrets(JwtSettings::default().keep_secrets);
    }

    fn show_settings(&mut self, ui: &mut Ui, _tab: usize, language: Language) {
        self.session.poll();
        self.show_settings_group(ui, Texts::of(language));
        self.log_news();
    }

    fn theme_colors(&self, language: Language) -> Option<&'static ColorTexts> {
        Some(&Texts::of(language).theme_colors)
    }

    fn color_groups(&self, language: Language) -> Vec<ColorGroup> {
        themes::color_groups(Texts::of(language))
    }

    fn changed_settings(&mut self) -> Option<toml::Value> {
        self.settings.changed()
    }

    /// RG-121, RG-140
    fn save_all(&mut self, _ctx: &Context) -> bool {
        if self.opened.is_some() && self.session.has_files() && self.is_dirty() {
            self.save_page();
        }
        // Les Réglages sont affichés : le calcul est déjà abandonné (RG-147).
        self.worker.finish();
        self.session.poll();
        !self.session.holds_pages()
    }

    fn kept_files(&self) -> Option<Arc<dyn KeptFiles>> {
        Some(Arc::new(PortablePages))
    }

    fn closing(&mut self, language: Language) -> Closing {
        // RG-162. RG-41 : sans dossier modifiable, rien ne peut être gardé.
        if !self.was_shown || !self.session.has_files() {
            return Closing::default();
        }
        if let Some(id) = self.opened {
            let summary = self.summary();
            if let Some(entry) = self.session.list.get_mut(id) {
                entry.summary = summary;
            }
        }
        let list = &self.session.list;
        let asks = self.settings.on_close == OnClose::Ask
            && list
                .iter()
                .any(|entry| !entry.is_pinned && entry.summary.has_text);
        let has_secret = |id| {
            if self.opened == Some(id) {
                self.has_secret()
            } else {
                self.session.has_unsaved_secret(id)
            }
        };
        let loses_secrets = !self.settings.keep_secrets
            && list
                .iter()
                .any(|entry| (entry.is_pinned || asks || self.keeps_all()) && has_secret(entry.id));
        Closing {
            asks,
            warning: loses_secrets.then(|| Texts::of(language).secrets_lost.clone()),
            ..Closing::default()
        }
    }

    fn close(&mut self, _ctx: &Context, answer: Option<Answer>) -> bool {
        let mut keeps_others = match answer {
            Some(answer) => {
                // RG-103
                if answer.is_remembered {
                    self.settings.on_close = if answer.keeps {
                        OnClose::Keep
                    } else {
                        OnClose::Discard
                    };
                }
                answer.keeps
            }
            // « Demander » sans question : il n'y a que des pages vides.
            None => self.keeps_all(),
        };
        if !self.was_shown {
            // RG-162 : seul « Ne pas conserver » agit sans que l'outil ait été affiché.
            let discards = self.settings.on_close == OnClose::Discard;
            // Les réglages ont pu ouvrir la session : elle est à refermer proprement.
            if !discards && !self.session.is_open() {
                return true;
            }
            self.session.open_now(&mut self.worker, false);
            keeps_others = !discards;
        }
        self.close_page();
        let keeps_secrets = self.settings.keep_secrets;
        // La liste a pu être demandée sans être encore arrivée.
        self.worker.finish();
        self.session.poll();
        let is_closed = self
            .session
            .close(&mut self.worker, keeps_secrets, keeps_others);
        self.log_news();
        is_closed
    }
}
