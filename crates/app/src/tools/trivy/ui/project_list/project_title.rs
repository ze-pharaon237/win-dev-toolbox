//! Le titre d'un projet ou d'un groupe : son nom, ce qu'il contient et ses boutons (RG-263, RG-268,
//! RG-655).

use eframe::egui::{
    Align, CornerRadius, CursorIcon, FontId, Label, Layout, Rect, RichText, Sense, StrokeKind,
    TextStyle, Ui, UiBuilder, WidgetInfo, accesskit::Role, vec2,
};
use egui_phosphor::regular as icons;

use super::{
    Context, found_text, place_text,
    scan_row::{self, Columns},
    show_buttons,
};
use crate::{
    tools::trivy::{
        domain::scan_list::{EntryId, Level, Project},
        ui::{
            actions::Action,
            questions::{Question, Removal, What},
        },
    },
    ui::style,
};

const HEIGHT: f32 = 40.0;

/// Un clic n'importe où sur la ligne, hors des boutons, replie ou déplie ce qui est en dessous.
pub fn show(
    ui: &mut Ui,
    context: &Context<'_>,
    project: &Project<'_>,
    is_open: bool,
    actions: &mut Vec<Action>,
) {
    let (texts, can_change) = (context.texts, context.can_change);
    let is_in_group = project.level == Level::InGroup;
    let size = vec2(ui.available_width(), HEIGHT);
    let (line, response) = ui.allocate_exact_size(size, Sense::click());
    // Deux projets du même nom ne se distinguent que par leur chemin.
    let path = project.module.display().to_string();
    let label = if project.has_twin {
        format!("{} {path}", project.name)
    } else {
        project.name.clone()
    };
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, is_open, &label));
    if response.clicked() {
        actions.push(Action::Toggle(project.fold()));
    }
    if !ui.is_rect_visible(line) {
        return;
    }
    let visuals = ui.visuals();
    // Le bas n'est arrondi que si la carte finit là.
    let radius = CornerRadius::same(style::CARD_RADIUS);
    let radius = if is_in_group {
        CornerRadius::ZERO
    } else if is_open {
        CornerRadius {
            sw: 0,
            se: 0,
            ..radius
        }
    } else {
        radius
    };
    if is_in_group {
        let stroke = visuals.window_stroke;
        ui.painter()
            .hline(line.x_range(), line.top() + stroke.width / 2.0, stroke);
    } else {
        ui.painter()
            .rect_filled(line, radius, visuals.faint_bg_color);
    }
    if response.hovered() || response.has_focus() {
        let stroke = visuals.widgets.hovered.bg_stroke;
        ui.painter()
            .rect_stroke(line, radius, stroke, StrokeKind::Inside);
    }
    let columns = Columns::of(line, false);
    let layout = Layout::left_to_right(Align::Center);
    let texts_area = Rect::from_min_max(line.min, columns.buttons.left_bottom());
    let indent = if is_in_group { scan_row::INDENT } else { 0.0 };
    let inside = texts_area.with_min_x(columns.caret + indent);
    // « new_child » ne déplace pas la suite de la page, déjà placée sous la ligne.
    {
        let ui = &mut ui.new_child(UiBuilder::new().max_rect(inside).layout(layout));
        let caret = if is_open {
            icons::CARET_DOWN
        } else {
            icons::CARET_RIGHT
        };
        let color = ui.visuals().text_color();
        let font = FontId::new(TextStyle::Body.resolve(ui.style()).size, style::bold());
        let name = place_text::folders(ui, context.search, project, (font, color));
        ui.add(Label::new(RichText::new(caret).weak()).selectable(false));
        let name = ui.add(Label::new(name).selectable(false).truncate());
        name.on_hover_text(&path);
        // L'état et la taille d'abord : trop long, c'est le chemin qui est coupé.
        let files = texts.files(project.entries.len());
        let details = format!("{files} · {}", texts.size(project.bytes()));
        let (icon, state, color) = scan_row::state(ui, texts, project.state());
        let mut show = |text: RichText| ui.add(Label::new(text).selectable(false).truncate());
        show(RichText::new(details).weak().small());
        show(RichText::new(format!("{icon} {state}")).color(color));
        if project.has_twin {
            let found = context.search.map(|search| search.found_in(&path));
            let font = TextStyle::Small.resolve(ui.style());
            let color = ui.visuals().weak_text_color();
            let text = found_text::job(ui, &path, font, color, &found.unwrap_or_default());
            let text = ui.add(Label::new(text).selectable(false).truncate());
            text.on_hover_text(&path);
        }
    }
    let ids: Vec<EntryId> = project.entries.iter().map(|entry| entry.id).collect();
    let has_copy = project.entries.iter().any(|entry| entry.copy.is_some());
    let remove = Action::Ask(Question::Remove {
        removal: Removal::Lines(ids.clone()),
        what: if project.level == Level::GroupTitle {
            What::Group(project.name.clone())
        } else {
            What::Project(project.name.clone())
        },
    });
    show_buttons(
        ui,
        texts,
        columns.buttons,
        &label,
        [can_change && has_copy, can_change, can_change],
        [Action::Rescan(ids.clone()), Action::Update(ids), remove],
        actions,
    );
}
