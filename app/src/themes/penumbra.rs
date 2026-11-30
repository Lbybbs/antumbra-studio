/*
    SPDX-License-Identifier: AGPL-3.0-or-later
    SPDX-FileCopyrightText: 2026 Shomy
*/
use ratatui::style::Color;

use crate::themes::Theme;

/// The default theme: deep indigo night sky with a violet moonlight accent.
pub const fn penumbra() -> Theme {
    Theme {
        name: "Penumbra",
        id: "penumbra",
        is_dark: true,
        // #090a12
        background: Color::Rgb(9, 10, 18),
        // #11131d
        surface: Color::Rgb(17, 19, 29),
        // #1c1f2e
        surface_alt: Color::Rgb(28, 31, 46),
        // #292d42
        border: Color::Rgb(41, 45, 66),

        foreground: Color::Rgb(17, 19, 29),
        highlight: Color::Rgb(28, 31, 46),

        // #e7e9f5
        text: Color::Rgb(231, 233, 245),
        // #8a90ad
        text_dim: Color::Rgb(138, 144, 173),
        // #a78bfa
        accent: Color::Rgb(167, 139, 250),
        // #2a2350
        accent_soft: Color::Rgb(42, 35, 80),

        // #fb7185
        error: Color::Rgb(251, 113, 133),
        // #fbbf24
        warning: Color::Rgb(251, 191, 36),
        // #60a5fa
        info: Color::Rgb(96, 165, 250),
        // #4ade80
        success: Color::Rgb(74, 222, 128),
        // #656b8a
        muted: Color::Rgb(101, 107, 138),

        ascii: false,
    }
}
