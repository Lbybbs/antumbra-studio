/*
    SPDX-License-Identifier: AGPL-3.0-or-later
    SPDX-FileCopyrightText: 2026 Shomy
*/

//! Visual language: palettes, type scale and surface recipes.
//!
//! 颜色不再是常量，而是按当前主题从 [`Palette`] 里取：切主题只需要改全局
//! 那一个指针，再重建一次 egui 的 style。

use std::sync::{Arc, LazyLock, RwLock};

use egui::{
    Color32,
    Context,
    CornerRadius,
    FontData,
    FontDefinitions,
    FontFamily,
    FontId,
    Margin,
    Mesh,
    Painter,
    Rect,
    Shadow,
    Stroke,
    TextStyle,
    Vec2,
    epaint::{Vertex, WHITE_UV},
};

/* ------------------------------------------------------------------ */
/* Themes                                                              */
/* ------------------------------------------------------------------ */

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeId {
    PenumbraDark,
    PenumbraLight,
    ClaudeLight,
    ClaudeDark,
}

impl ThemeId {
    pub const ALL: [Self; 4] = [
        Self::PenumbraDark,
        Self::PenumbraLight,
        Self::ClaudeLight,
        Self::ClaudeDark,
    ];

    /// 写进配置文件用的稳定名字，别随便改。
    pub const fn slug(self) -> &'static str {
        match self {
            Self::PenumbraDark => "penumbra-dark",
            Self::PenumbraLight => "penumbra-light",
            Self::ClaudeLight => "claude-light",
            Self::ClaudeDark => "claude-dark",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::PenumbraDark => "Penumbra 深色",
            Self::PenumbraLight => "Penumbra 浅色",
            Self::ClaudeLight => "Claude 浅色",
            Self::ClaudeDark => "Claude 深色",
        }
    }

    pub const fn hint(self) -> &'static str {
        match self {
            Self::PenumbraDark => "玻璃拟态 · 紫色强调",
            Self::PenumbraLight => "柔紫白 · 清爽",
            Self::ClaudeLight => "奶油白 · 暖橙",
            Self::ClaudeDark => "暖黑 · 暖橙",
        }
    }

    pub fn from_slug(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|id| id.slug() == value)
    }
}

/// 一套完整配色。字段是「语义」而不是具体色号，方便加新主题。
#[derive(Clone, Copy)]
pub struct Palette {
    pub id: ThemeId,
    /// 浅色主题要把白色叠层换成黑色叠层。
    pub is_light: bool,

    pub text: Color32,
    pub text_dim: Color32,
    pub text_muted: Color32,

    pub accent: Color32,
    pub accent_hi: Color32,
    pub accent_deep: Color32,

    pub success: Color32,
    pub warning: Color32,
    pub danger: Color32,
    pub info: Color32,

    pub panel: Color32,
    pub stripe: Color32,
    pub raised: Color32,
    pub raised_hi: Color32,
    pub hairline: Color32,

    /// 悬停底色。深色主题可以直接用 raised 系列，浅色主题必须比底色暗一档，
    /// 否则白色控件压在白色卡片上完全看不出反馈。
    pub hover: Color32,
    pub hover_strong: Color32,

    /// 卡片填充（带透明度，玻璃感靠它）。
    pub surface: Color32,
    pub surface_sunken: Color32,
    /// 侧边栏填充。
    pub sidebar: Color32,
    /// 弹窗后面的遮罩。
    pub scrim: Color32,
    pub shadow: Color32,

    /// 背景渐变（浅色主题不用照片，靠这两色）。
    pub backdrop_top: Color32,
    pub backdrop_bottom: Color32,
    /// 是否叠加 `assets/backdrop.jpg` 那张照片。
    pub photo_backdrop: bool,
}

fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(r, g, b, a)
}

pub static PENUMBRA_DARK: LazyLock<Palette> = LazyLock::new(|| Palette {
    id: ThemeId::PenumbraDark,
    is_light: false,
    text: rgb(236, 237, 245),
    text_dim: rgb(154, 157, 178),
    text_muted: rgb(108, 112, 136),
    accent: rgb(143, 126, 250),
    accent_hi: rgb(172, 150, 252),
    accent_deep: rgb(94, 79, 196),
    success: rgb(52, 211, 153),
    warning: rgb(251, 191, 36),
    danger: rgb(248, 113, 113),
    info: rgb(96, 165, 250),
    panel: rgb(22, 22, 35),
    stripe: rgb(29, 29, 43),
    raised: rgb(38, 38, 54),
    raised_hi: rgb(50, 50, 71),
    hairline: rgb(44, 44, 62),
    hover: rgb(38, 38, 54),
    hover_strong: rgb(50, 50, 71),
    surface: rgba(24, 24, 37, 215),
    surface_sunken: rgb(15, 15, 24),
    sidebar: rgba(9, 9, 15, 150),
    scrim: rgba(0, 0, 0, 150),
    shadow: rgba(0, 0, 0, 70),
    backdrop_top: rgb(9, 9, 15),
    backdrop_bottom: rgb(9, 9, 15),
    photo_backdrop: true,
});

pub static PENUMBRA_LIGHT: LazyLock<Palette> = LazyLock::new(|| Palette {
    id: ThemeId::PenumbraLight,
    is_light: true,
    text: rgb(26, 26, 36),
    text_dim: rgb(75, 75, 92),
    text_muted: rgb(119, 119, 140),
    accent: rgb(108, 87, 224),
    accent_hi: rgb(124, 102, 240),
    accent_deep: rgb(85, 68, 184),
    success: rgb(14, 159, 110),
    warning: rgb(180, 83, 9),
    danger: rgb(220, 38, 38),
    info: rgb(37, 99, 235),
    panel: rgb(255, 255, 255),
    stripe: rgb(247, 246, 251),
    raised: rgb(255, 255, 255),
    raised_hi: rgb(241, 239, 248),
    hairline: rgb(226, 223, 236),
    hover: rgb(242, 241, 245),
    hover_strong: rgb(232, 230, 239),
    surface: rgba(255, 255, 255, 232),
    surface_sunken: rgb(242, 240, 248),
    sidebar: rgba(255, 255, 255, 172),
    scrim: rgba(24, 20, 36, 70),
    shadow: rgba(60, 50, 110, 28),
    backdrop_top: rgb(247, 245, 255),
    backdrop_bottom: rgb(236, 230, 250),
    photo_backdrop: false,
});

pub static CLAUDE_LIGHT: LazyLock<Palette> = LazyLock::new(|| Palette {
    id: ThemeId::ClaudeLight,
    is_light: true,
    text: rgb(31, 30, 29),
    text_dim: rgb(85, 81, 75),
    text_muted: rgb(122, 117, 108),
    accent: rgb(217, 119, 87),
    accent_hi: rgb(224, 138, 104),
    accent_deep: rgb(184, 92, 60),
    success: rgb(63, 143, 91),
    warning: rgb(183, 121, 31),
    danger: rgb(192, 57, 43),
    info: rgb(59, 110, 165),
    panel: rgb(255, 255, 255),
    stripe: rgb(250, 248, 243),
    raised: rgb(255, 255, 255),
    raised_hi: rgb(244, 239, 230),
    hairline: rgb(230, 223, 211),
    hover: rgb(243, 241, 238),
    hover_strong: rgb(234, 231, 226),
    surface: rgba(255, 255, 255, 236),
    surface_sunken: rgb(245, 241, 232),
    sidebar: rgba(255, 255, 255, 176),
    scrim: rgba(32, 27, 22, 70),
    shadow: rgba(80, 60, 40, 26),
    backdrop_top: rgb(250, 249, 245),
    backdrop_bottom: rgb(241, 235, 224),
    photo_backdrop: false,
});

pub static CLAUDE_DARK: LazyLock<Palette> = LazyLock::new(|| Palette {
    id: ThemeId::ClaudeDark,
    is_light: false,
    text: rgb(245, 242, 234),
    text_dim: rgb(184, 178, 167),
    text_muted: rgb(141, 135, 124),
    accent: rgb(224, 138, 104),
    accent_hi: rgb(239, 161, 131),
    accent_deep: rgb(184, 92, 60),
    success: rgb(111, 191, 139),
    warning: rgb(227, 179, 65),
    danger: rgb(229, 115, 115),
    info: rgb(127, 168, 217),
    panel: rgb(38, 38, 37),
    stripe: rgb(43, 42, 41),
    raised: rgb(51, 50, 49),
    raised_hi: rgb(62, 60, 58),
    hairline: rgb(66, 63, 60),
    hover: rgb(51, 50, 49),
    hover_strong: rgb(62, 60, 58),
    surface: rgba(38, 38, 37, 235),
    surface_sunken: rgb(26, 25, 24),
    sidebar: rgba(20, 19, 18, 152),
    scrim: rgba(0, 0, 0, 140),
    shadow: rgba(0, 0, 0, 84),
    backdrop_top: rgb(32, 31, 30),
    backdrop_bottom: rgb(19, 18, 17),
    photo_backdrop: false,
});

/// 默认主题：Claude 浅色（奶油白）。用户存过主题就以存下的为准。
static CURRENT: RwLock<ThemeId> = RwLock::new(ThemeId::ClaudeLight);

pub fn palette_of(id: ThemeId) -> &'static Palette {
    match id {
        ThemeId::PenumbraDark => &PENUMBRA_DARK,
        ThemeId::PenumbraLight => &PENUMBRA_LIGHT,
        ThemeId::ClaudeLight => &CLAUDE_LIGHT,
        ThemeId::ClaudeDark => &CLAUDE_DARK,
    }
}

/// 当前配色。
pub fn current() -> &'static Palette {
    palette_of(*CURRENT.read().unwrap_or_else(|err| err.into_inner()))
}

pub fn current_id() -> ThemeId {
    current().id
}

/// 切主题：换配色 + 重建 style + 请求重绘。
pub fn set_theme(ctx: &Context, id: ThemeId) {
    *CURRENT.write().unwrap_or_else(|err| err.into_inner()) = id;
    install_style(ctx);
    ctx.request_repaint();
}

/* ------------------------------------------------------------------ */
/* Palette accessors                                                   */
/* ------------------------------------------------------------------ */

pub fn text() -> Color32 {
    current().text
}
pub fn text_dim() -> Color32 {
    current().text_dim
}
pub fn text_muted() -> Color32 {
    current().text_muted
}

pub fn accent() -> Color32 {
    current().accent
}
pub fn accent_hi() -> Color32 {
    current().accent_hi
}
pub fn accent_deep() -> Color32 {
    current().accent_deep
}

pub fn success() -> Color32 {
    current().success
}
pub fn warning() -> Color32 {
    current().warning
}
pub fn danger() -> Color32 {
    current().danger
}
pub fn info() -> Color32 {
    current().info
}

pub fn panel() -> Color32 {
    current().panel
}
pub fn stripe() -> Color32 {
    current().stripe
}
pub fn raised() -> Color32 {
    current().raised
}
pub fn raised_hi() -> Color32 {
    current().raised_hi
}
pub fn hairline() -> Color32 {
    current().hairline
}

pub fn hover() -> Color32 {
    current().hover
}

pub fn hover_strong() -> Color32 {
    current().hover_strong
}

pub fn sidebar() -> Color32 {
    current().sidebar
}
pub fn scrim() -> Color32 {
    current().scrim
}
pub fn shadow() -> Color32 {
    current().shadow
}

/// 给颜色换一个 alpha。
pub fn with_alpha(color: Color32, alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
}

/// 控件叠层：深色主题用白，浅色主题用黑。
pub fn overlay(alpha: u8) -> Color32 {
    if current().is_light {
        // 黑叠层在白底上视觉更弱，稍微加一点权重
        rgba(18, 16, 26, ((u16::from(alpha) * 3) / 2).min(255) as u8)
    } else {
        rgba(255, 255, 255, alpha)
    }
}

pub fn border() -> Stroke {
    Stroke::new(1.0_f32, hairline())
}

pub fn surface() -> Color32 {
    current().surface
}

pub fn surface_hi() -> Color32 {
    raised()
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
    blend(panel(), accent(), 0.20)
}

pub fn accent_tint() -> Color32 {
    blend(panel(), accent(), 0.16)
}

/// 把某个语义色混进卡片底，用来做警告/错误的淡色块。
pub fn tint(color: Color32, t: f32) -> Color32 {
    blend(panel(), color, t)
}

/* ------------------------------------------------------------------ */
/* Backdrop                                                            */
/* ------------------------------------------------------------------ */

/// 背景：两色纵向渐变 + 左上角一层很淡的强调色光晕。
pub fn paint_backdrop(painter: &Painter, rect: Rect) {
    let palette = current();

    if palette.photo_backdrop {
        painter.rect_filled(rect, 0, palette.backdrop_bottom);
        return;
    }

    painter.rect_filled(rect, 0, palette.backdrop_bottom);

    let mut mesh = Mesh::default();
    for (pos, color) in [
        (rect.left_top(), palette.backdrop_top),
        (rect.right_top(), palette.backdrop_top),
        (rect.left_bottom(), palette.backdrop_bottom),
        (rect.right_bottom(), palette.backdrop_bottom),
    ] {
        mesh.vertices.push(Vertex { pos, uv: WHITE_UV, color });
    }
    mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
    painter.add(egui::Shape::mesh(mesh));

    // 左上角一团很淡的强调色，避免大块纯色太死板。
    // 深色主题不吃这层：线性混色下暗背景上的彩色极低 alpha 也会明显发脏。
    if !palette.is_light {
        return;
    }

    let glow = with_alpha(palette.accent, 14);
    let center = egui::pos2(rect.left() + rect.width() * 0.18, rect.top() + rect.height() * 0.08);
    let mut halo = Mesh::default();
    let radius = rect.width().max(rect.height()) * 0.42;
    let steps = 48;
    halo.vertices.push(Vertex { pos: center, uv: WHITE_UV, color: glow });
    for index in 0..=steps {
        let angle = std::f32::consts::TAU * index as f32 / steps as f32;
        halo.vertices.push(Vertex {
            pos: center + egui::vec2(angle.cos(), angle.sin()) * radius,
            uv: WHITE_UV,
            color: Color32::TRANSPARENT,
        });
    }
    for index in 1..=steps {
        halo.indices.extend_from_slice(&[0, index as u32, index as u32 + 1]);
    }
    painter.add(egui::Shape::mesh(halo));
}

/// 顶部压暗/压亮一条，保证标题文字可读。
pub fn paint_top_shade(painter: &Painter, rect: Rect) {
    if current().photo_backdrop {
        painter.rect_filled(rect, 0, rgba(6, 6, 10, 40));
    }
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
    let palette = current();
    let mut style = (*ctx.style()).clone();

    style.text_styles = text_styles().into_iter().collect();

    let mut visuals = if palette.is_light { egui::Visuals::light() } else { egui::Visuals::dark() };

    visuals.override_text_color = Some(palette.text);
    visuals.panel_fill = Color32::TRANSPARENT;
    visuals.window_fill = palette.surface;
    visuals.window_stroke = border();
    visuals.extreme_bg_color = palette.surface_sunken;
    visuals.faint_bg_color = overlay(8);
    visuals.hyperlink_color = palette.accent_hi;
    visuals.selection.bg_fill = accent_soft(70);
    visuals.selection.stroke = Stroke::new(1.0_f32, palette.accent_hi);
    visuals.window_corner_radius = CornerRadius::same(18);
    visuals.menu_corner_radius = CornerRadius::same(12);
    visuals.window_shadow = Shadow {
        offset: [0, 10],
        blur: 28,
        spread: 0,
        color: palette.shadow,
    };

    let widgets = &mut visuals.widgets;

    widgets.noninteractive.bg_fill = Color32::TRANSPARENT;
    widgets.noninteractive.weak_bg_fill = Color32::TRANSPARENT;
    widgets.noninteractive.bg_stroke = border();
    widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, palette.text_dim);

    widgets.inactive.bg_fill = overlay(14);
    widgets.inactive.weak_bg_fill = overlay(10);
    widgets.inactive.bg_stroke = border();
    widgets.inactive.fg_stroke = Stroke::new(1.0_f32, palette.text);
    widgets.inactive.corner_radius = CornerRadius::same(10);

    widgets.hovered.bg_fill = overlay(26);
    widgets.hovered.weak_bg_fill = overlay(20);
    widgets.hovered.bg_stroke = Stroke::new(1.0_f32, overlay(46));
    widgets.hovered.fg_stroke = Stroke::new(1.0_f32, palette.text);
    widgets.hovered.corner_radius = CornerRadius::same(10);

    widgets.active.bg_fill = accent_soft(90);
    widgets.active.weak_bg_fill = accent_soft(70);
    widgets.active.bg_stroke = Stroke::new(1.0_f32, palette.accent);
    widgets.active.fg_stroke = Stroke::new(1.0_f32, palette.text);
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
        .shadow(Shadow { offset: [0, 12], blur: 32, spread: 0, color: shadow() })
}
