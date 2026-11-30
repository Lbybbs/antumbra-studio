/*
    SPDX-License-Identifier: AGPL-3.0-or-later
    SPDX-FileCopyrightText: 2026 Shomy
*/
use ratatui::style::Color;

use crate::themes::Theme;

/// Cool blue-black, tuned for long flashing sessions at night.
pub const fn midnight() -> Theme {
    Theme {
        name: "Midnight",
        id: "midnight",
        is_dark: true,
        // #070b14
        background: Color::Rgb(7, 11, 20),
        // #0e1420
        surface: Color::Rgb(14, 20, 32),
        // #172033
        surface_alt: Color::Rgb(23, 32, 51),
        // #24304a
        border: Color::Rgb(36, 48, 74),

        foreground: Color::Rgb(14, 20, 32),
        highlight: Color::Rgb(23, 32, 51),

        // #dbe6f5
        text: Color::Rgb(219, 230, 245),
        // #7f8ea8
        text_dim: Color::Rgb(127, 142, 168),
        // #38bdf8
        accent: Color::Rgb(56, 189, 248),
        // #0d2b3d
        accent_soft: Color::Rgb(13, 43, 61),

        // #f87171
        error: Color::Rgb(248, 113, 113),
        // #fcd34d
        warning: Color::Rgb(252, 211, 77),
        // #a5b4fc
        info: Color::Rgb(165, 180, 252),
        // #34d399
        success: Color::Rgb(52, 211, 153),
        // #5b6b85
        muted: Color::Rgb(91, 107, 133),

        ascii: false,
    }
}
