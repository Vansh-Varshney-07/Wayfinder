use eframe::egui::{self, Color32, Context, CornerRadius, Id, Shadow, Stroke};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Theme {
    Moonlight,
    #[default]
    Amethyst,
}

impl Theme {
    pub fn from_preference(value: Option<&str>) -> Self {
        match value {
            Some("moonlight") => Self::Moonlight,
            _ => Self::Amethyst,
        }
    }

    pub fn preference(self) -> &'static str {
        match self {
            Self::Moonlight => "moonlight",
            Self::Amethyst => "amethyst",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Moonlight => "Moonlight Silver",
            Self::Amethyst => "Royal Amethyst",
        }
    }

    pub fn apply(self, ctx: &Context) {
        let palette = self.palette();
        ctx.data_mut(|data| data.insert_temp(Id::new("Wayfinder palette"), palette));
        let mut visuals = match self {
            Self::Moonlight => egui::Visuals::light(),
            Self::Amethyst => egui::Visuals::dark(),
        };
        ctx.set_theme(match self {
            Self::Moonlight => egui::Theme::Light,
            Self::Amethyst => egui::Theme::Dark,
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
            (&mut visuals.widgets.hovered, palette.hover, palette.border),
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
        }
        ctx.set_visuals(visuals);
        ctx.send_viewport_cmd(egui::ViewportCommand::SetTheme(match self {
            Self::Moonlight => egui::SystemTheme::Light,
            Self::Amethyst => egui::SystemTheme::Dark,
        }));
    }

    fn palette(self) -> Palette {
        match self {
            Self::Moonlight => Palette {
                canvas: rgb(0xececf0),
                silver: rgb(0xc9c8d5),
                sidebar: rgb(0xe6e6eb),
                surface: rgb(0xfcfcfd),
                subtle: rgb(0xf0f0f4),
                control: rgb(0xf6f6f8),
                hover: rgb(0xe9e8ee),
                text: rgb(0x23232d),
                muted: rgb(0x565669),
                border: rgb(0xd4d3dd),
                selected: rgb(0xf4dfe5),
                primary: rgb(0x393445),
                on_primary: rgb(0xffffff),
                accent: rgb(0xb92544),
                accent_ink: rgb(0xa21f3b),
                attention: rgb(0xa21f3b),
                shadow: shadow(36),
            },
            Self::Amethyst => Palette {
                canvas: rgb(0x101014),
                silver: rgb(0x342047),
                sidebar: rgb(0x17171d),
                surface: rgb(0x1d1d25),
                subtle: rgb(0x22212c),
                control: rgb(0x272631),
                hover: rgb(0x2e2b3a),
                text: rgb(0xf4f2f8),
                muted: rgb(0xafaebf),
                border: rgb(0x343340),
                selected: rgb(0x322346),
                primary: rgb(0x6437a2),
                on_primary: rgb(0xf8f4ff),
                accent: rgb(0x00e5ff),
                accent_ink: rgb(0x76e4f0),
                attention: rgb(0xf3a8b5),
                shadow: shadow(110),
            },
        }
    }
}

#[derive(Clone, Copy)]
pub struct Palette {
    pub canvas: Color32,
    pub silver: Color32,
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
    fn stored_theme_restores_and_both_palettes_meet_text_contrast() {
        assert_eq!(Theme::from_preference(None), Theme::Amethyst);
        for theme in [Theme::Moonlight, Theme::Amethyst] {
            assert_eq!(Theme::from_preference(Some(theme.preference())), theme);
            let p = theme.palette();
            let contrast = |fg, bg| {
                let luminance = |color: Color32| {
                    let color = egui::Rgba::from(color);
                    color.r() * 0.2126 + color.g() * 0.7152 + color.b() * 0.0722
                };
                let (a, b) = (luminance(fg), luminance(bg));
                (a.max(b) + 0.05) / (a.min(b) + 0.05)
            };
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
                assert!(contrast(fg, bg) >= 4.5);
            }
            for bg in [
                p.canvas, p.sidebar, p.surface, p.control, p.hover, p.selected,
            ] {
                assert!(contrast(p.accent, bg) >= 3.0);
            }
        }
    }
}
