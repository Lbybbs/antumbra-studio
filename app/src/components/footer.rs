/*
    SPDX-License-Identifier: AGPL-3.0-or-later
    SPDX-FileCopyrightText: 2026 Shomy
*/
#![allow(dead_code)]

use ratatui::buffer::Buffer;
use ratatui::layout::Alignment;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::widgets::{Paragraph, Widget};

use crate::components::ui;
use crate::themes::Theme;

/// A single line of keycap hints, e.g. `[↑/↓] 导航  ·  [Enter] 选择`.
///
/// The `[key]` syntax is kept so hints can be written inline as plain strings.
pub struct Footer {
    text: String,
    alignment: Alignment,
}

impl Default for Footer {
    fn default() -> Self {
        Self::new(String::new())
    }
}

impl Footer {
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into(), alignment: Alignment::Center }
    }

    pub const fn aligned(mut self, alignment: Alignment) -> Self {
        self.alignment = alignment;
        self
    }

    pub fn render(&self, area: Rect, buf: &mut Buffer, theme: &Theme) {
        if area.height == 0 || self.text.is_empty() || area.width == 0 {
            return;
        }

        Paragraph::new(ui::hint_line(&self.text, theme))
            .alignment(self.alignment)
            .style(Style::default().bg(theme.background))
            .render(area, buf);
    }
}
