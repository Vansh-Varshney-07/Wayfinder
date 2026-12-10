use eframe::egui::{self, Color32, Context, CornerRadius, Id, Shadow, Stroke};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Theme {
    Moonlight,
    #[default]
    Amethyst,
    Catalog(usize),
}

#[path = "../../theme_presets.rs"]
mod theme_presets;
use theme_presets::{PRESETS, Preset};

impl Theme {
    pub fn from_preference(value: Option<&str>) -> Self {
        match value {
            Some("moonlight") => Self::Moonlight,
            Some(id) => PRESETS
                .iter()
                .position(|preset| preset.id == id)
                .map_or(Self::Amethyst, Self::Catalog),
            _ => Self::Amethyst,
        }
    }

    pub fn all() -> impl Iterator<Item = Self> {
        [Self::Amethyst, Self::Moonlight]
            .into_iter()
            .chain((0..PRESETS.len()).map(Self::Catalog))
    }

    pub fn is_light(self) -> bool {
        match self {
            Self::Moonlight => true,
            Self::Amethyst => false,
            Self::Catalog(index) => PRESETS[index].light,
        }
    }

    pub fn swatches(self) -> [Color32; 3] {
        let palette = self.palette();
        [palette.canvas, palette.surface, palette.accent]
    }

    pub fn preference(self) -> &'static str {
        match self {
            Self::Moonlight => "moonlight",
            Self::Amethyst => "amethyst",
            Self::Catalog(index) => PRESETS[index].id,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Moonlight => "Moonlight Silver",
            Self::Amethyst => "Royal Amethyst",
            Self::Catalog(index) => PRESETS[index].name,
        }
    }

    pub fn apply(self, ctx: &Context) {
        self.apply_palette(ctx, self.palette());
        ctx.send_viewport_cmd(egui::ViewportCommand::SetTheme(if self.is_light() {
            egui::SystemTheme::Light
        } else {
            egui::SystemTheme::Dark
        }));
    }

    pub fn blend_surfaces(self, ctx: &Context, previous: Palette, fraction: f32) {
        let mut target = self.palette();
        let surface = |old: Color32, new| old.lerp_to_gamma(new, fraction);
        let safe_surface = |old, new| {
            let candidate = surface(old, new);
            if contrast(target.text, candidate) >= 4.5
                && contrast(target.muted, candidate) >= 4.5
                && contrast(target.accent_ink, candidate) >= 4.5
                && contrast(target.accent, candidate) >= 3.0
            {
                candidate
            } else {
                new
            }
        };
        target.canvas = safe_surface(previous.canvas, target.canvas);
        target.sidebar = safe_surface(previous.sidebar, target.sidebar);
        target.surface = safe_surface(previous.surface, target.surface);
        target.border = surface(previous.border, target.border);
        self.apply_palette(ctx, target);
    }

    fn apply_palette(self, ctx: &Context, palette: Palette) {
        ctx.data_mut(|data| data.insert_temp(Id::new("Wayfinder palette"), palette));
        let mut visuals = if self.is_light() {
            egui::Visuals::light()
        } else {
            egui::Visuals::dark()
        };
        ctx.set_theme(if self.is_light() {
            egui::Theme::Light
        } else {
            egui::Theme::Dark
        });
        visuals.override_text_color = Some(palette.text);
        visuals.weak_text_color = Some(palette.muted);
        visuals.window_fill = palette.surface;
        visuals.panel_fill = palette.canvas;
        visuals.window_stroke = Stroke::new(1.0_f32, palette.border);
        visuals.window_corner_radius = CornerRadius::same(12);
        visuals.popup_shadow = palette.shadow;
        visuals.extreme_bg_color = palette.surface;
        visuals.faint_bg_color = palette.subtle;
        visuals.code_bg_color = palette.subtle;
        visuals.text_edit_bg_color = Some(palette.surface);
        visuals.hyperlink_color = palette.accent_ink;
        visuals.warn_fg_color = palette.attention;
        visuals.error_fg_color = palette.attention;
        visuals.selection.bg_fill = palette.selected;
        visuals.selection.stroke = Stroke::new(1.3_f32, palette.accent);
        visuals.text_cursor.stroke = Stroke::new(1.4_f32, palette.accent_ink);
        for (widget, fill, border) in [
            (
                &mut visuals.widgets.noninteractive,
                palette.subtle,
                palette.border,
            ),
            (
                &mut visuals.widgets.inactive,
                palette.control,
                palette.border,
            ),
            (
                &mut visuals.widgets.hovered,
                palette.hover,
                palette.border.lerp_to_gamma(palette.accent, 0.28),
            ),
            (
                &mut visuals.widgets.active,
                palette.selected,
                palette.accent,
            ),
            (&mut visuals.widgets.open, palette.selected, palette.border),
        ] {
            widget.bg_fill = fill;
            widget.weak_bg_fill = fill;
            widget.bg_stroke = Stroke::new(1.0_f32, border);
            widget.fg_stroke = Stroke::new(1.5_f32, palette.text);
            widget.corner_radius = CornerRadius::same(8);
            widget.expansion = 0.0;
        }
        ctx.set_visuals(visuals);
    }

    fn palette(self) -> Palette {
        match self {
            Self::Catalog(index) => PRESETS[index].palette(),
            Self::Moonlight => Palette {
                canvas: rgb(0xf2f3f8),
                sidebar: rgb(0xe9ebf4),
                surface: rgb(0xffffff),
                subtle: rgb(0xf2f3f8),
                control: rgb(0xf5f5fa),
                hover: rgb(0xedeefa),
                text: rgb(0x171b30),
                muted: rgb(0x535a73),
                border: rgb(0xd7daea),
                selected: rgb(0xe9e9fb),
                primary: rgb(0x4637a7),
                on_primary: rgb(0xffffff),
                accent: rgb(0x315bb3),
                accent_ink: rgb(0x4637a7),
                attention: rgb(0x774610),
                shadow: shadow(36),
            },
            Self::Amethyst => Palette {
                canvas: rgb(0x151722),
                sidebar: rgb(0x10111b),
                surface: rgb(0x1e2130),
                subtle: rgb(0x242738),
                control: rgb(0x26293b),
                hover: rgb(0x2c3047),
                text: rgb(0xf0effd),
                muted: rgb(0xabb2cc),
                border: rgb(0x343950),
                selected: rgb(0x292a46),
                primary: rgb(0xc5baff),
                on_primary: rgb(0x22174e),
                accent: rgb(0xa8d7ff),
                accent_ink: rgb(0xc5baff),
                attention: rgb(0xf6cc91),
                shadow: shadow(110),
            },
        }
    }
}

fn contrast(fg: Color32, bg: Color32) -> f32 {
    let luminance = |color: Color32| {
        let color = egui::Rgba::from(color);
        color.r() * 0.2126 + color.g() * 0.7152 + color.b() * 0.0722
    };
    let (a, b) = (luminance(fg), luminance(bg));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

impl Preset {
    fn palette(&self) -> Palette {
        let canvas = rgb(self.canvas);
        let surface = rgb(self.surface);
        let accent = rgb(self.accent);
        let (text, muted, attention, on_primary) = if self.light {
            (rgb(0x25252a), rgb(0x4d4a4c), rgb(0x9b2738), Color32::WHITE)
        } else {
            (rgb(0xf4f2ee), rgb(0xbebbc2), rgb(0xffb6b8), rgb(0x17151a))
        };
        Palette {
            canvas,
            sidebar: tint(canvas, surface, 0.7),
            surface,
            subtle: tint(surface, text, 0.035),
            control: tint(surface, text, 0.055),
            hover: tint(surface, accent, 0.095),
            text,
            muted,
            border: tint(surface, text, 0.18),
            selected: tint(surface, accent, 0.16),
            primary: accent,
            on_primary,
            accent,
            accent_ink: accent,
            attention,
            shadow: shadow(if self.light { 36 } else { 100 }),
        }
    }
}

pub(crate) fn tint(from: Color32, to: Color32, amount: f32) -> Color32 {
    let mix = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * amount).round() as u8;
    Color32::from_rgb(
        mix(from.r(), to.r()),
        mix(from.g(), to.g()),
        mix(from.b(), to.b()),
    )
}

#[derive(Clone, Copy)]
pub struct Palette {
    pub canvas: Color32,
    pub sidebar: Color32,
    pub surface: Color32,
    pub subtle: Color32,
    pub control: Color32,
    pub hover: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub border: Color32,
    pub selected: Color32,
    pub primary: Color32,
    pub on_primary: Color32,
    pub accent: Color32,
    pub accent_ink: Color32,
    pub attention: Color32,
    pub shadow: Shadow,
}

pub fn palette(ctx: &Context) -> Palette {
    ctx.data(|data| data.get_temp(Id::new("Wayfinder palette")))
        .unwrap_or_else(|| Theme::default().palette())
}

const fn rgb(value: u32) -> Color32 {
    Color32::from_rgb((value >> 16) as u8, (value >> 8) as u8, value as u8)
}

fn shadow(alpha: u8) -> Shadow {
    Shadow {
        offset: [0, 4],
        blur: 14,
        spread: 0,
        color: Color32::from_black_alpha(alpha),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_stored_theme_restores_and_meets_text_and_focus_contrast() {
        assert_eq!(Theme::from_preference(None), Theme::Amethyst);
        assert_eq!(Theme::from_preference(Some("unknown")), Theme::Amethyst);
        assert_eq!(Theme::all().count(), 32);
        for theme in Theme::all() {
            assert_eq!(Theme::from_preference(Some(theme.preference())), theme);
            let p = theme.palette();
            for (fg, bg) in [
                (p.text, p.canvas),
                (p.text, p.sidebar),
                (p.muted, p.surface),
                (p.text, p.selected),
                (p.on_primary, p.primary),
                (p.accent_ink, p.surface),
                (p.muted, p.sidebar),
                (p.muted, p.subtle),
                (p.attention, p.surface),
            ] {
                assert!(
                    contrast(fg, bg) >= 4.5,
                    "{}: {fg:?} on {bg:?}",
                    theme.label()
                );
            }
            for bg in [
                p.canvas, p.sidebar, p.surface, p.control, p.hover, p.selected,
            ] {
                assert!(
                    contrast(p.accent, bg) >= 3.0,
                    "{}: focus on {bg:?}",
                    theme.label()
                );
            }
        }
    }
}
