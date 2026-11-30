/*
    SPDX-License-Identifier: AGPL-3.0-or-later
    SPDX-FileCopyrightText: 2026 Shomy
*/

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, TryRecvError};

use human_bytes::human_bytes;
use penumbra::activity::Activity;
use penumbra::port::ConnectionType;
use penumbra::{DevInfoData, Partition};
use ratatui::Frame;
#[cfg(target_os = "windows")]
use ratatui::crossterm::event::KeyEventKind;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Clear, Paragraph, Widget, Wrap};

use super::actions::actions;
use super::worker::{ConnectParams, DeviceCommand, DeviceEvent, DeviceStatus};
use crate::app::{AppCtx, AppPage};
use crate::components::activity_indicator::ActivityExt;
use crate::components::selectable_list::{
    ListItemEntry, ListItemEntryBuilder, SelectableList, SelectableListBuilder,
};
use crate::components::ui::{self, Shell};
use crate::components::{
    Badge, Component, ExplorerResult, FileExplorer, ProgressBar, RectExt, Stars,
};
use crate::helpers::SoCExt;
use crate::i18n;
use crate::pages::Page;
use crate::pages::device::worker;

/// Which panel currently receives key input.
enum FocusedPanel {
    Menu,
    PartitionMenu,
}

pub struct DevicePage {
    cmd_tx: Option<Sender<DeviceCommand>>,
    event_rx: Option<Receiver<DeviceEvent>>,

    status: DeviceStatus,
    activity: Activity,
    header_status: Option<String>,
    devinfo: Option<DevInfoData>,

    stars: Stars,
    progress_bar: ProgressBar,
    menu: SelectableList,
    partition_list: SelectableList,
    explorer: Option<FileExplorer>,
    current_time: String,
    anim: usize,

    focused: FocusedPanel,

    /// Cleared when a respawn cannot possibly succeed, so `update` stops retrying.
    reconnect: bool,
    busy: bool,
    explorer_dirs_only: bool,
}

impl DevicePage {
    const SHORT_TIME_FORMAT: &'static str = "%H:%M:%S";

    fn now_short() -> String {
        chrono::Local::now().format(Self::SHORT_TIME_FORMAT).to_string()
    }

    pub fn new() -> Self {
        let action_labels = actions();
        let menu_items = action_labels
            .iter()
            .map(|a| {
                let label = i18n::action_label(a.label());
                ListItemEntryBuilder::default().label(label.to_string()).build().unwrap()
            })
            .chain(std::iter::once(
                ListItemEntryBuilder::default()
                    .label(i18n::BACK_TO_MENU.to_string())
                    .build()
                    .unwrap(),
            ))
            .collect();

        let menu = SelectableListBuilder::default()
            .items(menu_items)
            .highlight_symbol("")
            .build()
            .unwrap();

        let partition_list = SelectableListBuilder::default()
            .items(Vec::new())
            .highlight_symbol("")
            .highlight_on_onfocus(false)
            .build()
            .unwrap();

        Self {
            cmd_tx: None,
            event_rx: None,
            status: DeviceStatus::Disconnected,
            activity: Activity::Idle,
            header_status: None,
            devinfo: None,
            stars: Stars::default(),
            progress_bar: ProgressBar::new(),
            current_time: Self::now_short(),
            anim: 0,
            menu,
            partition_list,
            explorer: None,
            focused: FocusedPanel::Menu,
            reconnect: true,
            busy: false,
            explorer_dirs_only: false,
        }
    }

    /// Populates the page with synthetic device data.
    ///
    /// Only used by the headless snapshot renderer (`ANTUMBRA_SNAPSHOT`) so the
    /// documentation can show a connected device without real hardware.
    #[doc(hidden)]
    pub fn fill_demo(&mut self) {
        use penumbra::storage::PartitionKind;

        let partitions = vec![
            Partition::new("boot", 33_554_432, 0x0, PartitionKind::Unknown),
            Partition::new("system", 2_147_483_648, 0x2_000_000, PartitionKind::Unknown),
            Partition::new("vendor", 536_870_912, 0x8_000_000, PartitionKind::Unknown),
            Partition::new("userdata", 51_539_607_552, 0x28_000_000, PartitionKind::Unknown),
            Partition::new("vbmeta", 8_388_608, 0x7F_000_000, PartitionKind::Unknown),
            Partition::new("preloader", 4_194_304, 0x0, PartitionKind::Unknown),
        ];

        self.status = DeviceStatus::Connected(penumbra::port::ConnectionType::Da);
        self.devinfo = Some(DevInfoData {
            soc_id: [0x2A; 32],
            meid: [0x5C; 16],
            hw_code: 0x766,
            hw_subcode: 0x8A00,
            hw_ver: 0xCA00,
            sw_ver: 0x0,
            chip: Some(penumbra::SoC::MT6765),
            partitions: partitions.clone(),
            bootctrl: None,
            target_config: 0x1,
        });
        self.partition_list.items = Self::partition_items(&partitions);
        self.progress_bar.start(268_435_456, "正在写入「system」…");
        self.progress_bar.set_written(118_000_000);
        self.progress_bar.set_displayed(118_000_000.0, 2);
        self.busy = true;
        self.activity = Activity::Flashing { partition: "system".to_string() };
    }

    fn connect(&mut self, ctx: &AppCtx) {
        if self.cmd_tx.is_some() {
            return;
        }

        let read = |p: &Option<PathBuf>| p.as_ref().and_then(|p| std::fs::read(p).ok());

        // TODO: Allow to specify VID/PID from config or CLI args
        let params = ConnectParams {
            vid: None,
            pid: None,
            da_data: read(&ctx.da_path),
            preloader_data: read(&ctx.preloader_path),
            auth_data: read(&ctx.auth_file_path),
        };

        let (cmd_tx, event_rx) = worker::spawn(params);
        self.cmd_tx = Some(cmd_tx);
        self.event_rx = Some(event_rx);
    }

    fn partition_items(partitions: &[Partition]) -> Vec<ListItemEntry> {
        partitions
            .iter()
            .map(|p| {
                ListItemEntry::new(
                    format!("{}  {}", p.name, human_bytes(p.size as f64)),
                    Some(p.name.clone()),
                    None,
                )
            })
            .collect()
    }

    fn send(&self, cmd: DeviceCommand) {
        if let Some(tx) = &self.cmd_tx {
            let _ = tx.send(cmd);
        }
    }

    fn reset(&mut self) {
        self.cmd_tx = None;
        self.event_rx = None;
        self.status = DeviceStatus::Disconnected;
        self.activity = Activity::Idle;
        self.progress_bar.reset();
        self.explorer = None;
        self.focused = FocusedPanel::Menu;
        self.busy = false;
        self.header_status = None;
    }

    fn process_events(&mut self, ctx: &mut AppCtx) {
        let Some(rx) = &self.event_rx else { return };

        while let Ok(event) = rx.try_recv() {
            match event {
                DeviceEvent::StatusChanged(status) => {
                    if matches!(status, DeviceStatus::Disconnected) {
                        self.progress_bar.reset();
                        self.busy = false;
                    }
                    self.status = status;
                }

                DeviceEvent::Connected { devinfo, partitions } => {
                    self.devinfo = Some(devinfo);
                    self.partition_list.items = Self::partition_items(&partitions);
                }

                DeviceEvent::PartitionsChanged(partitions) => {
                    self.partition_list.items = Self::partition_items(&partitions);
                    let steps = self.partition_list.selected_index().unwrap_or(0).abs_diff(0);
                    self.partition_list.previous_by(steps);
                }

                DeviceEvent::NeedPartitions => {
                    self.busy = false;
                    self.focused = FocusedPanel::PartitionMenu;
                    self.partition_list.toggled = true;
                    self.partition_list.clear_toggles();
                }

                DeviceEvent::NeedFile { title, directories_only, extensions } => {
                    self.explorer_dirs_only = directories_only;
                    let explorer = FileExplorer::new(title).map(|explorer| {
                        if directories_only { explorer.directories_only() } else { explorer }
                    });

                    let explorer = explorer.map(|explorer| {
                        if let Some(extensions) = extensions {
                            explorer.extensions(&extensions)
                        } else {
                            explorer
                        }
                    });

                    match explorer {
                        Ok(explorer) => self.explorer = Some(explorer),
                        Err(e) => {
                            error_dialog!(ctx, format!("无法打开文件浏览器：{e}"));
                            self.send(DeviceCommand::Cancel);
                        }
                    }
                }

                DeviceEvent::ProgressStart { total_bytes, message } => {
                    self.busy = true;
                    self.progress_bar.start(total_bytes, message);
                }
                DeviceEvent::ProgressUpdate { written, total, message } => {
                    // Some operations are dynamically sized (scatter) because
                    // of how protocol works in this regards.
                    if let Some(total) = total {
                        self.progress_bar.set_total(total);
                    }

                    self.progress_bar.set_written(written);
                    if let Some(msg) = message {
                        self.progress_bar.set_message(msg);
                    }
                }
                DeviceEvent::ProgressFinish { message } => {
                    self.progress_bar.finish(message);
                }

                DeviceEvent::HeaderStatus(msg) => self.header_status = Some(msg),

                DeviceEvent::ActivityChanged(activity) => {
                    if let Some(detail) = activity.detail() {
                        self.progress_bar.set_message(detail);
                    }
                    self.activity = activity;
                }

                DeviceEvent::ActionFinished => {
                    if self.progress_bar.is_active() {
                        self.progress_bar.reset();
                    }

                    self.activity = Activity::Idle;
                    self.busy = false;
                    self.focused = FocusedPanel::Menu;
                    self.partition_list.toggled = false;
                }

                DeviceEvent::Fatal(msg) => {
                    // Hi, who did this to you :(
                    self.reconnect = false;
                    self.progress_bar.reset();
                    self.activity = Activity::Idle;
                    self.busy = false;

                    error_dialog!(ctx, msg);
                    ctx.change_page(AppPage::Welcome);
                }

                DeviceEvent::Error(msg) => {
                    self.progress_bar.reset();
                    self.activity = Activity::Idle;
                    self.busy = false;
                    error_dialog!(ctx, msg);
                }
            }
        }

        if matches!(rx.try_recv(), Err(TryRecvError::Disconnected)) {
            self.reset();
        }
    }

    fn handle_menu_input(&mut self, ctx: &mut AppCtx, key: KeyEvent) {
        match key.code {
            KeyCode::Up | KeyCode::PageUp => self.menu.previous(),
            KeyCode::Down | KeyCode::PageDown => self.menu.next(),
            KeyCode::Enter => {
                let Some(idx) = self.menu.selected_index() else { return };
                let total_actions = actions().len();

                if idx == total_actions {
                    ctx.change_page(AppPage::Welcome);
                    return;
                }

                if !matches!(self.status, DeviceStatus::Connected(_)) {
                    error_dialog!(ctx, i18n::DEVICE_NOT_CONNECTED);
                    return;
                }

                self.busy = true;
                self.send(DeviceCommand::RunAction(idx));
            }
            _ => {}
        }
    }

    fn handle_partition_input(&mut self, ctx: &mut AppCtx, key: KeyEvent) {
        if self.partition_list.handle_key(key, ctx) {
            return;
        }

        match key.code {
            KeyCode::PageUp => self.partition_list.previous_by(5),
            KeyCode::PageDown => self.partition_list.next_by(5),
            KeyCode::Char('x') => self.partition_list.toggle_selected(),
            KeyCode::Esc => {
                self.partition_list.toggled = false;
                self.partition_list.clear_toggles();
                self.focused = FocusedPanel::Menu;
                self.send(DeviceCommand::Cancel);
            }
            KeyCode::Enter => {
                // The worker holds the real partitions data,
                // we only need to tell it which names were selected.
                let names: Vec<String> = self
                    .partition_list
                    .checked_items()
                    .into_iter()
                    .filter_map(|item| item.value.clone())
                    .collect();

                if names.is_empty() {
                    return;
                }

                self.send(DeviceCommand::PartitionsChosen(names));
            }
            _ => {}
        }
    }

    /* -------------------------------------------------------------- */
    /* Rendering                                                       */
    /* -------------------------------------------------------------- */

    fn status_color(&self, theme: &crate::themes::Theme) -> ratatui::style::Color {
        match self.status {
            DeviceStatus::Disconnected => theme.muted,
            DeviceStatus::Connecting => theme.warning,
            DeviceStatus::Connected(_) => theme.success,
        }
    }

    fn status_label(&self) -> &'static str {
        match self.status {
            DeviceStatus::Disconnected => i18n::STATUS_DISCONNECTED,
            DeviceStatus::Connecting => i18n::STATUS_CONNECTING,
            DeviceStatus::Connected(_) => i18n::STATUS_CONNECTED,
        }
    }

    fn connection_label(conn_type: ConnectionType) -> &'static str {
        match conn_type {
            ConnectionType::Brom => i18n::CONN_BROM,
            ConnectionType::Preloader => i18n::CONN_PRELOADER,
            ConnectionType::Da => i18n::CONN_DA,
        }
    }

    fn render_overview(&self, buf: &mut ratatui::buffer::Buffer, area: Rect, ctx: &AppCtx) {
        let theme = &ctx.theme;

        let mut left = vec![
            ui::dot(self.status_color(theme), theme),
            Span::raw(" "),
            Span::styled(
                self.status_label().to_string(),
                Style::default().fg(self.status_color(theme)).add_modifier(Modifier::BOLD),
            ),
        ];

        if let DeviceStatus::Connected(conn_type) = self.status {
            left.push(Span::raw("  "));
            left.push(ui::tag(Self::connection_label(conn_type), theme.accent, theme));
        }

        if let Some(devinfo) = &self.devinfo
            && let Some(chip) = devinfo.chip
        {
            left.push(Span::raw("  "));
            left.push(Span::styled(chip.marketing_seg_name(), Style::default().fg(theme.text)));
        }

        let mut right: Vec<Span<'static>> = Vec::new();
        if let Some(msg) = &self.header_status {
            right.push(Span::styled(
                ui::truncate(msg, area.width / 2),
                Style::default().fg(theme.info),
            ));
        }

        Paragraph::new(Line::from(right)).alignment(Alignment::Right).render(area, buf);

        let left_width = ui::spans_width(&left).min(area.width);
        let left_area = Rect { x: area.x, y: area.y, width: left_width, height: 1 };
        Paragraph::new(Line::from(left)).render(left_area, buf);
    }

    fn render_actions(&mut self, buf: &mut ratatui::buffer::Buffer, area: Rect, ctx: &AppCtx) {
        let theme = &ctx.theme;
        let focused = matches!(self.focused, FocusedPanel::Menu);

        let action_title =
            format!("{} · {}", i18n::ACTIONS_TITLE, self.menu.items.len());
        let inner = ui::draw_panel(buf, area, &action_title, focused, theme);

        self.menu.set_focus(focused);
        self.partition_list.set_focus(matches!(self.focused, FocusedPanel::PartitionMenu));

        if inner.height < 4 {
            self.menu.render(inner, buf, theme);
            return;
        }

        let [list_area, rule_area, desc_area] =
            Layout::vertical([Constraint::Min(1), Constraint::Length(1), Constraint::Length(2)])
                .areas(Rect { y: inner.y + 1, height: inner.height.saturating_sub(1), ..inner });

        let list_area =
            Rect { x: list_area.x + 1, width: list_area.width.saturating_sub(1), ..list_area };
        self.menu.render(list_area, buf, theme);

        ui::draw_hairline(buf, rule_area, theme);

        if self.menu.selected_item().is_some() {
            let description = i18n::action_description(
                &actions()[self.menu.selected_index().unwrap_or(0).min(actions().len() - 1)]
                    .label(),
            );

            let text = Line::from(Span::styled(
                ui::truncate(description, desc_area.width),
                Style::default().fg(theme.text_dim),
            ));
            Paragraph::new(text).render(desc_area, buf);
        }
    }

    fn render_device_info(&mut self, buf: &mut ratatui::buffer::Buffer, area: Rect, ctx: &AppCtx) {
        let theme = &ctx.theme;

        let inner = ui::draw_panel(buf, area, i18n::DEVICE_INFO_TITLE, false, theme);

        let Some(devinfo) = &self.devinfo else {
            let text =
                Line::from(Span::styled(i18n::WAITING_HINT, Style::default().fg(theme.muted)));
            Paragraph::new(text)
                .wrap(Wrap { trim: true })
                .style(Style::default().bg(theme.surface))
                .render(inner, buf);
            return;
        };

        let hw_code = format!("0x{:X}", devinfo.hw_code);
        let chip_name = devinfo.chip.map_or_else(|| "未知".to_string(), |c| c.marketing_seg_name());
        let socid = hex::encode(devinfo.soc_id);
        let meid = hex::encode(devinfo.meid);
        let yes_no = |bit: u32| if devinfo.target_config & bit != 0 { i18n::YES } else { i18n::NO };

        let fields = [
            (i18n::LABEL_HW_CODE, hw_code),
            (i18n::LABEL_CHIP, chip_name),
            (i18n::LABEL_SOC_ID, socid),
            (i18n::LABEL_MEID, meid),
            (i18n::LABEL_SBC, yes_no(0x1).to_string()),
            (i18n::LABEL_SLA, yes_no(0x2).to_string()),
            (i18n::LABEL_DAA, yes_no(0x4).to_string()),
        ];

        let columns: usize = if inner.width >= 40 { 2 } else { 1 };
        let cell_width = inner.width / columns as u16;
        let rows = fields.len().div_ceil(columns as usize);
        let value_width = cell_width.saturating_sub(12);

        for (i, (label, value)) in fields.iter().enumerate() {
            let col = (i % columns) as u16;
            let row = (i / columns) as u16;

            if row >= rows as u16 || row >= inner.height {
                break;
            }

            let cell = Rect {
                x: inner.x + col * cell_width,
                y: inner.y + row,
                width: cell_width,
                height: 1,
            };

            let line = Line::from(vec![
                Span::styled(
                    ui::pad_right(&format!("{label} "), 11),
                    Style::default().fg(theme.muted),
                ),
                Span::styled(ui::truncate(value, value_width), Style::default().fg(theme.text)),
            ]);

            Paragraph::new(line).style(Style::default().bg(theme.surface)).render(cell, buf);
        }
    }

    fn render_partitions(&mut self, buf: &mut ratatui::buffer::Buffer, area: Rect, ctx: &AppCtx) {
        let theme = &ctx.theme;
        let focused = matches!(self.focused, FocusedPanel::PartitionMenu);
        let count = self.partition_list.items.len();

        let title = if count > 0 {
            format!("{} · {}", i18n::PARTITIONS_TITLE, count)
        } else {
            i18n::PARTITIONS_TITLE.to_string()
        };

        let inner = ui::draw_panel(buf, area, &title, focused, theme);

        if self.partition_list.items.is_empty() {
            let text = Line::from(Span::styled(
                if matches!(self.status, DeviceStatus::Connected(_)) {
                    "尚未读取到分区信息"
                } else {
                    i18n::WAITING_HINT
                },
                Style::default().fg(theme.muted),
            ));
            Paragraph::new(text).style(Style::default().bg(theme.surface)).render(inner, buf);
            return;
        }

        self.partition_list.render(inner, buf, theme);
    }

    const fn hints(&self) -> &'static str {
        if self.explorer.is_some() {
            "[↑/↓] 导航  •  [Enter] 选择  •  [Esc] 取消"
        } else if matches!(self.focused, FocusedPanel::PartitionMenu) {
            "[↑/↓] 导航  •  [Space] 切换  •  [Enter] 确认  •  [Esc] 取消"
        } else if self.busy {
            i18n::BUSY_HINT
        } else {
            "[↑/↓] 导航  •  [Enter] 选择  •  [Esc] 返回"
        }
    }

    fn footer_status(&self, theme: &crate::themes::Theme) -> Vec<Span<'static>> {
        let badge = match self.status {
            DeviceStatus::Disconnected => Badge::Disconnected,
            DeviceStatus::Connecting => Badge::Connecting,
            DeviceStatus::Connected(_) => {
                Badge::from_activity(&self.activity, self.progress_bar.is_active())
            }
        };

        let color = badge.color(theme);
        let mark = if badge.is_working() {
            ui::spinner(self.anim / 2, theme)
        } else {
            theme.glyph("●", "*")
        };

        vec![
            Span::styled(mark.to_string(), Style::default().fg(color)),
            Span::raw(" "),
            Span::styled(
                badge.label().to_string(),
                Style::default().fg(theme.text_dim).add_modifier(Modifier::BOLD),
            ),
            Span::raw("   "),
            Span::styled(self.current_time.clone(), Style::default().fg(theme.muted)),
        ]
    }
}

impl Page for DevicePage {
    fn render(&mut self, frame: &mut Frame<'_>, ctx: &mut AppCtx) {
        let area = frame.area();
        let buf = frame.buffer_mut();

        if ctx.config.tui.show_stars {
            self.stars.compact = ctx.config.tui.compatibility_mode;
            self.stars.render(area, buf, &ctx.theme);
        }

        let time = chrono::Local::now().format("%Y-%m-%d").to_string();

        let shell = Shell::new("设备模式", self.hints())
            .with_right(vec![ui::tag(&time, ctx.theme.text_dim, &ctx.theme), Span::raw(" ")])
            .with_footer(self.footer_status(&ctx.theme));

        let body = ui::render_shell(area, buf, &ctx.theme, shell);

        if body.height < 6 {
            return;
        }

        let [overview_area, _, content_area, _, progress_area] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(6),
            Constraint::Length(1),
            Constraint::Length(2),
        ])
        .areas(body);

        self.render_overview(buf, overview_area, ctx);

        let menu_width = if content_area.width >= 100 {
            content_area.width * 30 / 100
        } else {
            content_area.width * 34 / 100
        };

        let actions_area = Rect {
            x: content_area.x,
            y: content_area.y,
            width: menu_width,
            height: content_area.height,
        };

        let right_area = Rect {
            x: content_area.x + menu_width + 2,
            y: content_area.y,
            width: content_area.width.saturating_sub(menu_width + 2),
            height: content_area.height,
        };

        self.render_actions(buf, actions_area, ctx);

        let info_height = if right_area.height >= 9 { 6 } else { 0 };

        if info_height > 0 {
            let info_area = Rect {
                x: right_area.x,
                y: right_area.y,
                width: right_area.width,
                height: info_height,
            };
            self.render_device_info(buf, info_area, ctx);

            let partitions_area = Rect {
                x: right_area.x,
                y: right_area.y + info_height + 1,
                width: right_area.width,
                height: right_area.height.saturating_sub(info_height + 1),
            };
            self.render_partitions(buf, partitions_area, ctx);
        } else {
            self.render_partitions(buf, right_area, ctx);
        }

        self.progress_bar.render(progress_area, buf, &ctx.theme);

        if let Some(explorer) = &mut self.explorer {
            let popup_area = area.centered_pct(80, 80);
            let buf = frame.buffer_mut();
            Clear.render(popup_area, buf);
            explorer.render(popup_area, buf, &ctx.theme);
        }
    }

    fn handle_input(&mut self, ctx: &mut AppCtx, key: KeyEvent) {
        #[cfg(target_os = "windows")]
        if key.kind != KeyEventKind::Press {
            return;
        }

        if let Some(explorer) = &mut self.explorer {
            match explorer.handle_key_event(key) {
                ExplorerResult::Selected(path) => {
                    self.explorer = None;
                    self.send(DeviceCommand::FileChosen(path));
                }
                ExplorerResult::Cancelled => {
                    self.explorer = None;
                    self.send(DeviceCommand::Cancel);
                }
                ExplorerResult::Pending => {}
            }
            return;
        }

        if self.busy {
            return;
        }

        match self.focused {
            FocusedPanel::Menu => self.handle_menu_input(ctx, key),
            FocusedPanel::PartitionMenu => self.handle_partition_input(ctx, key),
        }
    }

    fn on_enter(&mut self, ctx: &mut AppCtx) {
        self.reconnect = true;
        self.status = DeviceStatus::Disconnected;
        self.connect(ctx);
    }

    fn on_exit(&mut self, _ctx: &mut AppCtx) {
        self.send(DeviceCommand::Shutdown);
        self.cmd_tx = None;
        self.event_rx = None;
    }

    fn update(&mut self, ctx: &mut AppCtx) {
        self.process_events(ctx);

        if self.reconnect {
            self.connect(ctx);
        }

        self.anim = self.anim.wrapping_add(1);
        self.stars.tick(ctx);
        self.progress_bar.tick(ctx);
        self.current_time = Self::now_short();
    }
}
