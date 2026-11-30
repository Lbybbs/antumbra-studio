/*
    SPDX-License-Identifier: AGPL-3.0-or-later
    SPDX-FileCopyrightText: 2026 Shomy
*/
#![allow(dead_code)]

use penumbra::activity::Activity;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use unicode_width::UnicodeWidthStr;

use crate::components::ui;
use crate::i18n;
use crate::themes::Theme;

pub trait ActivityExt {
    fn status(&self) -> &'static str;
    fn action(&self) -> &'static str;
    fn detail(&self) -> Option<String>;
    fn color(&self, theme: &Theme) -> Color;
}

impl ActivityExt for Activity {
    fn status(&self) -> &'static str {
        match self {
            Self::Idle => i18n::STATUS_READY,
            Self::UploadingDa => i18n::STATUS_CONNECTING,
            Self::Reading { .. } => i18n::STATUS_READING,
            Self::Flashing { .. } => i18n::STATUS_WRITING,
            Self::Erasing { .. } => i18n::STATUS_ERASING,
            _ => i18n::STATUS_BUSY,
        }
    }

    fn action(&self) -> &'static str {
        match self {
            Self::Idle => i18n::STATUS_READY,
            Self::UploadingDa => "上传 DA",
            Self::Reading { .. } => "读取",
            Self::Flashing { .. } => "写入",
            Self::Erasing { .. } => "擦除",
            _ => "处理中",
        }
    }

    fn detail(&self) -> Option<String> {
        let partition = match self {
            Self::Flashing { partition }
            | Self::Reading { partition }
            | Self::Erasing { partition } => partition,
            _ => return None,
        };

        Some(format!("{}「{}」", self.action(), partition))
    }

    fn color(&self, theme: &Theme) -> Color {
        match self {
            Self::Idle => theme.success,
            Self::Erasing { .. } => theme.error,
            Self::Flashing { .. } => theme.warning,
            _ => theme.info,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Badge {
    Disconnected,
    Connecting,
    Ready,
    Busy,
    Active(Activity),
}

impl Badge {
    pub fn from_activity(activity: &Activity, working: bool) -> Self {
        match activity {
            Activity::Idle if working => Self::Busy,
            Activity::Idle => Self::Ready,
            other => Self::Active(other.clone()),
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Disconnected => i18n::STATUS_DISCONNECTED,
            Self::Connecting => i18n::STATUS_CONNECTING,
            Self::Ready => i18n::STATUS_READY,
            Self::Busy => i18n::STATUS_BUSY,
            Self::Active(activity) => activity.status(),
        }
    }

    pub fn color(&self, theme: &Theme) -> Color {
        match self {
            Self::Disconnected => theme.muted,
            Self::Connecting | Self::Busy => theme.info,
            Self::Ready => theme.success,
            Self::Active(activity) => activity.color(theme),
        }
    }

    /// Whether the badge should animate.
    pub fn is_working(&self) -> bool {
        match self {
            Self::Disconnected | Self::Ready => false,
            Self::Connecting | Self::Busy => true,
            Self::Active(activity) => !matches!(activity, Activity::Idle),
        }
    }
}

/// A compact status chip: a colored dot (or spinner) followed by the label.
pub struct ActivityIndicator {
    badge: Badge,
    frame: usize,
}

impl ActivityIndicator {
    pub fn new(badge: Badge) -> Self {
        Self { badge, frame: 0 }
    }

    pub fn set_badge(&mut self, badge: Badge) {
        self.badge = badge;
    }

    pub fn tick(&mut self) {
        self.frame = self.frame.wrapping_add(1);
    }

    pub fn label(&self) -> &'static str {
        self.badge.label()
    }

    pub fn width(&self) -> u16 {
        // dot/spinner + space + label + trailing space
        UnicodeWidthStr::width(self.badge.label()) as u16 + 3
    }

    pub fn render(&self, area: Rect, buf: &mut Buffer, theme: &Theme) {
        if area.height == 0 || area.width == 0 {
            return;
        }

        let color = self.badge.color(theme);
        let mark = if self.badge.is_working() {
            ui::spinner(self.frame / 2, theme)
        } else {
            theme.glyph("●", "*")
        };

        let mut x = area.x;
        let mark_style = Style::default().fg(color).add_modifier(Modifier::BOLD);
        buf.set_string(x, area.y, mark.to_string(), mark_style);
        x += 1;

        let label = ui::truncate(self.badge.label(), area.width.saturating_sub(2));
        let label_width = UnicodeWidthStr::width(label.as_str()) as u16;

        if label_width > 0 && area.width > 2 {
            buf.set_string(
                x + 1,
                area.y,
                label,
                Style::default().fg(theme.text_dim).add_modifier(Modifier::BOLD),
            );
        }
    }
}
