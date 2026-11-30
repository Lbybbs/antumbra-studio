/*
 * SPDX-License-Identifier: AGPL-3.0-or-later
 * SPDX-FileCopyrightText: 2025-2026 DiabloSat
 * SPDX-FileCopyrightText: 2025-2026 Shomy
 */
#![allow(dead_code)]

use derive_builder::Builder;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{ListState, Paragraph, Widget};

use crate::app::AppCtx;
use crate::components::Component;
use crate::themes::Theme;

#[derive(PartialEq, Eq, Builder, Clone, Default)]
pub struct ListItemEntry {
    pub label: String,
    #[builder(default, setter(strip_option))]
    pub value: Option<String>,
    #[builder(default, setter(strip_option))]
    pub icon: Option<char>,
    #[builder(default, setter(strip_option))]
    pub style: Option<Style>,
    #[builder(private, default)]
    toggle: bool,
}

impl ListItemEntry {
    pub fn new(label: impl Into<String>, value: Option<String>, icon: Option<char>) -> Self {
        Self { label: label.into(), value, icon, style: None, toggle: false }
    }

    pub const fn is_toggled(&self) -> bool {
        self.toggle
    }
}

#[derive(Builder, Clone, Default)]
pub struct SelectableList {
    #[builder(default)]
    pub items: Vec<ListItemEntry>,
    #[builder(default = "{
        let mut s = ListState::default();
        s.select(Some(0));
        s
    }")]
    pub state: ListState,
    #[builder(setter(custom))]
    pub highlight_symbol: String,
    #[builder(default)]
    pub toggled: bool,
    #[builder(default)]
    pub borders: ratatui::widgets::Borders,
    #[builder(default)]
    pub block_title: String,
    #[builder(default = true)]
    pub is_focused: bool,
    #[builder(default = true)]
    pub highlight_on_onfocus: bool,
    #[builder(default)]
    scroll: usize,
}

impl SelectableList {
    const BAR_WIDTH: u16 = 2;

    pub fn next(&mut self) {
        if !self.items.is_empty() {
            let i = self.state.selected().unwrap_or(0);
            let next = if i >= self.items.len() - 1 { 0 } else { i + 1 };
            self.state.select(Some(next));
        }
    }

    pub fn previous(&mut self) {
        if !self.items.is_empty() {
            let i = self.state.selected().unwrap_or(0);
            let prev = if i == 0 { self.items.len() - 1 } else { i - 1 };
            self.state.select(Some(prev));
        }
    }

    pub fn next_by(&mut self, step: usize) {
        if !self.items.is_empty() {
            let i = self.state.selected().unwrap_or(0);
            let next = (i + step).min(self.items.len() - 1);
            self.state.select(Some(next));
        }
    }

    pub fn previous_by(&mut self, step: usize) {
        if !self.items.is_empty() {
            let i = self.state.selected().unwrap_or(0);
            let prev = i.saturating_sub(step);
            self.state.select(Some(prev));
        }
    }

    pub const fn selected_index(&self) -> Option<usize> {
        self.state.selected()
    }

    pub fn selected_item(&self) -> Option<&ListItemEntry> {
        self.selected_index().and_then(|i| self.items.get(i))
    }

    pub fn toggle_selected(&mut self) {
        if self.toggled
            && let Some(i) = self.selected_index()
            && let Some(item) = self.items.get_mut(i)
        {
            item.toggle = !item.toggle;
        }
    }

    pub fn checked_items(&self) -> Vec<&ListItemEntry> {
        self.items.iter().filter(|item| item.toggle).collect()
    }

    pub fn clear_toggles(&mut self) {
        self.items.iter_mut().for_each(|item| item.toggle = false);
    }

    pub const fn set_focus(&mut self, focused: bool) {
        self.is_focused = focused;
    }

    pub const fn is_focused(&self) -> bool {
        self.is_focused
    }

    fn ensure_visible(&mut self, visible: usize) {
        if visible == 0 {
            return;
        }

        let Some(selected) = self.state.selected() else { return };

        if selected < self.scroll {
            self.scroll = selected;
        } else if selected >= self.scroll + visible {
            self.scroll = selected + 1 - visible;
        }

        let max_scroll = self.items.len().saturating_sub(visible);
        self.scroll = self.scroll.min(max_scroll);
    }
}

impl SelectableListBuilder {
    pub fn highlight_symbol(&mut self, s: impl Into<String>) -> &mut Self {
        self.highlight_symbol = Some(s.into());
        self
    }
}

impl Component for SelectableList {
    fn handle_key(&mut self, key: KeyEvent, _ctx: &mut AppCtx) -> bool {
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => {
                self.previous();
                true
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.next();
                true
            }
            KeyCode::Char(' ') => {
                self.toggle_selected();
                true
            }
            _ => false,
        }
    }

    fn render(&mut self, area: Rect, buf: &mut Buffer, theme: &Theme) {
        if area.height == 0 || area.width == 0 {
            return;
        }

        self.ensure_visible(area.height as usize);

        let marker = theme.glyph("▎", "|");
        let checked = theme.glyph("☑", "[x]");
        let unchecked = theme.glyph("☐", "[ ]");

        for (row, item) in
            self.items.iter().enumerate().skip(self.scroll).take(area.height as usize)
        {
            let y = area.y + (row - self.scroll) as u16;
            let is_selected = Some(row) == self.selected_index();
            let active = is_selected && (self.is_focused() || self.highlight_on_onfocus);

            let row_area = Rect { x: area.x, y, width: area.width, height: 1 };

            if active {
                buf.set_style(row_area, theme.style_selected());
                buf.set_string(
                    area.x,
                    y,
                    marker,
                    Style::default().fg(theme.accent).bg(theme.surface_alt),
                );
            }

            let mut spans: Vec<Span<'static>> = Vec::new();

            if self.toggled {
                let (glyph, color) =
                    if item.toggle { (checked, theme.accent) } else { (unchecked, theme.text_dim) };
                spans.push(Span::styled(format!("{glyph} "), Style::default().fg(color)));
            }

            if let Some(icon) = item.icon {
                spans.push(Span::styled(
                    format!("{icon} "),
                    Style::default().fg(if active { theme.accent } else { theme.text_dim }),
                ));
            }

            let style = item.style.unwrap_or_else(|| {
                if active {
                    Style::default().fg(theme.text).add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(theme.text)
                }
            });

            spans.push(Span::styled(item.label.clone(), style));

            let text_area = Rect {
                x: area.x + Self::BAR_WIDTH,
                y,
                width: area.width.saturating_sub(Self::BAR_WIDTH),
                height: 1,
            };

            Paragraph::new(Line::from(spans))
                .style(Style::default().bg(if active { theme.surface_alt } else { theme.surface }))
                .render(text_area, buf);
        }

        // Scrollbar: a thin rail on the right edge when the list overflows.
        if self.items.len() > area.height as usize && area.width > 2 {
            let x = area.x + area.width - 1;
            for y in area.y..area.y + area.height {
                buf.set_string(x, y, theme.glyph("│", "|"), Style::default().fg(theme.muted));
            }

            let thumb = (self.scroll * area.height as usize / self.items.len()) as u16;
            buf.set_string(
                x,
                area.y + thumb,
                theme.glyph("┃", "#"),
                Style::default().fg(theme.accent),
            );
        }
    }
}
