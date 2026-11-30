/*
    SPDX-License-Identifier: AGPL-3.0-or-later
    SPDX-FileCopyrightText: 2025-2026 Shomy
*/
use std::time::{Duration, Instant};

use human_bytes::human_bytes;
use ratatui::layout::{Alignment, Constraint, Layout};
use ratatui::prelude::{Buffer, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, WidgetRef};
use unicode_width::UnicodeWidthStr;

use crate::app::AppCtx;
use crate::components::Component;
use crate::components::ui;
use crate::i18n;
use crate::themes::Theme;

#[derive(Debug, Clone)]
pub enum ProgressMode {
    Idle,
    Active,
    Finished { since: Instant },
}

pub struct ProgressBar {
    mode: ProgressMode,
    total_bytes: u64,
    written_bytes: u64,
    /// Smoothed value used for drawing, so the meter eases towards the real
    /// one instead of jumping on every chunk.
    displayed: f64,
    message: String,
    start_time: Option<Instant>,
}

impl ProgressBar {
    const FINISH_MESSAGE_TIMEOUT: Duration = Duration::from_secs(10);

    pub fn new() -> Self {
        Self {
            mode: ProgressMode::Idle,
            total_bytes: 0,
            written_bytes: 0,
            displayed: 0.0,
            message: String::from(i18n::IDLE_OPERATION),
            start_time: None,
        }
    }

    pub fn start(&mut self, total_bytes: u64, message: impl Into<String>) {
        self.mode = ProgressMode::Active;
        self.total_bytes = total_bytes;
        self.written_bytes = 0;
        self.displayed = 0.0;
        self.message = message.into();
        self.start_time = Some(Instant::now());
    }

    pub fn set_written(&mut self, bytes: u64) {
        if matches!(self.mode, ProgressMode::Active) {
            self.written_bytes = bytes.min(self.total_bytes);
        }
    }

    pub const fn set_total(&mut self, total_bytes: u64) {
        if matches!(self.mode, ProgressMode::Active) {
            self.total_bytes = total_bytes;
        }
    }

    pub fn set_message(&mut self, message: impl Into<String>) {
        if matches!(self.mode, ProgressMode::Active) {
            self.message = message.into();
        }
    }

    pub const fn is_active(&self) -> bool {
        matches!(self.mode, ProgressMode::Active)
    }

    pub fn finish(&mut self, message: impl Into<String>) {
        self.mode = ProgressMode::Finished { since: Instant::now() };
        self.total_bytes = 0;
        self.written_bytes = 0;
        self.displayed = 0.0;
        self.message = message.into();
        self.start_time = None;
    }

    /// Used by the snapshot renderer to show a mid-flight operation.
    #[doc(hidden)]
    pub fn set_displayed(&mut self, value: f64, elapsed_secs: u64) {
        self.displayed = value;
        self.start_time = Some(Instant::now() - Duration::from_secs(elapsed_secs));
    }

    pub fn reset(&mut self) {
        self.mode = ProgressMode::Idle;
        self.total_bytes = 0;
        self.written_bytes = 0;
        self.displayed = 0.0;
        self.message = String::from(i18n::IDLE_OPERATION);
        self.start_time = None;
    }

    fn ratio(&self) -> f64 {
        if self.total_bytes == 0 {
            0.0
        } else {
            (self.displayed / self.total_bytes as f64).clamp(0.0, 1.0)
        }
    }

    fn speed(&self) -> f64 {
        self.start_time.map_or(0.0, |start| {
            let elapsed = start.elapsed().as_secs_f64();
            if elapsed > 0.0 { self.written_bytes as f64 / elapsed } else { 0.0 }
        })
    }

    fn eta(&self) -> Option<Duration> {
        let speed = self.speed();
        if speed <= 0.0 {
            return None;
        }

        let remaining = self.total_bytes.saturating_sub(self.written_bytes);
        if remaining == 0 {
            return Some(Duration::ZERO);
        }

        Some(Duration::from_secs_f64(remaining as f64 / speed))
    }
}

impl Default for ProgressBar {
    fn default() -> Self {
        Self::new()
    }
}

impl Component for ProgressBar {
    fn tick(&mut self, _ctx: &mut AppCtx) {
        if matches!(self.mode, ProgressMode::Active) {
            let target = self.written_bytes as f64;
            if self.displayed < target {
                self.displayed += (target - self.displayed) * 0.25;
                if target - self.displayed < 512.0 {
                    self.displayed = target;
                }
            } else if self.displayed > target {
                self.displayed = target;
            }
        }

        if let ProgressMode::Finished { since } = self.mode
            && since.elapsed() >= Self::FINISH_MESSAGE_TIMEOUT
        {
            self.reset();
        }
    }

    fn render(&mut self, area: Rect, buf: &mut Buffer, theme: &Theme) {
        if area.height == 0 || area.width == 0 {
            return;
        }

        match self.mode {
            ProgressMode::Idle => {
                let line = Line::from(vec![
                    Span::styled(theme.glyph("○", "-").to_string(), theme.style_muted()),
                    Span::raw(" "),
                    Span::styled(self.message.clone(), theme.style_muted()),
                ]);
                Paragraph::new(line).render_ref(area, buf);
            }

            ProgressMode::Finished { .. } => {
                let line = Line::from(vec![
                    Span::styled(
                        theme.glyph("✓", "+").to_string(),
                        Style::default().fg(theme.success).add_modifier(Modifier::BOLD),
                    ),
                    Span::raw(" "),
                    Span::styled(self.message.clone(), Style::default().fg(theme.success)),
                ]);
                Paragraph::new(line).render_ref(area, buf);
            }

            ProgressMode::Active => {
                let [top, bottom] =
                    Layout::vertical([Constraint::Length(1), Constraint::Length(1)]).areas(area);

                let percent = (self.ratio() * 100.0).round() as u8;
                let written = human_bytes(self.displayed as f64);
                let total = human_bytes(self.total_bytes as f64);
                let speed = human_bytes(self.speed());

                let eta = match self.eta() {
                    Some(d) if d.as_secs() > 0 => {
                        format!("剩余 {:02}:{:02}", d.as_secs() / 60, d.as_secs() % 60)
                    }
                    Some(_) => "剩余 00:00".to_string(),
                    None => String::new(),
                };

                let stats = if eta.is_empty() {
                    format!("{written} / {total}   {speed}/s   {percent}%")
                } else {
                    format!("{written} / {total}   {speed}/s   {percent}%   {eta}")
                };
                let stats_width = (UnicodeWidthStr::width(stats.as_str()) as u16).min(top.width);

                let [msg_area, stats_area] =
                    Layout::horizontal([Constraint::Min(0), Constraint::Length(stats_width)])
                        .areas(top);

                let message = ui::truncate(&self.message, msg_area.width.saturating_sub(2));
                Paragraph::new(Line::from(vec![
                    Span::styled(
                        theme.glyph("◐", "*").to_string(),
                        Style::default().fg(theme.accent).add_modifier(Modifier::BOLD),
                    ),
                    Span::raw(" "),
                    Span::styled(message, Style::default().fg(theme.text)),
                ]))
                .render_ref(msg_area, buf);

                Paragraph::new(Line::from(Span::styled(
                    stats,
                    Style::default().fg(theme.text_dim),
                )))
                .alignment(Alignment::Right)
                .render_ref(stats_area, buf);

                let gauge_width = bottom.width.saturating_sub(1);
                let (filled, rest) = ui::meter(self.ratio(), gauge_width, theme);

                Paragraph::new(Line::from(vec![
                    Span::styled(
                        filled,
                        Style::default().fg(theme.accent).add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(rest, Style::default().fg(theme.border)),
                ]))
                .render_ref(bottom, buf);
            }
        }
    }
}
