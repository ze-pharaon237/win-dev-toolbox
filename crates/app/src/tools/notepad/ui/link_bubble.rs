//! La bulle du bouton « Lien » : l'adresse, et le texte s'il n'y a rien de sélectionné (RG-422).

use eframe::egui::{
    Button, Key, Modifiers, Popup, PopupCloseBehavior, Response, RichText, TextEdit, Ui,
    WidgetInfo, accesskit::Role,
};

use crate::tools::notepad::{
    domain::{
        editing::{LinkHere, Selection},
        text::links,
    },
    texts::Texts,
};

const WIDTH: f32 = 340.0;

pub struct LinkBubble {
    here: LinkHere,
    address: String,
    text: String,
    /// `Échap` rend la sélection d'avant.
    pub before: Selection,
    is_new: bool,
}

pub enum LinkEnd {
    Put {
        text: String,
        address: String,
    },
    Removed,
    /// Vrai avec `Échap` : la sélection d'avant revient. Un clic ailleurs a déjà placé le curseur.
    Closed(bool),
}

impl LinkBubble {
    pub fn new(here: LinkHere, before: Selection) -> Self {
        Self {
            address: here.address.clone(),
            text: String::new(),
            here,
            before,
            is_new: true,
        }
    }

    pub fn show(&mut self, ui: &Ui, anchor: &Response, texts: &Texts) -> Option<LinkEnd> {
        let (is_validated, is_escaped) = ui.input_mut(|input| {
            (
                input.consume_key(Modifiers::NONE, Key::Enter),
                input.consume_key(Modifiers::NONE, Key::Escape),
            )
        });
        let mut end = is_escaped.then_some(LinkEnd::Closed(true));
        let popup = Popup::from_response(anchor)
            .id(anchor.id.with("link_bubble"))
            .open(true)
            .close_behavior(PopupCloseBehavior::IgnoreClicks);
        let shown = popup.show(|ui| {
            ui.set_width(WIDTH);
            let field = self.field(ui, &texts.link_address, true);
            // Le bouton qui l'ouvre peut encore prendre le clavier pendant cette image.
            if std::mem::take(&mut self.is_new) {
                field.request_focus();
            }
            if self.here.needs_text {
                self.field(ui, &texts.link_text, false);
            }
            let address = self.address.trim();
            let is_right = links::is_address(address);
            if !address.is_empty() && !is_right {
                let color = ui.visuals().error_fg_color;
                ui.label(RichText::new(&texts.link_help).color(color));
            } else {
                ui.weak(&texts.link_help);
            }
            ui.horizontal(|ui| {
                let button = Button::new(&texts.link_put);
                let is_clicked = ui.add_enabled(is_right, button).clicked();
                if is_right && (is_clicked || is_validated) {
                    end = Some(LinkEnd::Put {
                        text: self.text.trim().to_owned(),
                        address: address.to_owned(),
                    });
                }
                if self.here.is_put && ui.button(&texts.link_remove).clicked() {
                    end = Some(LinkEnd::Removed);
                }
            });
        });
        let is_outside = shown.is_some_and(|shown| shown.response.clicked_elsewhere());
        // Le clic qui l'ouvre est ailleurs lui aussi.
        if is_outside && end.is_none() && !anchor.clicked() {
            end = Some(LinkEnd::Closed(false));
        }
        end
    }

    fn field(&mut self, ui: &mut Ui, name: &str, is_address: bool) -> Response {
        ui.label(name);
        let content = if is_address {
            &mut self.address
        } else {
            &mut self.text
        };
        let field = TextEdit::singleline(content)
            .id_salt(("link_bubble", is_address))
            .desired_width(f32::INFINITY);
        let response = ui.add(field);
        response.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, name));
        response
    }
}
