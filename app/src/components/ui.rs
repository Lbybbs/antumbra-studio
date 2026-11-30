/*
    SPDX-License-Identifier: AGPL-3.0-or-later
    SPDX-FileCopyrightText: 2026 Shomy
*/

//! Small, reusable drawing helpers shared by every page.
//!
//! The goal is that pages describe *what* they show, while this module owns
//! *how* it looks: rounded panels, keycap hints, status chips and the thin
//! progress meter.

use ratatui::buffer::Buffer;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Paragraph, Widget};
use unicode_width::UnicodeWidthChar;
use unicode_width::UnicodeWidthStr;

use crate::themes::Theme;

/// Height of the application header (one content row + one hairline).
pub const HEADER_HEIGHT: u16 = 2;
/// Height of the application status bar (one hairline + one content row).
pub const STATUS_HEIGHT: u16 = 2;

/* ------------------------------------------------------------------ */
/* Panels                                                              */
/* ------------------------------------------------------------------ */

/// Draws a panel after wiping the area, so background decorations (stars)
/// never bleed through card content. Returns the inner content rect.
pub fn draw_panel(buf: &mut Buffer, area: Rect, title: &str, focused: bool, theme: &Theme) -> Rect {
    clear_area(buf, area, Style::default().bg(theme.surface));
    let block = panel(title, focused, theme);
    let inner = block.inner(area);
    block.render(area, buf);
    inner
}

pub fn panel(title: &str, focused: bool, theme: &Theme) -> Block<'static> {
    let border_type = if theme.ascii { BorderType::Plain } else { BorderType::Rounded };

    Block::default()
        .borders(Borders::ALL)
        .border_type(border_type)
        .border_style(theme.style_border(focused))
        .title(Line::from(panel_title(title, focused, theme)))
        .style(Style::default().bg(theme.surface))
}

pub fn panel_title(title: &str, focused: bool, theme: &Theme) -> Vec<Span<'static>> {
    let color = if focused { theme.accent } else { theme.text_dim };

    vec![
        Span::raw(" "),
        Span::styled(title.to_string(), Style::default().fg(color).add_modifier(Modifier::BOLD)),
        Span::raw(" "),
    ]
}

/* ------------------------------------------------------------------ */
/* Marks, chips and badges                                             */
/* ------------------------------------------------------------------ */

pub fn dot(color: Color, theme: &Theme) -> Span<'static> {
    Span::styled(theme.glyph("●", "*").to_string(), Style::default().fg(color))
}

pub fn brand_mark(theme: &Theme) -> Span<'static> {
    Span::styled(theme.glyph("◐", "o").to_string(), Style::default().fg(theme.accent))
}

/// A soft filled chip, e.g. the connection type.
pub fn chip(label: &str, color: Color, theme: &Theme) -> Span<'static> {
    Span::styled(
        format!(" {label} "),
        Style::default().bg(theme.accent_soft).fg(color).add_modifier(Modifier::BOLD),
    )
}

/// Same as [`chip`] but with a neutral background, used for metadata.
pub fn tag(label: &str, color: Color, theme: &Theme) -> Span<'static> {
    Span::styled(
        format!(" {label} "),
        Style::default().bg(theme.surface_alt).fg(color).add_modifier(Modifier::BOLD),
    )
}

/// A keycap like ` ⏎ ` rendered from the `[key]` syntax used in hints.
pub fn keycap(key: &str, theme: &Theme) -> Span<'static> {
    Span::styled(format!(" {key} "), theme.style_key())
}

pub fn separator(theme: &Theme) -> Span<'static> {
    Span::styled(theme.glyph(" · ", " | ").to_string(), theme.style_faint())
}

/* ------------------------------------------------------------------ */
/* Hints                                                               */
/* ------------------------------------------------------------------ */

/// Turns `"[↑/↓] 导航   •   [Enter] 选择"` into keycaps plus dimmed labels.
pub fn hint_spans(text: &str, theme: &Theme) -> Vec<Span<'static>> {
    let mut spans: Vec<Span<'static>> = Vec::new();
    let mut text_buf = String::new();
    let mut chars = text.chars();

    fn flush(spans: &mut Vec<Span<'static>>, text_buf: &mut String, theme: &Theme) {
        let trimmed = text_buf.trim();
        if !trimmed.is_empty() {
            spans.push(Span::styled(trimmed.to_string(), theme.style_faint()));
        }
        text_buf.clear();
    }

    while let Some(c) = chars.next() {
        match c {
            '[' => {
                flush(&mut spans, &mut text_buf, theme);
                let mut key = String::new();
                for inner in chars.by_ref() {
                    if inner == ']' {
                        break;
                    }
                    key.push(inner);
                }
                if !spans.is_empty() {
                    spans.push(Span::raw(" "));
                }
                spans.push(keycap(&key, theme));
            }
            '•' | '·' | '|' => {
                flush(&mut spans, &mut text_buf, theme);
                spans.push(separator(theme));
            }
            _ => text_buf.push(c),
        }
    }

    flush(&mut spans, &mut text_buf, theme);
    spans
}

pub fn hint_line(text: &str, theme: &Theme) -> Line<'static> {
    Line::from(hint_spans(text, theme))
}

/* ------------------------------------------------------------------ */
/* Meter                                                               */
/* ------------------------------------------------------------------ */

/// Thin progress meter. Returns the filled and remaining halves separately so
/// callers can color them differently.
pub fn meter(ratio: f64, width: u16, theme: &Theme) -> (String, String) {
    let width = width as usize;
    if width == 0 {
        return (String::new(), String::new());
    }

    let ratio = ratio.clamp(0.0, 1.0);
    let filled = ((ratio * width as f64).round() as usize).min(width);
    let (on, off) = if theme.ascii { ("#", "-") } else { ("━", "─") };

    (on.repeat(filled), off.repeat(width - filled))
}

/// A full-width hairline.
pub fn hairline(theme: &Theme) -> Span<'static> {
    Span::styled(theme.glyph("─", "-").to_string(), Style::default().fg(theme.border))
}

pub fn draw_hairline(buf: &mut Buffer, area: Rect, theme: &Theme) {
    if area.height == 0 || area.width == 0 {
        return;
    }

    let line = hairline(theme).content.repeat(area.width as usize);
    buf.set_string(area.x, area.y, line, Style::default().fg(theme.border));
}

/// Fills a rectangle with the theme backdrop and clears any stale glyphs.
pub fn clear_area(buf: &mut Buffer, area: Rect, style: Style) {
    for y in area.y..area.y + area.height {
        for x in area.x..area.x + area.width {
            if let Some(cell) = buf.cell_mut((x, y)) {
                cell.reset();
                cell.set_style(style);
            }
        }
    }
}

/// Darkens the whole buffer so a modal stands out while the page stays visible.
pub fn dim_backdrop(buf: &mut Buffer, theme: &Theme, factor: f32) {
    let area = buf.area;
    let backdrop = match theme.background {
        Color::Rgb(r, g, b) => (r, g, b),
        _ => (0, 0, 0),
    };

    for y in area.y..area.y + area.height {
        for x in area.x..area.x + area.width {
            if let Some(cell) = buf.cell_mut((x, y)) {
                if let Color::Rgb(r, g, b) = cell.fg {
                    cell.set_fg(Color::Rgb(
                        blend(r, backdrop.0, factor),
                        blend(g, backdrop.1, factor),
                        blend(b, backdrop.2, factor),
                    ));
                }
                if let Color::Rgb(r, g, b) = cell.bg {
                    cell.set_bg(Color::Rgb(
                        blend(r, backdrop.0, factor * 0.7),
                        blend(g, backdrop.1, factor * 0.7),
                        blend(b, backdrop.2, factor * 0.7),
                    ));
                }
            }
        }
    }
}

fn blend(value: u8, towards: u8, factor: f32) -> u8 {
    let value = f32::from(value);
    let towards = f32::from(towards);
    (value + (towards - value) * factor.clamp(0.0, 1.0)).round() as u8
}

pub fn hline(width: u16, theme: &Theme) -> String {
    theme.glyph("─", "-").repeat(width as usize)
}

/* ------------------------------------------------------------------ */
/* Text helpers                                                        */
/* ------------------------------------------------------------------ */

/// Truncates to `max` terminal cells, appending an ellipsis when needed.
pub fn truncate(text: &str, max: u16) -> String {
    let max = max as usize;
    if max == 0 {
        return String::new();
    }

    if UnicodeWidthStr::width(text) <= max {
        return text.to_string();
    }

    let mut out = String::new();
    let mut width = 0;
    for c in text.chars() {
        let w = c.width().unwrap_or(0);
        if width + w > max.saturating_sub(1) {
            break;
        }
        out.push(c);
        width += w;
    }
    out.push('…');
    out
}

/// Pads `text` with spaces until it occupies exactly `width` cells.
pub fn pad_right(text: &str, width: u16) -> String {
    let used = UnicodeWidthStr::width(text);
    if used >= width as usize {
        return truncate(text, width);
    }
    format!("{text}{}", " ".repeat(width as usize - used))
}

/// Pads `text` on the left so it is right aligned inside `width` cells.
pub fn pad_left(text: &str, width: u16) -> String {
    let used = UnicodeWidthStr::width(text);
    if used >= width as usize {
        return truncate(text, width);
    }
    format!("{}{text}", " ".repeat(width as usize - used))
}

/* ------------------------------------------------------------------ */
/* Application shell                                                   */
/* ------------------------------------------------------------------ */

pub struct Shell<'a> {
    pub subtitle: &'a str,
    pub right: Vec<Span<'static>>,
    pub hints: &'a str,
    pub footer_left: Vec<Span<'static>>,
}

impl<'a> Shell<'a> {
    pub fn new(subtitle: &'a str, hints: &'a str) -> Self {
        Self { subtitle, right: Vec::new(), hints, footer_left: Vec::new() }
    }

    pub fn with_right(mut self, right: Vec<Span<'static>>) -> Self {
        self.right = right;
        self
    }

    pub fn with_footer(mut self, left: Vec<Span<'static>>) -> Self {
        self.footer_left = left;
        self
    }
}

/// Draws the application chrome (header + status bar) and returns the area
/// left for page content.
pub fn render_shell(area: Rect, buf: &mut Buffer, theme: &Theme, shell: Shell<'_>) -> Rect {
    if area.height < HEADER_HEIGHT + STATUS_HEIGHT + 3 {
        return area;
    }

    let header_area = Rect { x: area.x, y: area.y, width: area.width, height: 1 };
    let header_rule = Rect { x: area.x, y: area.y + 1, width: area.width, height: 1 };
    let footer_rule = Rect { x: area.x, y: area.y + area.height - 2, width: area.width, height: 1 };
    let footer_area = Rect { x: area.x, y: area.y + area.height - 1, width: area.width, height: 1 };

    let body = Rect {
        x: area.x,
        y: area.y + HEADER_HEIGHT,
        width: area.width,
        height: area.height - HEADER_HEIGHT - STATUS_HEIGHT,
    };

    // ---- header -----------------------------------------------------
    clear_area(buf, header_area, Style::default().bg(theme.background));
    clear_area(buf, header_rule, Style::default().bg(theme.background));
    clear_area(buf, footer_rule, Style::default().bg(theme.background));
    clear_area(buf, footer_area, Style::default().bg(theme.background));

    let mut left = vec![
        Span::raw(" "),
        brand_mark(theme),
        Span::raw(" "),
        Span::styled(
            crate::i18n::APP_NAME,
            Style::default().fg(theme.text).add_modifier(Modifier::BOLD),
        ),
        Span::styled("   ", Style::default()),
        Span::styled(shell.subtitle.to_string(), theme.style_faint()),
    ];

    // Keep the wordmark compact on narrow terminals.
    if area.width < 60 {
        left.truncate(4);
    }

    let left_width = spans_width(&left);
    Paragraph::new(Line::from(left)).render(header_area, buf);

    if !shell.right.is_empty() {
        let right_area = Rect {
            x: area.x + left_width.min(area.width),
            y: header_area.y,
            width: area.width.saturating_sub(left_width),
            height: 1,
        };
        Paragraph::new(Line::from(shell.right)).alignment(Alignment::Right).render(right_area, buf);
    }

    draw_hairline(buf, header_rule, theme);

    // ---- status bar -------------------------------------------------
    draw_hairline(buf, footer_rule, theme);

    let hints = hint_spans(shell.hints, theme);
    let hints_width = spans_width(&hints).min(area.width);

    if !shell.footer_left.is_empty() {
        let status_area = Rect {
            x: area.x,
            y: footer_area.y,
            width: area.width.saturating_sub(hints_width + 2),
            height: 1,
        };
        Paragraph::new(Line::from(shell.footer_left)).render(status_area, buf);
    }

    let hints_area = Rect {
        x: area.x + area.width.saturating_sub(hints_width),
        y: footer_area.y,
        width: hints_width,
        height: 1,
    };
    Paragraph::new(Line::from(hints)).render(hints_area, buf);

    body
}

pub fn spans_width(spans: &[Span<'_>]) -> u16 {
    spans.iter().map(|s| UnicodeWidthStr::width(s.content.as_ref()) as u16).sum()
}

/* ------------------------------------------------------------------ */
/* Spinner                                                             */
/* ------------------------------------------------------------------ */

const SPINNER: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
const SPINNER_ASCII: [&str; 4] = ["|", "/", "-", "\\"];

pub fn spinner(frame: usize, theme: &Theme) -> &'static str {
    if theme.ascii {
        SPINNER_ASCII[frame % SPINNER_ASCII.len()]
    } else {
        SPINNER[frame % SPINNER.len()]
    }
}

/* ------------------------------------------------------------------ */
/* Layout helper                                                       */
/* ------------------------------------------------------------------ */

pub fn centered(area: Rect, width: u16, height: u16) -> Rect {
    let width = width.min(area.width);
    let height = height.min(area.height);
    Rect {
        x: area.x + (area.width - width) / 2,
        y: area.y + (area.height - height) / 2,
        width,
        height,
    }
}
