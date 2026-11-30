/*
    SPDX-License-Identifier: AGPL-3.0-or-later
    SPDX-FileCopyrightText: 2026 Shomy
*/

use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Paragraph, Widget};

use crate::app::AppCtx;
use crate::components::{Component, FormField};
use crate::themes::Theme;

pub struct Toggle {
    enabled: bool,
}

impl Toggle {
    pub const fn new(enabled: bool) -> Self {
        Self { enabled }
    }

    pub const fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub const fn toggle(&mut self) {
        self.enabled = !self.enabled;
    }
}

impl Component for Toggle {
    fn handle_key(&mut self, key: KeyEvent, _ctx: &mut AppCtx) -> bool {
        match key.code {
            KeyCode::Char(' ') | KeyCode::Enter => {
                self.toggle();
                true
            }
            _ => false,
        }
    }

    fn render(&mut self, area: Rect, buf: &mut Buffer, theme: &Theme) {
        if area.height == 0 || area.width < 6 {
            return;
        }

        let (mark, label, color) = if self.enabled {
            (theme.glyph("◉", "(o)"), "已启用", theme.accent)
        } else {
            (theme.glyph("○", "( )"), "已关闭", theme.text_dim)
        };

        if area.height == 1 {
            crate::components::ui::clear_area(buf, area, Style::default().bg(theme.surface));
            let text = format!("{mark} {label}");
            Paragraph::new(Line::from(Span::styled(
                text,
                Style::default().fg(color).add_modifier(Modifier::BOLD),
            )))
            .alignment(ratatui::layout::Alignment::Right)
            .style(Style::default().bg(theme.surface))
            .render(area, buf);
            return;
        }

        if area.height < 3 {
            return;
        }

        crate::components::ui::clear_area(buf, area, Style::default().bg(theme.surface));

        let border_type = if theme.ascii { BorderType::Plain } else { BorderType::Rounded };

        let block = Block::default()
            .borders(Borders::ALL)
            .border_type(border_type)
            .border_style(Style::default().fg(if self.enabled {
                theme.accent
            } else {
                theme.border
            }))
            .style(Style::default().bg(theme.surface));

        let inner = block.inner(area);
        block.render(area, buf);

        let line = Line::from(vec![
            Span::styled(mark.to_string(), Style::default().fg(color).add_modifier(Modifier::BOLD)),
            Span::raw(" "),
            Span::styled(
                label,
                Style::default().fg(if self.enabled { theme.text } else { theme.text_dim }),
            ),
        ]);

        Paragraph::new(line).style(Style::default().bg(theme.surface)).render(inner, buf);
    }
}

impl FormField for Toggle {
    fn value(&self) -> String {
        if self.enabled { "true" } else { "false" }.to_string()
    }

    fn set_value(&mut self, value: &str) {
        self.enabled = matches!(value, "true" | "yes" | "1" | "on");
    }
}
