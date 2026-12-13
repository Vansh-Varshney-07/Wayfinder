use eframe::egui::{self, Button, Frame, InnerResponse, Response, RichText, Stroke, Ui, vec2};

use crate::{
    bold,
    icons::{self, Icon},
    motion,
    theme::palette,
};

pub const SECTION_GAP: f32 = 16.0;
pub const CONTROL_HEIGHT: f32 = 32.0;

pub fn ellipsized(
    ui: &Ui,
    text: &str,
    font: egui::FontId,
    color: egui::Color32,
    width: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple(text.to_owned(), font, color, width.max(1.0));
    job.wrap.max_rows = 1;
    ui.painter().layout_job(job)
}

pub fn icon_action<'a>(ui: &Ui, label: &'a str, icon: Icon, primary: bool) -> Button<'a> {
    let p = palette(ui.ctx());
    let ink = if primary { p.on_primary } else { p.text };
    let image = icons::image(ui.ctx(), icon, 16.0, ink);
    let text = RichText::new(label).size(13.0).color(ink);
    let button = Button::image_and_text(image, text).min_size(vec2(0.0, CONTROL_HEIGHT));
    if primary {
        button.fill(p.primary)
    } else {
        button
    }
}

pub fn page_heading(ui: &mut Ui, title: &str, context: &str) {
    page_intro(ui, title, context, None);
}

pub fn page_intro(ui: &mut Ui, title: &str, description: &str, scope: Option<&str>) {
    ui.heading(RichText::new(title).font(bold(32.0)));
    ui.add_space(2.0);
    supporting_text(ui, description);
    if let Some(scope) = scope {
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let p = palette(ui.ctx());
            ui.add(icons::image(ui.ctx(), Icon::Folder, 15.0, p.accent_ink));
            supporting_text(ui, scope);
        });
    }
    ui.add_space(SECTION_GAP + 3.0);
}

pub fn icon_heading(ui: &mut Ui, icon: Icon, title: &str) {
    ui.horizontal(|ui| {
        let p = palette(ui.ctx());
        let (_, tile) = ui.allocate_space(vec2(28.0, 28.0));
        ui.painter().rect_filled(tile, 7, p.selected);
        icons::paint(ui.painter(), icon, tile.center(), 16.0, p.accent_ink);
        section_heading(ui, title);
    });
}

pub fn checkbox(ui: &mut Ui, checked: &mut bool, label: &str) -> Response {
    let p = palette(ui.ctx());
    ui.scope(|ui| {
        let style = ui.style_mut();
        style.spacing.interact_size.y = CONTROL_HEIGHT;
        style.spacing.icon_width = 18.0;
        style.spacing.icon_width_inner = 10.0;
        style.spacing.icon_spacing = 9.0;
        for widget in [
            &mut style.visuals.widgets.inactive,
            &mut style.visuals.widgets.hovered,
            &mut style.visuals.widgets.active,
        ] {
            widget.expansion = 0.0;
            widget.corner_radius = egui::CornerRadius::same(5);
            if *checked {
                widget.bg_fill = p.selected;
                widget.bg_stroke = Stroke::new(1.0_f32, p.accent);
            }
        }
        let response = ui.checkbox(checked, label);
        if response.changed() {
            ui.ctx().request_repaint();
        }
        focus_ring(ui, &response, 8);
        response
    })
    .inner
}

pub fn empty_panel<R>(
    ui: &mut Ui,
    icon: Icon,
    title: &str,
    copy: &str,
    actions: impl FnOnce(&mut Ui) -> R,
) -> R {
    panel(ui, |ui| {
        ui.horizontal_top(|ui| {
            let p = palette(ui.ctx());
            let (_, tile) = ui.allocate_space(vec2(34.0, 34.0));
            ui.painter().rect_filled(tile, 8, p.subtle);
            icons::paint(ui.painter(), icon, tile.center(), 21.0, p.accent_ink);
            ui.vertical(|ui| {
                section_heading(ui, title);
                supporting_text(ui, copy);
                actions(ui)
            })
            .inner
        })
        .inner
    })
    .inner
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

pub fn status_line(ui: &mut Ui, message: &str) {
    ui.add_space(10.0);
    Frame::new()
        .fill(palette(ui.ctx()).subtle)
        .corner_radius(7)
        .inner_margin(egui::Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            supporting_text(ui, message);
        });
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

pub fn reveal(ui: &mut Ui, id: &str, state: impl std::hash::Hash) {
    let id = ui.id().with(id);
    let key = egui::Id::new(state);
    let now = ui.input(|input| input.time);
    let started = ui.ctx().data_mut(|data| {
        let previous = data.get_temp::<(egui::Id, f64)>(id);
        let started = match previous {
            Some((last, started)) if last == key => started,
            Some(_) => now,
            None => now - motion::VIEW,
        };
        data.insert_temp(id, (key, started));
        started
    });
    let progress = motion::progress(ui.ctx(), started, motion::VIEW);
    if progress < 1.0 {
        ui.multiply_opacity(0.55 + 0.45 * motion::ease_out(progress));
    }
}

#[derive(Clone)]
struct DialogMotion {
    id: egui::Id,
    shown_in: u64,
    started: f64,
    closed: Option<f64>,
    shapes: Vec<egui::epaint::ClippedShape>,
}

const DIALOG_MOTION: &str = "active dialog paint";

pub fn clear_dialog_motion(ctx: &egui::Context) {
    ctx.data_mut(|data| data.remove::<Option<DialogMotion>>(egui::Id::new(DIALOG_MOTION)));
}

pub fn dialog<R>(
    ctx: &egui::Context,
    id: egui::Id,
    content: impl FnOnce(&mut Ui) -> R,
) -> egui::ModalResponse<R> {
    let response = egui::Modal::new(id)
        .frame(surface(ctx).inner_margin(18).shadow(palette(ctx).shadow))
        .show(ctx, content);
    if !motion::enabled(ctx) {
        return response;
    }

    let key = egui::Id::new(DIALOG_MOTION);
    let frame = ctx.cumulative_frame_nr();
    let now = ctx.input(|input| input.time);
    let previous = ctx.data_mut(|data| data.remove_temp::<Option<DialogMotion>>(key).flatten());
    let started = previous
        .filter(|state| state.id == id && state.closed.is_none())
        .map_or(now, |state| state.started);
    let remaining = 1.0 - motion::ease_out(motion::progress(ctx, started, motion::DIALOG_IN));
    let transform = egui::emath::TSTransform::from_translation(egui::vec2(0.0, 8.0 * remaining));
    let screen = ctx.content_rect();
    let shapes = ctx.graphics_mut(|layers| {
        let Some(paint) = layers.get_mut(response.response.layer_id) else {
            return Vec::new();
        };
        if remaining > 0.0 {
            for index in 0..paint.next_idx().0 {
                paint.mutate_shape(egui::layers::ShapeIdx(index), |item| {
                    if !matches!(&item.shape, egui::Shape::Rect(rect) if rect.rect == screen) {
                        item.transform(transform);
                    }
                    fade_shape(&mut item.shape, 1.0 - remaining * 0.6);
                });
            }
        }
        paint.all_entries().cloned().collect()
    });
    ctx.data_mut(|data| {
        data.insert_temp(
            key,
            Some(DialogMotion {
                id,
                shown_in: frame,
                started,
                closed: None,
                shapes,
            }),
        )
    });
    response
}

pub fn finish_dialog_motion(ctx: &egui::Context) {
    let key = egui::Id::new(DIALOG_MOTION);
    let Some(mut state) =
        ctx.data_mut(|data| data.remove_temp::<Option<DialogMotion>>(key).flatten())
    else {
        return;
    };
    if !motion::enabled(ctx) {
        return;
    }
    if state.shown_in != ctx.cumulative_frame_nr() {
        // The controls and modal layer are gone. Only the previous paint is carried forward.
        let started = *state
            .closed
            .get_or_insert_with(|| ctx.input(|input| input.time));
        let fraction = motion::progress(ctx, started, motion::DIALOG_OUT);
        if fraction >= 1.0 {
            return;
        }
        let mut painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, key));
        painter.set_opacity(1.0 - fraction);
        let screen = ctx.content_rect();
        let transform = egui::emath::TSTransform::from_translation(egui::vec2(
            0.0,
            5.0 * motion::ease_out(fraction),
        ));
        for item in &state.shapes {
            let mut item = item.clone();
            if !matches!(&item.shape, egui::Shape::Rect(rect) if rect.rect == screen) {
                item.transform(transform);
            }
            painter.with_clip_rect(item.clip_rect).add(item.shape);
        }
    }
    ctx.data_mut(|data| data.insert_temp(key, Some(state)));
}

#[derive(Clone, Default)]
#[allow(
    dead_code,
    reason = "Retained for the legacy desktop checkpoint and its tests"
)]
struct PopupMotion {
    opened: Option<f64>,
    closed: Option<f64>,
    shapes: Vec<egui::epaint::ClippedShape>,
}

#[allow(
    dead_code,
    reason = "Retained for the legacy desktop checkpoint and its tests"
)]
pub fn animate_popup(anchor: &Response, popup: Option<&Response>, from: egui::Vec2) {
    let ctx = &anchor.ctx;
    let id = anchor.id.with("popover motion");
    if ctx.style().animation_time <= 0.0 {
        ctx.data_mut(|data| data.remove::<PopupMotion>(id));
        return;
    }
    let mut motion = ctx
        .data_mut(|data| data.remove_temp::<PopupMotion>(id))
        .unwrap_or_default();
    let now = ctx.input(|input| input.time);
    if let Some(popup) = popup {
        let started = *motion.opened.get_or_insert(now);
        motion.closed = None;
        let remaining = 1.0 - motion::ease_out(motion::progress(ctx, started, motion::MENU_IN));
        ctx.graphics_mut(|layers| {
            if let Some(paint) = layers.get_mut(popup.layer_id) {
                motion.shapes = paint.all_entries().cloned().collect();
                if remaining > 0.0 {
                    paint.transform(egui::emath::TSTransform::from_translation(from * remaining));
                    fade_shapes(paint, 1.0 - remaining * 0.65);
                }
            }
        });
        if remaining > 0.0 {
            ctx.request_repaint();
        }
    } else if !motion.shapes.is_empty()
        && !egui::Popup::is_any_open(ctx)
        && ctx.memory(|m| m.top_modal_layer().is_none())
    {
        motion.opened = None;
        let started = *motion.closed.get_or_insert(now);
        let progress = motion::progress(ctx, started, motion::MENU_OUT);
        if progress >= 1.0 {
            return;
        }
        let mut painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, id));
        painter.set_opacity(1.0 - progress);
        for shape in &motion.shapes {
            let mut shape = shape.clone();
            shape.transform(egui::emath::TSTransform::from_translation(from * progress));
            painter.with_clip_rect(shape.clip_rect).add(shape.shape);
        }
        ctx.request_repaint();
    } else {
        return;
    }
    ctx.data_mut(|data| data.insert_temp(id, motion));
}

#[allow(
    dead_code,
    reason = "Retained for the legacy desktop checkpoint and its tests"
)]
fn fade_shapes(paint: &mut egui::layers::PaintList, opacity: f32) {
    for index in 0..paint.next_idx().0 {
        paint.mutate_shape(egui::layers::ShapeIdx(index), |shape| {
            fade_shape(&mut shape.shape, opacity);
        });
    }
}

fn fade_shape(shape: &mut egui::Shape, opacity: f32) {
    egui::epaint::shape_transform::adjust_colors(shape, move |color| {
        if *color != egui::Color32::PLACEHOLDER {
            *color = color.gamma_multiply(opacity);
        }
    });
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

pub fn tab<T: PartialEq>(ui: &mut Ui, current: &mut T, value: T, label: &str) -> Response {
    let selected = *current == value;
    let p = palette(ui.ctx());
    let mut response = ui.add(
        Button::new(RichText::new(label).font(bold(13.0)).color(if selected {
            p.accent_ink
        } else {
            p.muted
        }))
        .frame(false)
        .min_size(vec2(0.0, 34.0)),
    );
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::Button, true, selected, label)
    });
    if selected {
        let center = response.rect.center_bottom();
        let half = (response.rect.width() / 2.0 - 7.0).max(5.0);
        ui.painter().hline(
            center.x - half..=center.x + half,
            center.y - 2.0,
            Stroke::new(2.0_f32, p.accent),
        );
    }
    focus_ring(ui, &response, 6);
    if response.clicked() && !selected {
        *current = value;
        response.mark_changed();
    }
    response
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

#[cfg(test)]
mod motion_tests {
    use super::*;

    #[test]
    fn dialog_exit_is_paint_only_and_a_new_dialog_replaces_it() {
        let ctx = egui::Context::default();
        motion::set_enabled(&ctx, true);
        let key = egui::Id::new(DIALOG_MOTION);
        let inspect = || ctx.data(|data| data.get_temp::<Option<DialogMotion>>(key).flatten());
        let run = |time, open: Option<&str>| {
            let _ = ctx.run(
                egui::RawInput {
                    time: Some(time),
                    ..Default::default()
                },
                |ctx| {
                    if let Some(name) = open {
                        dialog(ctx, egui::Id::new(name), |ui| {
                            ui.label(name);
                        });
                    }
                    finish_dialog_motion(ctx);
                },
            );
        };
        run(0.0, Some("first"));
        assert_eq!(inspect().unwrap().id, egui::Id::new("first"));
        run(0.02, None);
        assert!(inspect().unwrap().closed.is_some());
        run(0.03, Some("second"));
        let next = inspect().unwrap();
        assert_eq!(next.id, egui::Id::new("second"));
        assert!(next.closed.is_none());
        motion::set_enabled(&ctx, false);
        run(0.04, None);
        assert!(inspect().is_none());
    }
}
