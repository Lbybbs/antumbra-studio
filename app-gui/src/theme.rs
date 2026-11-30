/*
    SPDX-License-Identifier: AGPL-3.0-or-later
    SPDX-FileCopyrightText: 2026 Shomy
*/

//! Visual language: one place for colours, type scale and surface recipes.

use std::sync::Arc;

use egui::{
    Color32,
    Context,
    CornerRadius,
    FontData,
    FontDefinitions,
    FontFamily,
    FontId,
    Margin,
    Shadow,
    Stroke,
    TextStyle,
    Vec2,
};

/* ------------------------------------------------------------------ */
/* Palette                                                             */
/* ------------------------------------------------------------------ */

pub const TEXT: Color32 = Color32::from_rgb(236, 237, 245);
pub const TEXT_DIM: Color32 = Color32::from_rgb(154, 157, 178);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(108, 112, 136);

pub const ACCENT: Color32 = Color32::from_rgb(143, 126, 250);
pub const ACCENT_HI: Color32 = Color32::from_rgb(172, 150, 252);
pub const ACCENT_DEEP: Color32 = Color32::from_rgb(94, 79, 196);

pub const SUCCESS: Color32 = Color32::from_rgb(52, 211, 153);
pub const WARNING: Color32 = Color32::from_rgb(251, 191, 36);
pub const DANGER: Color32 = Color32::from_rgb(248, 113, 113);
pub const INFO: Color32 = Color32::from_rgb(96, 165, 250);

/// Solid surface colors.
///
/// egui blends in linear space, so low-alpha white overlays on a dark backdrop
/// end up far brighter than the sRGB value suggests. Mixing solid colors here
/// keeps the layering predictable across GPUs.
pub const PANEL: Color32 = Color32::from_rgb(22, 22, 35);
pub const STRIPE: Color32 = Color32::from_rgb(29, 29, 43);
pub const RAISED: Color32 = Color32::from_rgb(38, 38, 54);
pub const RAISED_HI: Color32 = Color32::from_rgb(50, 50, 71);
pub const HAIRLINE: Color32 = Color32::from_rgb(44, 44, 62);

pub fn border() -> Stroke {
    Stroke::new(1.0_f32, HAIRLINE)
}

pub fn surface() -> Color32 {
    Color32::from_rgba_unmultiplied(24, 24, 37, 215)
}

pub fn surface_hi() -> Color32 {
    RAISED
}

pub fn surface_sunken() -> Color32 {
    Color32::from_rgb(15, 15, 24)
}

/// Mixes two colors in sRGB space; `t` is the weight of `color`.
pub fn blend(base: Color32, color: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * t).round() as u8;

    Color32::from_rgb(
        mix(base.r(), color.r()),
        mix(base.g(), color.g()),
        mix(base.b(), color.b()),
    )
}

pub fn accent_soft(_alpha: u8) -> Color32 {
    blend(PANEL, ACCENT, 0.20)
}

pub fn accent_tint() -> Color32 {
    blend(PANEL, ACCENT, 0.16)
}


/* ------------------------------------------------------------------ */
/* Typography                                                          */
/* ------------------------------------------------------------------ */

pub const FONT_NAME: &str = "antumbra-sans";

pub fn install_fonts(ctx: &Context) {
    let mut fonts = FontDefinitions::default();

    fonts.font_data.insert(
        FONT_NAME.to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/AntumbraSans-Regular.otf"
        ))),
    );

    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, FONT_NAME.to_owned());

    fonts
        .families
        .entry(FontFamily::Monospace)
        .or_default()
        .push(FONT_NAME.to_owned());

    ctx.set_fonts(fonts);
}

fn text_styles() -> Vec<(TextStyle, FontId)> {
    vec![
        (TextStyle::Heading, FontId::new(28.0, FontFamily::Proportional)),
        (TextStyle::Body, FontId::new(14.5, FontFamily::Proportional)),
        (TextStyle::Button, FontId::new(14.5, FontFamily::Proportional)),
        (TextStyle::Small, FontId::new(12.5, FontFamily::Proportional)),
        (TextStyle::Monospace, FontId::new(13.0, FontFamily::Monospace)),
    ]
}

/* ------------------------------------------------------------------ */
/* Style                                                               */
/* ------------------------------------------------------------------ */

pub fn install_style(ctx: &Context) {
    let mut style = (*ctx.style()).clone();

    style.text_styles = text_styles().into_iter().collect();

    let mut visuals = egui::Visuals::dark();

    visuals.override_text_color = Some(TEXT);
    visuals.panel_fill = Color32::TRANSPARENT;
    visuals.window_fill = surface();
    visuals.window_stroke = border();
    visuals.extreme_bg_color = surface_sunken();
    visuals.faint_bg_color = Color32::from_rgba_unmultiplied(255, 255, 255, 8);
    visuals.hyperlink_color = ACCENT_HI;
    visuals.selection.bg_fill = accent_soft(70);
    visuals.selection.stroke = Stroke::new(1.0_f32, ACCENT_HI);
    visuals.window_corner_radius = CornerRadius::same(18);
    visuals.menu_corner_radius = CornerRadius::same(12);

    let widgets = &mut visuals.widgets;

    widgets.noninteractive.bg_fill = Color32::TRANSPARENT;
    widgets.noninteractive.weak_bg_fill = Color32::TRANSPARENT;
    widgets.noninteractive.bg_stroke = border();
    widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_DIM);

    widgets.inactive.bg_fill = Color32::from_rgba_unmultiplied(255, 255, 255, 14);
    widgets.inactive.weak_bg_fill = Color32::from_rgba_unmultiplied(255, 255, 255, 10);
    widgets.inactive.bg_stroke = border();
    widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    widgets.inactive.corner_radius = CornerRadius::same(10);

    widgets.hovered.bg_fill = Color32::from_rgba_unmultiplied(255, 255, 255, 26);
    widgets.hovered.weak_bg_fill = Color32::from_rgba_unmultiplied(255, 255, 255, 20);
    widgets.hovered.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 46));
    widgets.hovered.fg_stroke = Stroke::new(1.0_f32, TEXT);
    widgets.hovered.corner_radius = CornerRadius::same(10);

    widgets.active.bg_fill = accent_soft(90);
    widgets.active.weak_bg_fill = accent_soft(70);
    widgets.active.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    widgets.active.fg_stroke = Stroke::new(1.0_f32, TEXT);
    widgets.active.corner_radius = CornerRadius::same(10);

    widgets.open.bg_fill = surface_hi();

    style.visuals = visuals;
    style.spacing.item_spacing = Vec2::new(10.0, 10.0);
    style.spacing.button_padding = Vec2::new(14.0, 8.0);
    style.spacing.interact_size.y = 30.0;
    style.spacing.scroll.bar_width = 6.0;
    style.spacing.scroll.floating = true;
    style.spacing.slider_width = 140.0;

    ctx.set_style(style);
}

/* ------------------------------------------------------------------ */
/* Surfaces                                                            */
/* ------------------------------------------------------------------ */

pub fn card() -> egui::Frame {
    egui::Frame::new()
        .fill(surface())
        .stroke(border())
        .corner_radius(CornerRadius::same(16))
        .inner_margin(Margin::same(20))
        .shadow(Shadow {
            offset: [0, 12],
            blur: 32,
            spread: 0,
            color: Color32::from_black_alpha(70),
        })
}
