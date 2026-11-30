/*
    SPDX-License-Identifier: AGPL-3.0-or-later
    SPDX-FileCopyrightText: 2026 Shomy
*/

//! Headless snapshot renderer.
//!
//! Enabled with `ANTUMBRA_SNAPSHOT=<dir>`, it renders every screen through a
//! `TestBackend` and dumps a JSON description of the resulting cells. Used to
//! generate the screenshots in the documentation without a real device.

use std::path::Path;
use std::sync::Arc;
use std::sync::mpsc;

use anyhow::Result;
use ratatui::Frame;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::Block;
use serde::Serialize;
use unicode_width::UnicodeWidthStr;

use crate::app::{AppCtx, AppEvent};
use crate::components::Component;
use crate::components::dialog::DialogBuilder;
use crate::config::AntumbraConfig;
use crate::pages::{DevicePage, OptionsPage, Page, WelcomePage};

#[derive(Serialize)]
struct CellData {
    ch: String,
    fg: [u8; 3],
    bg: [u8; 3],
    bold: bool,
    italic: bool,
    wide: bool,
}

#[derive(Serialize)]
struct Snapshot {
    width: u16,
    height: u16,
    rows: Vec<Vec<CellData>>,
}

pub const DEFAULT_WIDTH: u16 = 120;
pub const DEFAULT_HEIGHT: u16 = 34;

fn named(color: Color) -> Option<[u8; 3]> {
    Some(match color {
        Color::Black => [0, 0, 0],
        Color::Red => [205, 49, 49],
        Color::Green => [13, 188, 121],
        Color::Yellow => [229, 229, 16],
        Color::Blue => [36, 114, 200],
        Color::Magenta => [188, 63, 188],
        Color::Cyan => [17, 168, 205],
        Color::Gray => [229, 229, 229],
        Color::DarkGray => [102, 102, 102],
        Color::LightRed => [241, 76, 76],
        Color::LightGreen => [35, 209, 139],
        Color::LightYellow => [245, 245, 67],
        Color::LightBlue => [59, 142, 234],
        Color::LightMagenta => [214, 112, 214],
        Color::LightCyan => [41, 184, 219],
        Color::White => [255, 255, 255],
        _ => return None,
    })
}

fn indexed(idx: u8) -> [u8; 3] {
    // Standard xterm 256 color approximation.
    const BASE: [[u8; 3]; 16] = [
        [0, 0, 0],
        [128, 0, 0],
        [0, 128, 0],
        [128, 128, 0],
        [0, 0, 128],
        [128, 0, 128],
        [0, 128, 128],
        [192, 192, 192],
        [128, 128, 128],
        [255, 0, 0],
        [0, 255, 0],
        [255, 255, 0],
        [0, 0, 255],
        [255, 0, 255],
        [0, 255, 255],
        [255, 255, 255],
    ];

    match idx {
        0..=15 => BASE[idx as usize],
        16..=231 => {
            let i = idx - 16;
            let steps = [0u8, 95, 135, 175, 215, 255];
            [steps[(i / 36) as usize], steps[((i % 36) / 6) as usize], steps[(i % 6) as usize]]
        }
        _ => {
            let level = 8 + (idx - 232) * 10;
            [level, level, level]
        }
    }
}

fn to_rgb(color: Color, fallback: [u8; 3]) -> [u8; 3] {
    match color {
        Color::Rgb(r, g, b) => [r, g, b],
        Color::Indexed(i) => indexed(i),
        Color::Reset => fallback,
        other => named(other).unwrap_or(fallback),
    }
}

fn serialize(buf: &Buffer, fallback_fg: [u8; 3], fallback_bg: [u8; 3]) -> Snapshot {
    let area = buf.area;
    let mut rows = Vec::with_capacity(area.height as usize);

    for y in area.y..area.y + area.height {
        let mut row = Vec::new();
        let mut x = area.x;

        while x < area.x + area.width {
            let cell = &buf[(x, y)];
            let symbol = cell.symbol();
            let width = UnicodeWidthStr::width(symbol);

            row.push(CellData {
                ch: symbol.to_string(),
                fg: to_rgb(cell.fg, fallback_fg),
                bg: to_rgb(cell.bg, fallback_bg),
                bold: cell.modifier.contains(Modifier::BOLD),
                italic: cell.modifier.contains(Modifier::ITALIC),
                wide: width > 1,
            });

            x += width.max(1) as u16;
        }

        rows.push(row);
    }

    Snapshot { width: area.width, height: area.height, rows }
}

fn capture<F>(width: u16, height: u16, ctx: &mut AppCtx, mut render: F) -> Result<Snapshot>
where
    F: FnMut(&mut Frame<'_>, &mut AppCtx),
{
    let backend = TestBackend::new(width, height);
    let mut terminal = Terminal::new(backend)?;

    let fg = to_rgb(ctx.theme.text, [220, 220, 220]);
    let bg = to_rgb(ctx.theme.background, [0, 0, 0]);

    terminal.draw(|frame| {
        let area = frame.area();
        let background = Block::default().style(Style::default().bg(ctx.theme.background));
        frame.render_widget(background, area);
        render(frame, ctx);
    })?;

    Ok(serialize(terminal.backend().buffer(), fg, bg))
}

fn write_snapshot(dir: &Path, name: &str, snapshot: &Snapshot) -> Result<()> {
    let json = serde_json::to_string_pretty(snapshot)?;
    std::fs::write(dir.join(format!("{name}.json")), json)?;
    Ok(())
}

pub fn run(dir: &str) -> Result<()> {
    let dir = Path::new(dir);
    std::fs::create_dir_all(dir)?;

    let (tx, _rx) = mpsc::channel::<AppEvent>();
    let config = Arc::new(AntumbraConfig {
        tui: crate::config::TuiConfig {
            theme: "penumbra".to_string(),
            compatibility_mode: false,
            show_stars: true,
        },
        auth: crate::config::AuthConfig::default(),
    });

    let mut ctx = AppCtx::new(config, tx);

    // ---- welcome -----------------------------------------------------
    let mut welcome = WelcomePage::new();
    let snapshot = capture(DEFAULT_WIDTH, DEFAULT_HEIGHT, &mut ctx, |frame, ctx| {
        welcome.render(frame, ctx);
    })?;
    write_snapshot(dir, "welcome", &snapshot)?;

    // ---- welcome with a DA selected ----------------------------------
    ctx.da_path = Some(std::path::PathBuf::from("/tmp/MTK_AllInOne_DA.bin"));
    ctx.preloader_path = Some(std::path::PathBuf::from("/tmp/preloader_toast.bin"));
    let mut welcome = WelcomePage::new();
    let snapshot = capture(DEFAULT_WIDTH, DEFAULT_HEIGHT, &mut ctx, |frame, ctx| {
        welcome.render(frame, ctx);
    })?;
    write_snapshot(dir, "welcome-files", &snapshot)?;

    // ---- settings ----------------------------------------------------
    let mut options = OptionsPage::new();
    options.on_enter(&mut ctx);

    // Focus the theme dropdown for the second snapshot.
    let snapshot = capture(DEFAULT_WIDTH, DEFAULT_HEIGHT, &mut ctx, |frame, ctx| {
        options.render(frame, ctx);
    })?;
    write_snapshot(dir, "settings", &snapshot)?;

    // ---- settings with the theme dropdown open ------------------------
    options.handle_input(&mut ctx, KeyEvent::from(KeyCode::Enter));
    let snapshot = capture(DEFAULT_WIDTH, DEFAULT_HEIGHT, &mut ctx, |frame, ctx| {
        options.render(frame, ctx);
    })?;
    write_snapshot(dir, "settings-dropdown", &snapshot)?;
    options.handle_input(&mut ctx, KeyEvent::from(KeyCode::Esc));

    // ---- device (disconnected) ---------------------------------------
    let mut device = DevicePage::new();
    let snapshot = capture(DEFAULT_WIDTH, DEFAULT_HEIGHT, &mut ctx, |frame, ctx| {
        device.render(frame, ctx);
    })?;
    write_snapshot(dir, "device", &snapshot)?;

    // ---- device (connected, flashing) ---------------------------------
    let mut device = DevicePage::new();
    device.fill_demo();
    let snapshot = capture(DEFAULT_WIDTH, DEFAULT_HEIGHT, &mut ctx, |frame, ctx| {
        device.render(frame, ctx);
    })?;
    write_snapshot(dir, "device-connected", &snapshot)?;

    // ---- small terminal -------------------------------------------------
    let mut welcome_small = WelcomePage::new();
    let snapshot = capture(80, 24, &mut ctx, |frame, ctx| {
        welcome_small.render(frame, ctx);
    })?;
    write_snapshot(dir, "welcome-small", &snapshot)?;

    let mut device_small = DevicePage::new();
    device_small.fill_demo();
    let snapshot = capture(80, 24, &mut ctx, |frame, ctx| {
        device_small.render(frame, ctx);
    })?;
    write_snapshot(dir, "device-small", &snapshot)?;

    // ---- error dialog -------------------------------------------------
    let mut welcome = WelcomePage::new();
    ctx.set_dialog(
        &DialogBuilder::error("尚未选择 DA 文件，请先在主菜单中选择。", &ctx.theme)
            .button(crate::components::dialog::DialogButton::new("确定", || {})),
    );

    let snapshot = capture(DEFAULT_WIDTH, DEFAULT_HEIGHT, &mut ctx, |frame, ctx| {
        welcome.render(frame, ctx);
        if let Some(dialog) = &mut ctx.dialog {
            let area = frame.area();
            let dialog_area = dialog.suggested_size(area);
            let theme = ctx.theme.clone();
            crate::components::ui::dim_backdrop(frame.buffer_mut(), &theme, 0.62);
            dialog.render(dialog_area, frame.buffer_mut(), &theme);
        }
    })?;
    write_snapshot(dir, "dialog", &snapshot)?;

    Ok(())
}
