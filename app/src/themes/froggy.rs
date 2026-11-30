/*
    SPDX-License-Identifier: AGPL-3.0-or-later
    SPDX-FileCopyrightText: 2026 Shomy
*/
use ratatui::style::Color;

use crate::themes::Theme;

pub const fn froggy_dark() -> Theme {
    Theme {
        name: "Froggy",
        id: "froggy",
        is_dark: true,
        // #131820
        background: Color::Rgb(19, 24, 32),
        // #1a2027
        surface: Color::Rgb(26, 32, 39),
        // #23303b
        surface_alt: Color::Rgb(35, 48, 59),
        // #2f4150
        border: Color::Rgb(47, 65, 80),

        foreground: Color::Rgb(26, 32, 39),
        highlight: Color::Rgb(35, 58, 45),

        // #e8eaed
        text: Color::Rgb(232, 234, 237),
        // #aebed0
        text_dim: Color::Rgb(174, 190, 208),
        // #81c784
        accent: Color::Rgb(129, 199, 132),
        // #1e3a2f
        accent_soft: Color::Rgb(30, 58, 47),

        // #fc85a5
        error: Color::Rgb(252, 133, 165),
        // #ffcf72
        warning: Color::Rgb(255, 207, 114),
        // #a78bfa
        info: Color::Rgb(167, 139, 250),
        // #4caf50
        success: Color::Rgb(76, 175, 80),
        // #7b8a9c
        muted: Color::Rgb(123, 138, 156),

        ascii: false,
    }
}
