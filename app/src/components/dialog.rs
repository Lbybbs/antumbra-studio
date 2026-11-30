/*
    SPDX-License-Identifier: AGPL-3.0-or-later
    SPDX-FileCopyrightText: 2025-2026 DiabloSat
    SPDX-FileCopyrightText: 2025-2026 Shomy
*/
#![allow(dead_code)]

use derive_builder::Builder;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::prelude::*;
use ratatui::widgets::{Block, BorderType, Borders, Paragraph, Wrap};
use strum_macros::AsRefStr;
use unicode_width::UnicodeWidthStr;

use crate::app::AppCtx;
use crate::components::Component;
use crate::components::ui;
use crate::themes::Theme;

#[derive(Clone, Copy, AsRefStr, Default)]
pub enum DialogType {
    #[strum(serialize = "错误")]
    Error,
    #[strum(serialize = "提示")]
    Info,
    #[strum(serialize = "确认")]
    #[default]
    Other,
}

pub struct DialogButton {
    pub title: String,
    pub action: Box<dyn FnMut() + Send>,
}

impl DialogButton {
    pub fn new<F>(title: &str, action: F) -> Self
    where
        F: FnMut() + Send + 'static,
    {
        Self { title: title.to_string(), action: Box::new(action) }
    }
}

impl Clone for DialogButton {
    fn clone(&self) -> Self {
        Self { title: self.title.clone(), action: Box::new(|| {}) }
    }
}

#[derive(Clone)]
pub struct DialogColors {
    pub title_color: Color,
    pub bg_color: Color,
}

impl DialogColors {
    pub const fn new(title_color: Color, bg_color: Color) -> Self {
        Self { title_color, bg_color }
    }
}

impl DialogBuilder {
    pub fn error(message: impl Into<String>, theme: &Theme) -> Self {
        let mut builder = Self::default();
        builder.dialog_type(DialogType::Error);
        builder.colors(DialogColors::new(theme.error, theme.surface));
        builder.message(message);
        builder
    }

    pub fn info(message: impl Into<String>, theme: &Theme) -> Self {
        let mut builder = Self::default();
        builder.dialog_type(DialogType::Info);
        builder.colors(DialogColors::new(theme.info, theme.surface));
        builder.message(message);
        builder
    }

    pub fn other(message: impl Into<String>, theme: &Theme) -> Self {
        let mut builder = Self::default();
        builder.dialog_type(DialogType::Other);
        builder.colors(DialogColors::new(theme.accent, theme.surface));
        builder.message(message);
        builder
    }
}

#[derive(Builder)]
pub struct Dialog {
    #[builder(default)]
    pub dialog_type: DialogType,
    #[builder(setter(into))]
    pub message: String,
    #[builder(default, setter(each = "button"))]
    pub buttons: Vec<DialogButton>,
    #[builder(default)]
    pub selected: usize,
    pub colors: DialogColors,
}

impl Dialog {
    pub fn press_selected(&mut self) {
        if let Some(button) = self.buttons.get_mut(self.selected) {
            (button.action)();
        }
    }

    pub const fn move_left(&mut self) {
        if self.selected > 0 {
            self.selected -= 1;
        }
    }

    pub const fn move_right(&mut self) {
        if self.selected + 1 < self.buttons.len() {
            self.selected += 1;
        }
    }

    /// Chooses a compact, content-aware size for the modal.
    pub fn suggested_size(&self, area: Rect) -> Rect {
        let text_width = UnicodeWidthStr::width(self.message.as_str()) as u16;
        let width = (text_width + 12).clamp(44, 76).min(area.width.saturating_sub(4));
        let inner = width.saturating_sub(8).max(1);
        let lines = text_width / inner + 1;
        let height = (lines + 7).clamp(9, 20).min(area.height.saturating_sub(2));

        ui::centered(area, width, height)
    }

    fn icon(&self, theme: &Theme) -> &'static str {
        match self.dialog_type {
            DialogType::Error => theme.glyph("✕", "x"),
            DialogType::Info => theme.glyph("i", "i"),
            DialogType::Other => theme.glyph("?", "?"),
        }
    }

    fn render_buttons(&self, area: Rect, buf: &mut Buffer, theme: &Theme) {
        if self.buttons.is_empty() || area.height == 0 {
            return;
        }

        let gap = 2u16;
        let widths: Vec<u16> = self
            .buttons
            .iter()
            .map(|b| UnicodeWidthStr::width(b.title.as_str()) as u16 + 4)
            .collect();

        let total: u16 = widths.iter().sum::<u16>() + gap * (self.buttons.len() as u16 - 1);
        let mut x = area.x + area.width.saturating_sub(total) / 2;
        let y = area.y;

        for (i, button) in self.buttons.iter().enumerate() {
            let width = widths[i];
            let selected = i == self.selected;

            let label = format!("  {}  ", button.title);
            let style = if selected {
                Style::default()
                    .bg(self.colors.title_color)
                    .fg(theme.background)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
                    .bg(theme.surface_alt)
                    .fg(theme.text_dim)
                    .add_modifier(Modifier::BOLD)
            };

            buf.set_string(x, y, &label, style);
            x += width + gap;
        }
    }
}

impl Component for Dialog {
    fn handle_key(&mut self, key: KeyEvent, _ctx: &mut AppCtx) -> bool {
        match key.code {
            KeyCode::Left | KeyCode::Char('h') => {
                self.move_left();
                true
            }
            KeyCode::Right | KeyCode::Char('l') => {
                self.move_right();
                true
            }
            KeyCode::Enter | KeyCode::Char(' ') => {
                self.press_selected();
                true
            }
            _ => false,
        }
    }

    fn render(&mut self, area: Rect, buf: &mut Buffer, theme: &Theme) {
        if area.width < 12 || area.height < 5 {
            return;
        }

        ui::clear_area(buf, area, Style::default().bg(self.colors.bg_color));

        let border_type = if theme.ascii { BorderType::Plain } else { BorderType::Rounded };
        let block = Block::default()
            .borders(Borders::ALL)
            .border_type(border_type)
            .border_style(Style::default().fg(self.colors.title_color))
            .title(Line::from(vec![
                Span::raw(" "),
                Span::styled(
                    self.dialog_type.as_ref().to_string(),
                    Style::default().fg(self.colors.title_color).add_modifier(Modifier::BOLD),
                ),
                Span::raw(" "),
            ]))
            .style(Style::default().bg(self.colors.bg_color));

        let inner = block.inner(area);
        block.render(area, buf);

        if inner.height < 3 {
            return;
        }

        let [message_area, button_area] =
            Layout::vertical([Constraint::Min(1), Constraint::Length(1)]).areas(Rect {
                x: inner.x + 2,
                y: inner.y + 1,
                width: inner.width.saturating_sub(4),
                height: inner.height.saturating_sub(2),
            });

        let message = vec![Line::from(vec![
            Span::styled(
                self.icon(theme).to_string(),
                Style::default().fg(self.colors.title_color).add_modifier(Modifier::BOLD),
            ),
            Span::raw("  "),
            Span::styled(self.message.clone(), Style::default().fg(theme.text)),
        ])];

        Paragraph::new(message)
            .wrap(Wrap { trim: true })
            .style(Style::default().bg(self.colors.bg_color))
            .render(message_area, buf);

        self.render_buttons(button_area, buf, theme);
    }
}
