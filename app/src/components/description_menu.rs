/*
    SPDX-License-Identifier: AGPL-3.0-or-later
    SPDX-FileCopyrightText: 2025-2026 Shomy
*/
#![allow(dead_code)]

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};

use crate::components::Component;
use crate::components::ui;
use crate::themes::Theme;

#[derive(Clone, Debug)]
pub struct DescriptionMenuItem<A> {
    pub icon: char,
    pub label: String,
    pub description: String,
    pub action: A,
}

impl<A> DescriptionMenuItem<A> {
    pub fn new(
        icon: char,
        label: impl Into<String>,
        description: impl Into<String>,
        action: A,
    ) -> Self {
        Self { icon, label: label.into(), description: description.into(), action }
    }
}

pub struct DescriptionMenu<A> {
    pub items: Vec<DescriptionMenuItem<A>>,
    pub selected: usize,
    scroll_offset: usize,
    max_visible: usize,
}

impl<A> DescriptionMenu<A> {
    const MAX_VISIBLE: usize = 8;
    const BAR_WIDTH: u16 = 2;

    pub const fn new(items: Vec<DescriptionMenuItem<A>>) -> Self {
        Self { items, selected: 0, scroll_offset: 0, max_visible: Self::MAX_VISIBLE }
    }

    pub fn selected_action(&self) -> Option<&A> {
        self.items.get(self.selected).map(|item| &item.action)
    }

    pub fn selected_item(&self) -> Option<&DescriptionMenuItem<A>> {
        self.items.get(self.selected)
    }

    pub const fn selected_index(&self) -> usize {
        self.selected
    }

    pub const fn next(&mut self) {
        if self.items.is_empty() {
            return;
        }
        self.selected = (self.selected + 1) % self.items.len();
        self.adjust_scroll();
    }

    pub const fn previous(&mut self) {
        if self.items.is_empty() {
            return;
        }
        if self.selected == 0 {
            self.selected = self.items.len() - 1;
        } else {
            self.selected -= 1;
        }
        self.adjust_scroll();
    }

    const fn adjust_scroll(&mut self) {
        if self.selected < self.scroll_offset {
            self.scroll_offset = self.selected;
        } else if self.selected >= self.scroll_offset + self.max_visible {
            self.scroll_offset = self.selected + 1 - self.max_visible;
        }
    }

    pub fn set_max_visible(&mut self, max: usize) {
        self.max_visible = max.max(1).min(self.items.len().max(1));
        self.adjust_scroll();
    }

    /// Descriptions are rendered by the page, this just wraps them nicely.
    pub fn wrap_text(s: &str, max_width: usize) -> Vec<String> {
        let mut lines = Vec::new();
        let mut current = String::new();

        for word in s.split_whitespace() {
            let word_width = unicode_width::UnicodeWidthStr::width(word);
            let current_width = unicode_width::UnicodeWidthStr::width(current.as_str());

            if !current.is_empty() && current_width + word_width + 1 > max_width {
                lines.push(current.clone());
                current.clear();
            }
            if !current.is_empty() {
                current.push(' ');
            }
            current.push_str(word);
        }

        if !current.is_empty() {
            lines.push(current);
        }
        lines
    }
}

impl<A> Component for DescriptionMenu<A> {
    fn render(&mut self, area: Rect, buf: &mut Buffer, theme: &Theme) {
        if self.items.is_empty() || area.height == 0 || area.width == 0 {
            return;
        }

        self.set_max_visible(area.height as usize);

        let marker = theme.glyph("▎", "|");

        for (row, item) in
            self.items.iter().enumerate().skip(self.scroll_offset).take(area.height as usize)
        {
            let y = area.y + (row - self.scroll_offset) as u16;
            let is_selected = row == self.selected;
            let row_area = Rect { x: area.x, y, width: area.width, height: 1 };

            if is_selected {
                buf.set_style(row_area, theme.style_selected());
                buf.set_string(
                    area.x,
                    y,
                    marker,
                    Style::default().fg(theme.accent).bg(theme.surface_alt),
                );
            }

            let icon = if !theme.ascii && item.icon == '*' { '✦' } else { item.icon };

            let label_style = if is_selected {
                Style::default().fg(theme.text).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(theme.text)
            };

            let arrow = if is_selected { theme.glyph("›", ">") } else { " " };

            let text_area = Rect {
                x: area.x + Self::BAR_WIDTH,
                y,
                width: area.width.saturating_sub(Self::BAR_WIDTH + 2),
                height: 1,
            };

            Paragraph::new(Line::from(vec![
                Span::styled(
                    format!("{icon} "),
                    Style::default().fg(if is_selected { theme.accent } else { theme.text_dim }),
                ),
                Span::styled(ui::truncate(&item.label, text_area.width), label_style),
            ]))
            .style(Style::default().bg(if is_selected { theme.surface_alt } else { theme.surface }))
            .render(text_area, buf);

            if is_selected {
                buf.set_string(
                    area.x + area.width - 2,
                    y,
                    arrow,
                    Style::default().fg(theme.accent).bg(theme.surface_alt),
                );
            }
        }

        if self.items.len() > area.height as usize && area.width > 2 {
            let x = area.x + area.width - 1;
            for y in area.y..area.y + area.height {
                buf.set_string(x, y, theme.glyph("│", "|"), Style::default().fg(theme.muted));
            }

            let thumb = (self.scroll_offset * area.height as usize / self.items.len()) as u16;
            buf.set_string(
                x,
                area.y + thumb,
                theme.glyph("┃", "#"),
                Style::default().fg(theme.accent),
            );
        }
    }
}
