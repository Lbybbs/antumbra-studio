/*
    SPDX-License-Identifier: AGPL-3.0-or-later
    SPDX-FileCopyrightText: 2026 Shomy
*/
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Clear, Paragraph, Widget};

use crate::app::AppCtx;
use crate::components::ui;
use crate::components::{Component, FormField};
use crate::themes::Theme;

#[derive(Clone, Debug)]
pub struct DropdownOption {
    pub label: String,
    pub value: String,
}

impl DropdownOption {
    pub fn new(label: impl Into<String>, value: impl Into<String>) -> Self {
        Self { label: label.into(), value: value.into() }
    }
}

pub struct Dropdown {
    label: String,
    options: Vec<DropdownOption>,
    selected: usize,
    open: bool,
}

impl Dropdown {
    pub fn new(label: impl Into<String>, options: Vec<DropdownOption>, selected: usize) -> Self {
        Self { label: label.into(), options, selected, open: false }
    }

    pub fn value(&self) -> &String {
        &self.options[self.selected].value
    }

    pub fn selected_label(&self) -> &String {
        &self.options[self.selected].label
    }

    pub const fn is_open(&self) -> bool {
        self.open
    }

    pub const fn set_selected(&mut self, idx: usize) {
        if idx < self.options.len() {
            self.selected = idx;
        }
    }

    pub fn set_by_value(&mut self, value: &str) {
        if let Some(index) = self.options.iter().position(|opt| opt.value == value) {
            self.selected = index;
        }
    }
}

impl Component for Dropdown {
    fn handle_key(&mut self, key: KeyEvent, _ctx: &mut AppCtx) -> bool {
        match key.code {
            KeyCode::Enter | KeyCode::Char(' ') => {
                self.open = !self.open;
                true
            }
            KeyCode::Up | KeyCode::Char('k') if self.open => {
                if self.selected > 0 {
                    self.selected -= 1;
                }
                true
            }
            KeyCode::Down | KeyCode::Char('j') if self.open => {
                if self.selected + 1 < self.options.len() {
                    self.selected += 1;
                }
                true
            }
            KeyCode::Esc if self.open => {
                self.open = false;
                true
            }
            _ => false,
        }
    }

    fn render(&mut self, area: Rect, buf: &mut Buffer, theme: &Theme) {
        if area.height == 0 || area.width < 4 {
            return;
        }

        let arrow = if self.open { theme.glyph("▴", "^") } else { theme.glyph("▾", "v") };

        let selected = self.options.get(self.selected).map(|o| o.label.clone()).unwrap_or_default();

        if area.height == 1 {
            crate::components::ui::clear_area(buf, area, Style::default().bg(theme.surface));
            let text =
                format!("{}  {}", ui::truncate(&selected, area.width.saturating_sub(3)), arrow);
            Paragraph::new(Line::from(Span::styled(
                text,
                Style::default()
                    .fg(if self.open { theme.accent } else { theme.text })
                    .add_modifier(Modifier::BOLD),
            )))
            .alignment(ratatui::layout::Alignment::Right)
            .style(Style::default().bg(theme.surface))
            .render(area, buf);
            return;
        }

        if area.height < 3 {
            return;
        }

        ui::clear_area(buf, area, Style::default().bg(theme.surface));

        let border_type = if theme.ascii { BorderType::Plain } else { BorderType::Rounded };
        let border_color = if self.open { theme.accent } else { theme.border };

        let block = Block::default()
            .borders(Borders::ALL)
            .border_type(border_type)
            .border_style(Style::default().fg(border_color))
            .style(Style::default().bg(theme.surface));

        let inner = block.inner(area);
        block.render(area, buf);

        let [text_area, arrow_area] =
            Layout::horizontal([Constraint::Min(4), Constraint::Length(2)]).areas(inner);

        Paragraph::new(Line::from(Span::styled(
            ui::truncate(&selected, text_area.width),
            Style::default().fg(theme.text),
        )))
        .style(Style::default().bg(theme.surface))
        .render(text_area, buf);

        Paragraph::new(Line::from(Span::styled(
            arrow.to_string(),
            Style::default().fg(if self.open { theme.accent } else { theme.text_dim }),
        )))
        .style(Style::default().bg(theme.surface))
        .render(arrow_area, buf);
    }

    fn render_overlay(&mut self, area: Rect, buf: &mut Buffer, theme: &Theme) {
        if !self.open || area.width < 4 {
            return;
        }

        let visible = self.options.len().min(8) as u16;
        let list_height = visible + 2;
        let available_below = buf.area.height.saturating_sub(area.y + area.height);

        let y = if available_below >= list_height {
            area.y + area.height
        } else {
            area.y.saturating_sub(list_height)
        };

        let list_area = Rect { x: area.x, y, width: area.width, height: list_height };

        Clear.render(list_area, buf);

        let border_type = if theme.ascii { BorderType::Plain } else { BorderType::Rounded };
        let block = Block::default()
            .borders(Borders::ALL)
            .border_type(border_type)
            .border_style(Style::default().fg(theme.accent))
            .style(Style::default().bg(theme.surface_alt));

        let inner = block.inner(list_area);
        block.render(list_area, buf);

        let offset = if self.selected >= visible as usize {
            self.selected + 1 - visible as usize
        } else {
            0
        };

        for (row, (idx, option)) in
            self.options.iter().enumerate().skip(offset).take(visible as usize).enumerate()
        {
            let y = inner.y + row as u16;
            if y >= inner.y + inner.height {
                break;
            }

            let selected = idx == self.selected;
            let row_area = Rect { x: inner.x, y, width: inner.width, height: 1 };

            if selected {
                buf.set_style(row_area, Style::default().bg(theme.accent_soft));
                buf.set_string(
                    inner.x,
                    y,
                    theme.glyph("▎", "|"),
                    Style::default().fg(theme.accent).bg(theme.accent_soft),
                );
            }

            Paragraph::new(Line::from(Span::styled(
                ui::truncate(&option.label, inner.width.saturating_sub(2)),
                if selected {
                    Style::default().fg(theme.accent).add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(theme.text)
                },
            )))
            .style(Style::default().bg(if selected {
                theme.accent_soft
            } else {
                theme.surface_alt
            }))
            .render(
                Rect { x: inner.x + 2, y, width: inner.width.saturating_sub(2), height: 1 },
                buf,
            );
        }
    }
}

impl FormField for Dropdown {
    fn value(&self) -> String {
        self.value().clone()
    }

    fn set_value(&mut self, value: &str) {
        self.set_by_value(value);
    }

    fn is_focused(&self) -> bool {
        self.open
    }
}
