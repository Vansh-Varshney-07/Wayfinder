use eframe::egui::{self, Button, Frame, InnerResponse, Response, RichText, Stroke, Ui, vec2};

use crate::{bold, theme::palette};

pub const SECTION_GAP: f32 = 16.0;
pub const CONTROL_HEIGHT: f32 = 32.0;

pub fn page_heading(ui: &mut Ui, title: &str, context: &str) {
    ui.heading(RichText::new(title).font(bold(28.0)));
    ui.add_space(2.0);
    supporting_text(ui, context);
    ui.add_space(SECTION_GAP);
}

pub fn section_heading(ui: &mut Ui, title: &str) {
    ui.heading(RichText::new(title).font(bold(17.0)));
}

pub fn supporting_text(ui: &mut Ui, text: impl Into<String>) -> Response {
    ui.label(
        RichText::new(text)
            .size(13.0)
            .color(palette(ui.ctx()).muted),
    )
}

pub fn panel<R>(ui: &mut Ui, contents: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
    surface(ui.ctx()).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        contents(ui)
    })
}

pub fn surface(ctx: &egui::Context) -> Frame {
    let p = palette(ctx);
    Frame::new()
        .fill(p.surface)
        .stroke(Stroke::new(1.0_f32, p.border))
        .corner_radius(12)
        .inner_margin(16)
}

pub fn dialog(ctx: &egui::Context, id: egui::Id) -> egui::Modal {
    egui::Modal::new(id).frame(surface(ctx).inner_margin(18).shadow(palette(ctx).shadow))
}

pub fn action(label: &str) -> Button<'_> {
    Button::new(label).min_size(vec2(0.0, CONTROL_HEIGHT))
}

pub fn primary_action<'a>(ui: &Ui, label: &'a str) -> Button<'a> {
    let p = palette(ui.ctx());
    Button::new(RichText::new(label).font(bold(13.0)).color(p.on_primary))
        .fill(p.primary)
        .min_size(vec2(0.0, CONTROL_HEIGHT))
}

pub fn choice<T: PartialEq>(ui: &mut Ui, current: &mut T, value: T, label: &str) -> Response {
    let selected = *current == value;
    let mut button = ui.add(action(label).selected(selected));
    if selected {
        let center = button.rect.center_bottom() - vec2(0.0, 4.0);
        ui.painter().line_segment(
            [center - vec2(7.0, 0.0), center + vec2(7.0, 0.0)],
            Stroke::new(1.5_f32, palette(ui.ctx()).accent),
        );
    }
    focus_ring(ui, &button, 8);
    if button.clicked() && !selected {
        *current = value;
        button.mark_changed();
    }
    button
}

pub fn focus_ring(ui: &Ui, response: &Response, radius: u8) {
    if response.has_focus() {
        ui.painter().rect_stroke(
            response.rect.shrink(1.0),
            radius,
            Stroke::new(2.0_f32, palette(ui.ctx()).accent),
            egui::StrokeKind::Inside,
        );
    }
}

pub fn name_editor(response: &Response, name: &str, value: &str) {
    response.widget_info(|| {
        let mut info = egui::WidgetInfo::text_edit(response.enabled(), value, value, name);
        info.label = Some(name.to_owned());
        info
    });
}

pub fn restore_modal_focus(ctx: &egui::Context, opener: &mut Option<egui::Id>) {
    let Some(id) = *opener else {
        return;
    };
    // egui limits focus to the previous frame's modal layer until that layer clears.
    if ctx.memory(|memory| memory.top_modal_layer().is_some()) {
        ctx.request_repaint();
        return;
    }
    *opener = None;
    if ctx
        .read_response(id)
        .is_some_and(|response| response.enabled())
    {
        ctx.memory_mut(|memory| memory.request_focus(id));
        ctx.request_repaint();
    }
}
