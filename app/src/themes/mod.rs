/*
    SPDX-License-Identifier: AGPL-3.0-or-later
    SPDX-FileCopyrightText: 2025-2026 Shomy
*/
use std::collections::HashMap;

use ratatui::style::{Color, Modifier, Style};

mod catpuccin;
mod froggy;
mod graphite;
mod gruvbox;
mod midnight;
mod penumbra;
mod rose_pine;

pub type ThemeConstructor = fn() -> Theme;
pub type ThemeRegistry = HashMap<&'static str, ThemeConstructor>;

/// A semantic color palette used by every widget in the TUI.
///
/// The palette is layered on purpose: `background` is the page backdrop,
/// `surface` is what cards/panels sit on and `surface_alt` is used for
/// selection and pressed states. Keeping these separated is what gives the
/// interface its sense of depth without relying on noisy glyphs.
#[derive(Clone)]
pub struct Theme {
    pub name: &'static str,
    pub id: &'static str,
    pub is_dark: bool,

    /// Page backdrop.
    pub background: Color,
    /// Panels and cards.
    pub surface: Color,
    /// Selection, pressed state and raised chips.
    pub surface_alt: Color,
    /// Hairline separators and inactive outlines.
    pub border: Color,

    /// Legacy fields kept for compatibility with older themes.
    pub foreground: Color,
    pub highlight: Color,

    pub text: Color,
    /// Secondary text: labels, paths, hints.
    pub text_dim: Color,
    pub accent: Color,
    /// A translucent-looking accent, used as the background of chips.
    pub accent_soft: Color,

    pub error: Color,
    pub warning: Color,
    pub info: Color,
    pub success: Color,
    pub muted: Color,

    /// Render with plain ASCII glyphs only. Mirrors the "compatibility mode"
    /// setting and is kept on the theme so every widget can honour it.
    pub ascii: bool,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            name: "System",
            id: "system",
            is_dark: true,
            background: Color::Reset,
            surface: Color::Reset,
            surface_alt: Color::Rgb(58, 60, 74),
            border: Color::DarkGray,
            foreground: Color::Gray,
            highlight: Color::Rgb(58, 60, 74),
            text: Color::Reset,
            text_dim: Color::Gray,
            accent: Color::Cyan,
            accent_soft: Color::Rgb(22, 58, 66),
            error: Color::Red,
            warning: Color::Yellow,
            info: Color::LightBlue,
            success: Color::LightGreen,
            muted: Color::DarkGray,
            ascii: false,
        }
    }
}

#[allow(dead_code)]
impl Theme {
    pub fn style_accent(&self) -> Style {
        Style::default().fg(self.accent)
    }

    pub fn style_accent_bold(&self) -> Style {
        Style::default().fg(self.accent).add_modifier(Modifier::BOLD)
    }

    pub fn style_text(&self) -> Style {
        Style::default().fg(self.text)
    }

    pub fn style_muted(&self) -> Style {
        Style::default().fg(self.muted)
    }

    pub fn style_muted_bold(&self) -> Style {
        Style::default().fg(self.muted).add_modifier(Modifier::BOLD)
    }

    pub fn style_title(&self) -> Style {
        self.style_accent_bold()
    }

    pub fn style_label(&self, active: bool) -> Style {
        if active { self.style_accent_bold() } else { self.style_text() }
    }

    pub fn style_description(&self) -> Style {
        Style::default().fg(self.text_dim)
    }

    pub fn style_border(&self, active: bool) -> Style {
        if active { Style::default().fg(self.accent) } else { Style::default().fg(self.border) }
    }

    pub fn style_highlight(&self) -> Style {
        Style::default().fg(self.accent).add_modifier(Modifier::BOLD)
    }

    pub fn style_info(&self) -> Style {
        Style::default().fg(self.info).add_modifier(Modifier::ITALIC | Modifier::BOLD)
    }

    /// Background of a panel / card.
    pub fn style_surface(&self) -> Style {
        Style::default().bg(self.surface)
    }

    /// The whole row of a selected list entry.
    pub fn style_selected(&self) -> Style {
        Style::default().bg(self.surface_alt).fg(self.text).add_modifier(Modifier::BOLD)
    }

    /// A small rounded chip: soft accent background, accent foreground.
    pub fn style_chip(&self) -> Style {
        Style::default().bg(self.accent_soft).fg(self.accent).add_modifier(Modifier::BOLD)
    }

    pub fn style_chip_for(&self, color: Color) -> Style {
        Style::default().bg(self.surface_alt).fg(color).add_modifier(Modifier::BOLD)
    }

    /// Keycap in the status bar / hints.
    pub fn style_key(&self) -> Style {
        Style::default().bg(self.surface_alt).fg(self.text).add_modifier(Modifier::BOLD)
    }

    /// Dimmed text used for hints and separators.
    pub fn style_faint(&self) -> Style {
        Style::default().fg(self.text_dim)
    }

    /// Returns a glyph depending on compatibility mode.
    pub const fn glyph(&self, fancy: &'static str, plain: &'static str) -> &'static str {
        if self.ascii { plain } else { fancy }
    }
}

pub fn load_themes() -> ThemeRegistry {
    let mut themes: ThemeRegistry = HashMap::new();

    themes.insert("system", Theme::default);
    themes.insert("penumbra", penumbra::penumbra);
    themes.insert("midnight", midnight::midnight);
    themes.insert("graphite", graphite::graphite);
    themes.insert("rose_pine_moon", rose_pine::rose_pine_moon);
    themes.insert("gruvbox_light", gruvbox::gruvbox_light);
    themes.insert("gruvbox_dark", gruvbox::gruvbox_dark);
    themes.insert("catppuccin_mocha", catpuccin::catppuccin_mocha);
    themes.insert("froggy", froggy::froggy_dark);

    themes
}
