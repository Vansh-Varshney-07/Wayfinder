use eframe::egui::{self, Context};

pub const CONTROL: f32 = 0.120;
#[allow(
    dead_code,
    reason = "Retained for the legacy desktop checkpoint and its tests"
)]
pub const MENU_IN: f64 = 0.165;
#[allow(
    dead_code,
    reason = "Retained for the legacy desktop checkpoint and its tests"
)]
pub const MENU_OUT: f64 = 0.120;
pub const VIEW: f64 = 0.190;
pub const DIALOG_IN: f64 = 0.230;
pub const DIALOG_OUT: f64 = 0.155;
pub const RAIL: f64 = 0.250;
pub const LABEL: f32 = 0.180;
pub const ACTIVITY: f32 = 0.230;
pub const THEME: f64 = 0.180;

pub fn enabled(ctx: &Context) -> bool {
    ctx.style().animation_time > 0.0
}

pub fn set_enabled(ctx: &Context, active: bool) {
    ctx.all_styles_mut(|style| {
        style.animation_time = if active { CONTROL } else { 0.0 };
        style.scroll_animation = if active {
            egui::style::Style::default().scroll_animation
        } else {
            egui::style::ScrollAnimation::none()
        };
    });
}

pub fn progress(ctx: &Context, started: f64, duration: f64) -> f32 {
    if !enabled(ctx) {
        return 1.0;
    }
    let fraction = ((ctx.input(|input| input.time) - started) / duration).clamp(0.0, 1.0) as f32;
    if fraction < 1.0 {
        ctx.request_repaint();
    }
    fraction
}

pub fn ease_out(amount: f32) -> f32 {
    1.0 - (1.0 - amount).powi(3)
}

pub fn layout(amount: f32) -> f32 {
    amount * amount * (3.0 - 2.0 * amount)
}
