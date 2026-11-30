/*
    SPDX-License-Identifier: AGPL-3.0-or-later
    SPDX-FileCopyrightText: 2026 Shomy
*/
#![allow(dead_code)]

use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::prelude::*;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};

use crate::app::AppCtx;
use crate::components::FormField;
use crate::components::layout::get_scrollable_rect;
use crate::components::ui::{self, Shell};
use crate::i18n;
use crate::themes::Theme;

type OnChangeCallback = Box<dyn Fn(&mut AppCtx, &str, &str) + Send + Sync>;

pub struct FormItem<F: FormField> {
    pub id: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub field: F,
}

impl<F: FormField> FormItem<F> {
    pub const fn new(
        id: &'static str,
        label: &'static str,
        description: &'static str,
        field: F,
    ) -> Self {
        Self { id, label, description, field }
    }
}

pub struct FormSection<F: FormField> {
    pub title: &'static str,
    pub items: Vec<FormItem<F>>,
}

impl<F: FormField> FormSection<F> {
    pub const fn new(title: &'static str, items: Vec<FormItem<F>>) -> Self {
        Self { title, items }
    }
}

pub struct FormPage<F: FormField> {
    sections: Vec<FormSection<F>>,
    selected_idx: usize,
    scroll_y: u16,
    on_change: Option<OnChangeCallback>,
}

impl<F: FormField> FormPage<F> {
    const ROW_HEIGHT: u16 = 2;
    const SECTION_GAP: u16 = 1;

    pub fn new(sections: Vec<FormSection<F>>) -> Self {
        Self { sections, selected_idx: 0, scroll_y: 0, on_change: None }
    }

    pub fn with_on_change<G>(mut self, callback: G) -> Self
    where
        G: Fn(&mut AppCtx, &str, &str) + Send + Sync + 'static,
    {
        self.on_change = Some(Box::new(callback));
        self
    }

    pub fn total_items(&self) -> usize {
        self.sections.iter().map(|s| s.items.len()).sum()
    }

    fn get_item_mut(&mut self, index: usize) -> Option<&mut FormItem<F>> {
        let mut current = 0;
        for section in &mut self.sections {
            if index < current + section.items.len() {
                return Some(&mut section.items[index - current]);
            }
            current += section.items.len();
        }
        None
    }

    fn get_item(&self, index: usize) -> Option<&FormItem<F>> {
        let mut current = 0;
        for section in &self.sections {
            if index < current + section.items.len() {
                return Some(&section.items[index - current]);
            }
            current += section.items.len();
        }
        None
    }

    pub fn next_field(&mut self) {
        let total = self.total_items();
        if self.selected_idx < total {
            self.selected_idx += 1;
        }
    }

    pub const fn previous_field(&mut self) {
        if self.selected_idx > 0 {
            self.selected_idx -= 1;
        }
    }

    pub fn selected_item_mut(&mut self) -> Option<&mut FormItem<F>> {
        self.get_item_mut(self.selected_idx)
    }

    pub fn selected_item(&self) -> Option<&FormItem<F>> {
        self.get_item(self.selected_idx)
    }

    pub const fn selected_index(&self) -> usize {
        self.selected_idx
    }

    pub const fn set_selected_index(&mut self, idx: usize) {
        self.selected_idx = idx;
    }

    pub fn sections(&self) -> &[FormSection<F>] {
        &self.sections
    }

    pub fn sections_mut(&mut self) -> &mut [FormSection<F>] {
        &mut self.sections
    }

    /// Draws the application chrome plus the settings form.
    pub fn render_form(
        &mut self,
        area: Rect,
        buf: &mut Buffer,
        theme: &Theme,
        title: &str,
        help_text: &str,
    ) {
        let body = ui::render_shell(area, buf, theme, Shell::new(title, help_text));
        self.render_body(body, buf, theme);
    }

    /// Draws only the form, inside an already prepared area.
    pub fn render_body(&mut self, content_area: Rect, buf: &mut Buffer, theme: &Theme) {
        if content_area.height < 5 {
            return;
        }

        let column_width = content_area.width.saturating_sub(8).min(92);
        let list_center = Rect {
            x: content_area.x + (content_area.width.saturating_sub(column_width)) / 2,
            y: content_area.y + 1,
            width: column_width,
            height: content_area.height.saturating_sub(2),
        };

        let total_items = self.total_items();

        // Locate the selected row so it can be scrolled into view.
        let mut target_top = 0u16;
        let mut target_bottom = 0u16;
        let mut global_idx = 0;
        let mut v_y = 0u16;

        for section in &self.sections {
            let section_height = section.items.len() as u16 * Self::ROW_HEIGHT + 2;
            let inner_v_y = v_y.saturating_add(1);

            for local_idx in 0..section.items.len() {
                let item_v_y = inner_v_y + (local_idx as u16 * Self::ROW_HEIGHT);
                if global_idx == self.selected_index() {
                    target_top = item_v_y;
                    target_bottom = item_v_y.saturating_add(Self::ROW_HEIGHT);
                }
                global_idx += 1;
            }
            v_y += section_height + Self::SECTION_GAP;
        }

        let back_v_y = v_y;
        let back_height = 2u16;
        if self.selected_idx == total_items {
            target_top = back_v_y;
            target_bottom = back_v_y + back_height;
        }

        v_y += back_height;
        let total_v_height = v_y;

        let visible_height = list_center.height;
        if target_bottom > self.scroll_y + visible_height {
            self.scroll_y = target_bottom.saturating_sub(visible_height);
        }
        if target_top < self.scroll_y {
            self.scroll_y = target_top;
        }
        let max_scroll = total_v_height.saturating_sub(visible_height);
        self.scroll_y = self.scroll_y.min(max_scroll);

        // Center the form vertically when everything fits.
        let mut list_center = list_center;
        if total_v_height < list_center.height {
            let offset = (list_center.height - total_v_height) / 2;
            list_center.y += offset;
            list_center.height -= offset;
        }

        let scroll_y = self.scroll_y;

        global_idx = 0;
        let mut current_v_y = 0u16;

        for section in &mut self.sections {
            let section_height = section.items.len() as u16 * Self::ROW_HEIGHT + 2;

            let section_rect = get_scrollable_rect(
                current_v_y,
                section_height,
                list_center.x,
                list_center.width,
                scroll_y,
                list_center,
            );

            if section_rect.height == section_height && section_rect.width > 0 {
                ui::draw_panel(buf, section_rect, section.title, false, theme);
            }

            let inner_v_y = current_v_y.saturating_add(1);
            let inner_x = list_center.x.saturating_add(2);
            let inner_width = list_center.width.saturating_sub(4);

            for (local_idx, item) in section.items.iter_mut().enumerate() {
                let active = global_idx == self.selected_idx;
                let item_v_y = inner_v_y + (local_idx as u16 * Self::ROW_HEIGHT);
                let item_area = get_scrollable_rect(
                    item_v_y,
                    Self::ROW_HEIGHT,
                    inner_x,
                    inner_width,
                    scroll_y,
                    list_center,
                );

                if item_area.height == Self::ROW_HEIGHT && item_area.width > 8 {
                    Self::render_item(item, item_area, active, buf, theme);
                }

                global_idx += 1;
            }

            current_v_y += section_height + Self::SECTION_GAP;
        }

        // Second pass so dropdown overlays sit above the neighbours.
        current_v_y = 0;
        for section in &mut self.sections {
            let inner_v_y = current_v_y.saturating_add(1);

            for (local_idx, item) in section.items.iter_mut().enumerate() {
                let item_v_y = inner_v_y + (local_idx as u16 * Self::ROW_HEIGHT);
                let item_area = get_scrollable_rect(
                    item_v_y,
                    Self::ROW_HEIGHT,
                    list_center.x.saturating_add(2),
                    list_center.width.saturating_sub(4),
                    scroll_y,
                    list_center,
                );

                if item_area.height == Self::ROW_HEIGHT && item_area.width > 8 {
                    let value_width = Self::value_width(item_area.width);
                    let field_area = Rect {
                        x: item_area.x + item_area.width.saturating_sub(value_width),
                        y: item_area.y,
                        width: value_width,
                        height: 1,
                    };
                    item.field.render_overlay(field_area, buf, theme);
                }
            }

            current_v_y += section.items.len() as u16 * Self::ROW_HEIGHT + 2 + Self::SECTION_GAP;
        }

        // Back button.
        let back_area = get_scrollable_rect(
            back_v_y,
            back_height,
            list_center.x,
            list_center.width,
            scroll_y,
            list_center,
        );

        if back_area.height > 0 && back_area.width > 0 {
            let selected = self.selected_idx == total_items;
            let style = if selected { theme.style_chip() } else { theme.style_muted_bold() };

            let line = Line::from(vec![
                Span::styled(format!("  {}  ", i18n::BACK), style),
                if selected {
                    Span::styled(" [Enter]", theme.style_faint())
                } else {
                    Span::raw("")
                },
            ]);

            Paragraph::new(line)
                .alignment(Alignment::Center)
                .style(Style::default().bg(theme.background))
                .render(back_area, buf);
        }

        self.render_scrollbar(list_center, buf, theme, total_v_height);
    }

    fn value_width(width: u16) -> u16 {
        (width * 42 / 100).clamp(16, 42).min(width.saturating_sub(10))
    }

    fn render_item(
        item: &mut FormItem<F>,
        area: Rect,
        active: bool,
        buf: &mut Buffer,
        theme: &Theme,
    ) {
        let [label_row, desc_row] =
            Layout::vertical([Constraint::Length(1), Constraint::Length(1)]).areas(area);

        ui::clear_area(
            buf,
            label_row,
            Style::default().bg(if active { theme.surface_alt } else { theme.surface }),
        );
        ui::clear_area(buf, desc_row, Style::default().bg(theme.surface));

        if active {
            buf.set_style(label_row, theme.style_selected());
            buf.set_string(
                label_row.x.saturating_sub(1),
                label_row.y,
                theme.glyph("▎", "|"),
                Style::default().fg(theme.accent).bg(theme.surface_alt),
            );
        }

        let value_width = Self::value_width(label_row.width);
        let [label_area, value_area] =
            Layout::horizontal([Constraint::Min(10), Constraint::Length(value_width)])
                .areas(label_row);

        let label_style = if active {
            Style::default().fg(theme.accent).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(theme.text)
        };

        Paragraph::new(Line::from(Span::styled(
            ui::truncate(item.label, label_area.width),
            label_style,
        )))
        .style(Style::default().bg(if active { theme.surface_alt } else { theme.surface }))
        .render(label_area, buf);

        item.field.render(value_area, buf, theme);

        let desc_area = Rect {
            x: desc_row.x + 2,
            y: desc_row.y,
            width: desc_row.width.saturating_sub(2),
            height: 1,
        };

        Paragraph::new(Line::from(Span::styled(
            ui::truncate(item.description, desc_area.width),
            Style::default().fg(theme.muted),
        )))
        .style(Style::default().bg(theme.surface))
        .render(desc_area, buf);
    }

    fn render_scrollbar(&self, area: Rect, buf: &mut Buffer, theme: &Theme, total_height: u16) {
        if total_height <= area.height || area.width == 0 {
            return;
        }

        let x = area.x + area.width - 1;

        for y in area.y..area.y + area.height {
            buf.set_string(x, y, theme.glyph("│", "|"), Style::default().fg(theme.border));
        }

        let thumb = (self.scroll_y * area.height / total_height) as u16;
        buf.set_string(
            x,
            area.y + thumb.min(area.height.saturating_sub(1)),
            theme.glyph("┃", "#"),
            Style::default().fg(theme.accent),
        );
    }

    pub fn handle_form_input(&mut self, ctx: &mut AppCtx, key: KeyEvent) -> bool {
        let total = self.total_items();

        if let Some(item) = self.get_item_mut(self.selected_idx)
            && item.field.is_focused()
        {
            let was_focused = item.field.is_focused();
            let handled = item.field.handle_key(key, ctx);
            if handled && was_focused && !item.field.is_focused() {
                let id = item.id;
                let value = item.field.value();
                let on_change = self.on_change.as_ref();
                if let Some(cb) = on_change {
                    cb(ctx, id, &value);
                }
            }
            return true;
        }

        match key.code {
            KeyCode::Up if self.selected_idx > 0 => {
                self.selected_idx -= 1;
                true
            }
            KeyCode::Down if self.selected_idx < total => {
                self.selected_idx += 1;
                true
            }
            KeyCode::Tab => {
                self.next_field();
                true
            }
            KeyCode::BackTab => {
                self.previous_field();
                true
            }
            _ => {
                if let Some(item) = self.get_item_mut(self.selected_idx)
                    && item.field.handle_key(key, ctx)
                {
                    if !item.field.is_focused() {
                        let id = item.id;
                        let value = item.field.value();
                        let on_change = self.on_change.as_ref();
                        if let Some(cb) = on_change {
                            cb(ctx, id, &value);
                        }
                    }
                    return true;
                }
                false
            }
        }
    }
}
