/*
    SPDX-License-Identifier: AGPL-3.0-or-later
    SPDX-FileCopyrightText: 2026 Shomy
*/
use ratatui::style::Color;

use crate::themes::Theme;

/// Neutral graphite, a low-chroma option that stays readable on any monitor.
pub const fn graphite() -> Theme {
    Theme {
        name: "Graphite",
        id: "graphite",
        is_dark: true,
        // #101113
        background: Color::Rgb(16, 17, 19),
        // #17181b
        surface: Color::Rgb(23, 24, 27),
        // #212327
        surface_alt: Color::Rgb(33, 35, 39),
        // #2f3238
        border: Color::Rgb(47, 50, 56),

        foreground: Color::Rgb(23, 24, 27),
        highlight: Color::Rgb(33, 35, 39),

        // #eceef1
        text: Color::Rgb(236, 238, 241),
        // #9aa0aa
        text_dim: Color::Rgb(154, 160, 170),
        // #d8dee9
        accent: Color::Rgb(216, 222, 233),
        // #2a2d33
        accent_soft: Color::Rgb(42, 45, 51),

        // #e5646e
        error: Color::Rgb(229, 100, 110),
        // #e0af68
        warning: Color::Rgb(224, 175, 104),
        // #7aa2f7
        info: Color::Rgb(122, 162, 247),
        // #9ece6a
        success: Color::Rgb(158, 206, 106),
        // #6b7280
        muted: Color::Rgb(107, 114, 128),

        ascii: false,
    }
}
