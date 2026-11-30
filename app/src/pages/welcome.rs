/*
    SPDX-License-Identifier: AGPL-3.0-or-later
    SPDX-FileCopyrightText: 2025-2026 Shomy
*/

use std::path::PathBuf;

use penumbra::hacc::gfh::{GfhFile, GfhType};
use penumbra::hacc::{Da, Preloader, TryRead};
use ratatui::Frame;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Clear, Paragraph, Widget, Wrap};

use crate::app::{AppCtx, AppPage};
use crate::components::ui::{self, Shell};
use crate::components::{Component, DescriptionMenu, ExplorerResult, FileExplorer, RectExt, Stars};
use crate::i18n;
use crate::pages::Page;
use crate::themes::Theme;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuAction {
    EnterDaMode,
    SelectDa,
    SelectPreloader,
    SelectAuth,
    Options,
    Quit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FileTarget {
    Da,
    Preloader,
    Auth,
}

#[derive(Default)]
enum WelcomeState {
    #[default]
    Idle,
    Browsing {
        explorer: FileExplorer,
        target: FileTarget,
    },
}

pub struct WelcomePage {
    state: WelcomeState,
    menu: DescriptionMenu<MenuAction>,
    stars: Stars,
}

impl WelcomePage {
    pub fn new() -> Self {
        let menu = description_menu![
            ('*', i18n::MENU_ENTER_DA, i18n::MENU_ENTER_DA_DESC => MenuAction::EnterDaMode),
            ('*', i18n::MENU_SELECT_DA, i18n::MENU_SELECT_DA_DESC => MenuAction::SelectDa),
            ('*', i18n::MENU_SELECT_PRELOADER, i18n::MENU_SELECT_PRELOADER_DESC => MenuAction::SelectPreloader),
            ('*', i18n::MENU_SELECT_AUTH, i18n::MENU_SELECT_AUTH_DESC => MenuAction::SelectAuth),
            ('*', i18n::MENU_OPTIONS, i18n::MENU_OPTIONS_DESC => MenuAction::Options),
            ('*', i18n::MENU_QUIT, i18n::MENU_QUIT_DESC => MenuAction::Quit),
        ];

        Self { state: WelcomeState::Idle, menu, stars: Stars::default() }
    }

    fn open_explorer(&mut self, title: &str, target: FileTarget) {
        if let Ok(explorer) = FileExplorer::new(title) {
            let explorer = explorer.extensions(&["bin", "img", "auth"]);
            self.state = WelcomeState::Browsing { explorer, target };
        }
    }

    fn handle_menu_selection(&mut self, ctx: &mut AppCtx) {
        match self.menu.selected_action() {
            Some(MenuAction::SelectDa) => self.open_explorer("选择 DA 文件", FileTarget::Da),
            Some(MenuAction::SelectPreloader) => {
                self.open_explorer("选择 Preloader 文件", FileTarget::Preloader)
            }
            Some(MenuAction::SelectAuth) => self.open_explorer("选择 Auth 文件", FileTarget::Auth),
            Some(MenuAction::EnterDaMode) => {
                if ctx.da_path.is_none() {
                    error_dialog!(ctx, i18n::NO_DA_SELECTED);
                    return;
                }

                ctx.change_page(AppPage::DevicePage);
            }
            Some(MenuAction::Options) => {
                ctx.change_page(AppPage::Options);
            }
            Some(MenuAction::Quit) => ctx.quit(),
            None => {}
        }
    }
}

fn file_name(path: &Option<PathBuf>) -> Option<String> {
    path.as_ref().map(|p| p.file_name().unwrap_or_default().to_string_lossy().to_string())
}

fn render_brand(area: Rect, buf: &mut Buffer, theme: &Theme, compact: bool) {
    let wordmark = if compact {
        i18n::APP_NAME.to_string()
    } else {
        i18n::APP_NAME.chars().map(|c| c.to_string()).collect::<Vec<_>>().join(" ")
    };

    Paragraph::new(Line::from(Span::styled(
        wordmark,
        Style::default().fg(theme.accent).add_modifier(Modifier::BOLD),
    )))
    .alignment(Alignment::Center)
    .style(Style::default().bg(theme.background))
    .render(area, buf);
}

fn render_subtitle(area: Rect, buf: &mut Buffer, theme: &Theme) {
    let line = Line::from(vec![
        Span::styled(i18n::APP_TAGLINE, Style::default().fg(theme.text_dim)),
        Span::styled("  ·  ", Style::default().fg(theme.border)),
        Span::styled(format!("v{}", i18n::VERSION), Style::default().fg(theme.muted)),
    ]);

    Paragraph::new(line)
        .alignment(Alignment::Center)
        .style(Style::default().bg(theme.background))
        .render(area, buf);
}

fn render_detail(area: Rect, buf: &mut Buffer, theme: &Theme, page: &WelcomePage) {
    let inner = ui::draw_panel(buf, area, i18n::MENU_DETAIL, false, theme);
    if inner.height < 4 {
        return;
    }

    let [title_area, desc_area, tips_area] =
        Layout::vertical([Constraint::Length(2), Constraint::Min(2), Constraint::Length(4)])
            .areas(inner);

    let title = page.menu.selected_item().map_or("", |item| item.label.as_str());
    Paragraph::new(Line::from(Span::styled(
        title.to_string(),
        Style::default().fg(theme.accent).add_modifier(Modifier::BOLD),
    )))
    .style(Style::default().bg(theme.surface))
    .render(title_area, buf);

    let description = page.menu.selected_item().map_or("", |item| item.description.as_str());
    Paragraph::new(Span::styled(description.to_string(), Style::default().fg(theme.text_dim)))
        .wrap(Wrap { trim: true })
        .style(Style::default().bg(theme.surface))
        .render(desc_area, buf);

    let [rule_area, hint_area] =
        Layout::vertical([Constraint::Length(1), Constraint::Min(1)]).areas(tips_area);

    let rule = theme.glyph("─", "-").repeat(rule_area.width as usize);
    Paragraph::new(Span::styled(rule, Style::default().fg(theme.border)))
        .style(Style::default().bg(theme.surface))
        .render(rule_area, buf);

    let tips = ["选择 DA 文件后即可进入 DA 模式", "设备需处于 BOOTROM 或 Preloader 模式"];
    let lines: Vec<Line> = tips
        .iter()
        .map(|tip| {
            Line::from(vec![
                Span::styled(theme.glyph("›", ">").to_string(), Style::default().fg(theme.accent)),
                Span::raw(" "),
                Span::styled(
                    ui::truncate(tip, inner.width.saturating_sub(3)),
                    Style::default().fg(theme.muted),
                ),
            ])
        })
        .collect();

    Paragraph::new(lines).style(Style::default().bg(theme.surface)).render(hint_area, buf);
}

fn render_file_chip(
    area: Rect,
    buf: &mut Buffer,
    theme: &Theme,
    label: &str,
    value: Option<String>,
) {
    if area.width < 14 {
        return;
    }

    let [label_area, value_area] =
        Layout::horizontal([Constraint::Length(10), Constraint::Min(3)]).areas(area);

    Paragraph::new(Line::from(Span::styled(
        label.to_string(),
        Style::default().fg(theme.muted).add_modifier(Modifier::BOLD),
    )))
    .style(Style::default().bg(theme.background))
    .render(label_area, buf);

    let (color, text) = match &value {
        Some(name) => (theme.success, name.clone()),
        None => (theme.muted, i18n::FILE_NONE.to_string()),
    };

    let line = Line::from(vec![
        ui::dot(color, theme),
        Span::raw(" "),
        Span::styled(
            ui::truncate(&text, value_area.width.saturating_sub(2)),
            Style::default().fg(if value.is_some() { theme.text } else { theme.muted }),
        ),
    ]);

    Paragraph::new(line).style(Style::default().bg(theme.background)).render(value_area, buf);
}

impl Page for WelcomePage {
    fn update(&mut self, ctx: &mut AppCtx) {
        self.stars.tick(ctx);
    }

    fn render(&mut self, frame: &mut Frame<'_>, ctx: &mut AppCtx) {
        let area = frame.area();
        let buf = frame.buffer_mut();

        if ctx.config.tui.show_stars {
            self.stars.compact = ctx.config.tui.compatibility_mode;
            self.stars.render(area, buf, &ctx.theme);
        }

        let shell = Shell::new(i18n::APP_TAGLINE, "[↑/↓] 导航   •   [Enter] 选择   •   [Esc] 返回")
            .with_right(vec![
                ui::tag(&format!("v{}", i18n::VERSION), ctx.theme.accent, &ctx.theme),
                Span::raw(" "),
            ]);

        let body = ui::render_shell(area, buf, &ctx.theme, shell);

        let column_width = body.width.saturating_sub(10).min(92);
        let column = Rect {
            x: body.x + (body.width.saturating_sub(column_width)) / 2,
            y: body.y,
            width: column_width,
            height: body.height,
        };

        let compact = ctx.config.tui.compatibility_mode;
        let pane_height = 9u16;
        let content_height = 1 + 1 + 2 + pane_height + 2 + 1;
        let top = column.y + column.height.saturating_sub(content_height) / 2;

        let logo_area = Rect { x: column.x, y: top, width: column.width, height: 1 };
        let subtitle_area = Rect { x: column.x, y: top + 1, width: column.width, height: 1 };
        let panes_area = Rect { x: column.x, y: top + 4, width: column.width, height: pane_height };
        let files_area =
            Rect { x: column.x, y: top + 4 + pane_height + 1, width: column.width, height: 1 };

        render_brand(logo_area, buf, &ctx.theme, compact);
        render_subtitle(subtitle_area, buf, &ctx.theme);

        let menu_width = (column.width as f32 * 0.40) as u16;
        let menu_area =
            Rect { x: panes_area.x, y: panes_area.y, width: menu_width, height: panes_area.height };
        let detail_area = Rect {
            x: panes_area.x + menu_width + 2,
            y: panes_area.y,
            width: panes_area.width.saturating_sub(menu_width + 2),
            height: panes_area.height,
        };

        let menu_inner = ui::draw_panel(buf, menu_area, i18n::MENU_START, true, &ctx.theme);
        self.menu.render(menu_inner, buf, &ctx.theme);

        if detail_area.width > 24 {
            render_detail(detail_area, buf, &ctx.theme, self);
        }

        let third = files_area.width / 3;
        let chips = [
            (i18n::FILE_DA, file_name(&ctx.da_path)),
            (i18n::FILE_PRELOADER, file_name(&ctx.preloader_path)),
            (i18n::FILE_AUTH, file_name(&ctx.auth_file_path)),
        ];

        for (i, (label, value)) in chips.into_iter().enumerate() {
            let chip_area = Rect {
                x: files_area.x + (i as u16 * third),
                y: files_area.y,
                width: third.saturating_sub(2),
                height: 1,
            };
            render_file_chip(chip_area, buf, &ctx.theme, label, value);
        }

        if let WelcomeState::Browsing { explorer, .. } = &mut self.state {
            let popup_area = area.centered_pct(80, 80);
            Clear.render(popup_area, buf);
            explorer.render(popup_area, buf, &ctx.theme);
        }
    }

    fn handle_input(&mut self, ctx: &mut AppCtx, key: KeyEvent) {
        if let WelcomeState::Browsing { explorer, target } = &mut self.state {
            match explorer.handle_key_event(key) {
                ExplorerResult::Selected(path) => {
                    match target {
                        FileTarget::Da => {
                            let data = std::fs::read(&path).unwrap_or_default();
                            let da = Da::try_read(&data);
                            if da.is_err() {
                                error_dialog!(ctx, "这不是有效的 DA 文件！");
                                return;
                            }

                            ctx.da_path = Some(path)
                        }

                        FileTarget::Preloader => {
                            let data = std::fs::read(&path).unwrap_or_default();
                            let preloader = Preloader::try_read(&data);
                            if preloader.is_err() {
                                error_dialog!(ctx, "这不是有效的 Preloader 文件！");
                                return;
                            }

                            ctx.preloader_path = Some(path)
                        }
                        FileTarget::Auth => {
                            let data = std::fs::read(&path).unwrap_or_default();
                            let auth = GfhFile::try_read(&data);
                            if auth.is_err() {
                                error_dialog!(ctx, "这不是有效的 Auth 文件！");
                                return;
                            }

                            let Some(_) = auth.unwrap().get_gfh(GfhType::ToolAuth) else {
                                error_dialog!(ctx, "缺少 ToolAuth GFH，这不是 Auth 文件！");
                                return;
                            };

                            ctx.auth_file_path = Some(path)
                        }
                    }
                    self.state = WelcomeState::Idle;
                }
                ExplorerResult::Cancelled => {
                    self.state = WelcomeState::Idle;
                }
                ExplorerResult::Pending => {}
            }
            return;
        }

        match key.code {
            KeyCode::Up | KeyCode::Char('k') => self.menu.previous(),
            KeyCode::Down | KeyCode::Char('j') => self.menu.next(),
            KeyCode::Enter => self.handle_menu_selection(ctx),
            _ => {}
        }
    }
}
