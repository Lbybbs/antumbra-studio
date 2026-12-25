/*
    SPDX-License-Identifier: AGPL-3.0-or-later
    SPDX-FileCopyrightText: 2026 Shomy
*/

use egui::{
    Color32,
    Context,
    Event,
    LayerId,
    Margin,
    Rect,
    TextureHandle,
    TextureOptions,
    Ui,
    UserData,
    Vec2,
    ViewportCommand,
    vec2,
};

use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use crate::builtin;
use crate::config::GuiConfig;
use crate::external::{ExternalRun, Stream, clean, parse_percent};
use crate::device::worker::{self, ConnectParams, DeviceCommand, DeviceEvent, DeviceStatus};
use crate::device::{ConnStatus, ConnType, DeviceInfo, DeviceState, PartitionRow, Progress};
use crate::pages::Page;
use crate::theme;
use crate::widgets;

pub struct App {
    pub page: Page,
    pub device: DeviceState,
    pub log: Vec<LogLine>,
    pub backdrop: Option<TextureHandle>,
    pub theme: theme::ThemeId,
    /// 首页上「内置方案 / 自定义配置」的选择。
    pub da_mode: builtin::Mode,
    pub builtin_profile: &'static builtin::Profile,
    /// 当前 adb / fastboot 里看得到的设备，用来决定要不要给「重启到 EDL」入口。
    pub probe: Option<HostProbe>,
    /// 概览页「救砖步骤」展开状态（不持久化）。
    pub help_open: bool,
    probe_rx: Option<Receiver<Option<HostProbe>>>,
    probe_at: Option<Instant>,
    pub pick_rx: Option<Receiver<(PickKind, Option<PathBuf>)>>,
    pub pending_action: Option<PendingAction>,
    pub exe_path: Option<PathBuf>,
    pub external: Option<ExternalRun>,
    pub external_progress: Option<f32>,
    backend: Option<Backend>,
    modal: Option<Modal>,
    worker_file_rx: Option<Receiver<Option<PathBuf>>>,
    snapshot: Option<SnapshotRun>,
}

struct Backend {
    cmd_tx: std::sync::mpsc::Sender<DeviceCommand>,
    event_rx: Receiver<DeviceEvent>,
}

pub enum Modal {
    Partitions { items: Vec<(String, u64, bool)> },
}

/// 已经从系统里认出来的、能主动跳进 EDL 的设备。
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HostProbe {
    Adb,
    Fastboot,
}

impl HostProbe {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Adb => "adb",
            Self::Fastboot => "fastboot",
        }
    }

    pub const fn hint(self) -> &'static str {
        match self {
            Self::Adb => "需要 USB 调试已开启 + 已 root（su）",
            Self::Fastboot => "需要 bootloader 已解锁，且设备停在 fastboot 模式",
        }
    }

    fn detect() -> Option<Self> {
        if crate::adb::has_device() {
            Some(Self::Adb)
        } else if crate::fastboot::has_device() {
            Some(Self::Fastboot)
        } else {
            None
        }
    }
}

/// Headless screenshot driver used while generating documentation images.
struct SnapshotRun {
    dir: PathBuf,
    pages: Vec<Page>,
    index: usize,
    tick: u32,
    waiting: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PendingAction {
    Scatter,
    ReadAll,
    WriteAll,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PickKind {
    Da,
    Preloader,
    Auth,
    Directory,
    File,
    Exe,
}

#[derive(Clone)]
pub struct LogLine {
    pub time: String,
    pub level: LogLevel,
    pub text: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    Info,
    Success,
    Warning,
    Error,
    Debug,
}

impl LogLevel {
    pub fn color(self) -> Color32 {
        match self {
            Self::Info => theme::info(),
            Self::Success => theme::success(),
            Self::Warning => theme::warning(),
            Self::Error => theme::danger(),
            Self::Debug => theme::text_muted(),
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Info => "信息",
            Self::Success => "成功",
            Self::Warning => "警告",
            Self::Error => "错误",
            Self::Debug => "调试",
        }
    }
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let ctx = &cc.egui_ctx;
        theme::install_fonts(ctx);

        let saved = GuiConfig::load();
        let saved_exe = saved.exe.clone();

        // 截图时可以指定主题：ANTUMBRA_GUI_THEME=claude-light
        let theme_id = std::env::var("ANTUMBRA_GUI_THEME")
            .ok()
            .and_then(|value| theme::ThemeId::from_slug(&value))
            .or_else(|| saved.theme.as_deref().and_then(theme::ThemeId::from_slug))
            .unwrap_or(theme::ThemeId::PenumbraDark);
        theme::set_theme(ctx, theme_id);

        // 没存过配置的老用户：以前选过 DA 文件就继续自定义，否则默认走内置。
        let da_mode = std::env::var("ANTUMBRA_GUI_DA_MODE")
            .ok()
            .and_then(|value| builtin::Mode::from_slug(&value))
            .or_else(|| saved.da_mode.as_deref().and_then(builtin::Mode::from_slug))
            .unwrap_or(if saved.da.is_some() { builtin::Mode::Custom } else { builtin::Mode::Builtin });
        let builtin_profile = builtin::by_id(saved.builtin.as_deref().unwrap_or(builtin::MT6993.id));

        let mut app = Self {
            page: Page::Dashboard,
            device: DeviceState {
                da_path: saved.da.clone(),
                preloader_path: saved.preloader.clone(),
                auth_path: saved.auth.clone(),
                ..DeviceState::default()
            },
            log: Vec::new(),
            backdrop: load_backdrop(ctx),
            theme: theme_id,
            da_mode,
            builtin_profile,
            probe: None,
            help_open: std::env::var("ANTUMBRA_GUI_HELP").as_deref() == Ok("1"),
            probe_rx: None,
            probe_at: None,
            pick_rx: None,
            pending_action: None,
            exe_path: saved_exe,
            external: None,
            external_progress: None,
            backend: None,
            modal: None,
            worker_file_rx: None,
            snapshot: init_snapshot(),
        };

        if app.snapshot.is_some() {
            // 截图时可以选：connected（默认）或 empty（空状态页）
            if std::env::var("ANTUMBRA_GUI_DEMO").as_deref() != Ok("empty") {
                app.seed_demo();
            }
        }

        app.push_log(LogLevel::Info, "Antumbra Studio 已启动");
        app.push_log(LogLevel::Debug, "等待设备进入 BROM / Preloader 模式");

        app
    }

    /// Opens the native file dialog on a helper thread so the interface keeps
    /// rendering while the user browses.
    /// 每 2.5 秒在后台看一眼系统里有没有 adb / fastboot 设备。
    /// 有的话概览页才给「重启到 EDL」入口——单纯靠这个提示，
    /// 不会让黑砖用户误以为必须先开机。
    fn poll_probe(&mut self) {
        if self.snapshot.is_some() {
            // 截图模式不跑真命令，用 ANTUMBRA_GUI_PROBE 指定
            self.probe = match std::env::var("ANTUMBRA_GUI_PROBE").as_deref() {
                Ok("adb") => Some(HostProbe::Adb),
                Ok("fastboot") => Some(HostProbe::Fastboot),
                _ => None,
            };
            return;
        }

        if let Some(rx) = &self.probe_rx {
            match rx.try_recv() {
                Ok(found) => {
                    self.probe = found;
                    self.probe_rx = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => self.probe_rx = None,
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }

        let wanted = self.page == Page::Dashboard
            && self.device.status == ConnStatus::Disconnected
            && self.external.is_none();

        if !wanted {
            self.probe = None;
            return;
        }

        if self.probe_rx.is_some() {
            return;
        }

        if self.probe_at.is_some_and(|last| last.elapsed() < Duration::from_millis(2500)) {
            return;
        }
        self.probe_at = Some(Instant::now());

        let (tx, rx) = mpsc::channel();
        self.probe_rx = Some(rx);
        std::thread::spawn(move || {
            let _ = tx.send(HostProbe::detect());
        });
    }

    pub fn pick_for(&mut self, kind: PickKind, action: Option<PendingAction>) {
        self.pending_action = action;
        self.pick_file(kind);
    }

    pub fn pick_file(&mut self, kind: PickKind) {
        if self.pick_rx.is_some() {
            return;
        }

        let (tx, rx) = mpsc::channel();
        self.pick_rx = Some(rx);

        std::thread::spawn(move || {
            let dialog = rfd::FileDialog::new();

            let dialog = match kind {
                PickKind::Da => dialog.add_filter("Download Agent", &["bin"]),
                PickKind::Preloader => dialog.add_filter("Preloader", &["bin"]),
                PickKind::Auth => dialog.add_filter("Auth", &["auth", "bin"]),
                PickKind::Exe => dialog.add_filter("antumbra", &["exe", ""]),
                PickKind::Directory | PickKind::File => dialog,
            };

            let picked = if kind == PickKind::Directory {
                dialog.pick_folder()
            } else {
                dialog.pick_file()
            };

            let _ = tx.send((kind, picked));
        });
    }

    fn poll_picks(&mut self) {
        let Some(rx) = &self.pick_rx else { return };

        match rx.try_recv() {
            Ok((kind, picked)) => {
                self.pick_rx = None;
                let Some(path) = picked else {
                    self.push_log(LogLevel::Debug, "已取消文件选择");
                    return;
                };

                let action_path = path.clone();
                let name = path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();

                match kind {
                    PickKind::Da => {
                        self.device.da_path = Some(path);
                        self.push_log(LogLevel::Success, format!("已选择 DA：{name}"));
                    }
                    PickKind::Preloader => {
                        self.device.preloader_path = Some(path);
                        self.push_log(LogLevel::Success, format!("已选择 Preloader：{name}"));
                    }
                    PickKind::Auth => {
                        self.device.auth_path = Some(path);
                        self.push_log(LogLevel::Success, format!("已选择 Auth：{name}"));
                    }
                    PickKind::Directory => {
                        self.push_log(LogLevel::Info, format!("已选择目录：{name}"));
                    }
                    PickKind::File => {
                        self.push_log(LogLevel::Info, format!("已选择文件：{name}"));
                    }
                    PickKind::Exe => {
                        self.exe_path = Some(path);
                        self.push_log(LogLevel::Success, format!("外部后端：{name}"));
                    }
                }

                self.persist_config();

                if let Some(action) = self.pending_action.take() {
                    self.run_pending(action, action_path);
                }
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                self.pick_rx = None;
            }
            Err(mpsc::TryRecvError::Empty) => {}
        }
    }

    /// Writes the current file selection to disk.
    pub fn persist_config(&self) {
        GuiConfig {
            da: self.device.da_path.clone(),
            preloader: self.device.preloader_path.clone(),
            auth: self.device.auth_path.clone(),
            exe: self.exe_path.clone(),
            theme: Some(self.theme.slug().to_string()),
            da_mode: Some(self.da_mode.slug().to_string()),
            builtin: Some(self.builtin_profile.id.to_string()),
        }
        .save();
    }

    /// 切换「内置 / 自定义」，并记住选择。
    pub fn set_da_mode(&mut self, mode: builtin::Mode) {
        if self.da_mode == mode {
            return;
        }
        self.da_mode = mode;
        self.persist_config();
        let text = match mode {
            builtin::Mode::Builtin => {
                format!("已切换到内置方案：{}", self.builtin_profile.label)
            }
            builtin::Mode::Custom => "已切换到自定义配置，请自己选 DA 文件".to_string(),
        };
        self.push_log(LogLevel::Info, text);
    }

    /// 切换主题并记住选择。
    pub fn set_theme(&mut self, ctx: &Context, id: theme::ThemeId) {
        if self.theme == id {
            return;
        }
        self.theme = id;
        theme::set_theme(ctx, id);
        self.persist_config();
        self.push_log(LogLevel::Debug, format!("主题已切换：{}", id.label()));
    }

    pub fn push_log(&mut self, level: LogLevel, text: impl Into<String>) {
        let time = chrono::Local::now().format("%H:%M:%S").to_string();
        self.log.push(LogLine { time, level, text: text.into() });
        if self.log.len() > 500 {
            self.log.remove(0);
        }
    }

    /* ------------------------------------------------------------- */
    /* Device session                                                */
    /* ------------------------------------------------------------- */

    pub fn start_session(&mut self) {
        if self.backend.is_some() {
            self.push_log(LogLevel::Debug, "已存在进行中的会话");
            return;
        }

        let (da_data, auth_data, preloader_data) = match self.da_mode {
            builtin::Mode::Builtin => {
                let profile = self.builtin_profile;
                let Some(auth_path) = profile.materialize_auth() else {
                    self.push_log(LogLevel::Error, "内置授权文件写入缓存失败，无法继续");
                    return;
                };

                // 核心库按路径读 all-in-one signature，所以内置的也要先落到缓存
                penumbra::da::xml::set_allinone_signature_path(&auth_path);
                self.push_log(
                    LogLevel::Info,
                    format!("使用内置方案：{}（{}）", profile.label, profile.chip),
                );

                (profile.da.to_vec(), Some(profile.auth.to_vec()), None)
            }
            builtin::Mode::Custom => {
                let Some(da_path) = self.device.da_path.clone() else {
                    self.push_log(LogLevel::Warning, "尚未选择 DA 文件，无法进入 DA 模式");
                    return;
                };

                let da_data = match std::fs::read(&da_path) {
                    Ok(data) => data,
                    Err(err) => {
                        self.push_log(LogLevel::Error, format!("无法读取 DA 文件：{err}"));
                        return;
                    }
                };

                let preloader_data = self
                    .device
                    .preloader_path
                    .as_ref()
                    .and_then(|path| std::fs::read(path).ok());

                let auth_data =
                    self.device.auth_path.as_ref().and_then(|path| std::fs::read(path).ok());

                // 天玑 9500 的 DA 授权包（all-in-one signature）也通过这个 Auth 文件选择：
                // 没有可用签名器时会用它走 SLA-overflow 绕过（见 core/src/da/xml/sla_overflow.rs）。
                if let Some(path) = &self.device.auth_path {
                    penumbra::da::xml::set_allinone_signature_path(path);
                }

                (da_data, auth_data, preloader_data)
            }
        };

        let params = ConnectParams {
            vid: None,
            pid: None,
            da_data: Some(da_data),
            preloader_data,
            auth_data,
        };

        let (cmd_tx, event_rx) = worker::spawn(params);
        self.backend = Some(Backend { cmd_tx, event_rx });
        self.device.status = ConnStatus::Connecting;
        self.push_log(LogLevel::Info, "正在等待设备接入…");
    }

    /// 自动进入 EDL：先让 worker 开始等端口，再用 adb / fastboot 把设备踢进去。
    /// 天玑机型的 preloader 窗口只有一两秒，所以顺序不能反。
    pub fn auto_enter_preloader(&mut self, way: HostProbe) {
        if self.device.status == ConnStatus::Disconnected {
            self.start_session();
        }
        self.push_log(LogLevel::Info, format!("正在用 {} 让设备重启到 EDL …", way.label()));
        let result = match way {
            HostProbe::Adb => crate::adb::reboot_edl(),
            HostProbe::Fastboot => crate::fastboot::reboot_edl(),
        };
        self.probe_at = None;
        match result {
            Ok(msg) => self.push_log(LogLevel::Success, msg),
            Err(err) => self.push_log(
                LogLevel::Error,
                format!("{err}\n可改用手动方式：关机 → 按住音量+ / 音量- → 插线"),
            ),
        }
    }

    pub fn stop_session(&mut self) {
        if self.external.is_some() {
            self.kill_external();
        }
        if let Some(backend) = self.backend.take() {
            let _ = backend.cmd_tx.send(DeviceCommand::Shutdown);
        }
        self.device = DeviceState {
            da_path: self.device.da_path.clone(),
            preloader_path: self.device.preloader_path.clone(),
            auth_path: self.device.auth_path.clone(),
            ..DeviceState::default()
        };
        self.modal = None;
        self.push_log(LogLevel::Info, "会话已结束");
    }

    /// Fills the interface with plausible data while generating screenshots.
    fn seed_demo(&mut self) {
        self.device.status = ConnStatus::Connected(ConnType::Da);
        let (hw_code, chip) = if self.da_mode == builtin::Mode::Builtin {
            (0x1471, format!("{} (Dimensity 9500)", self.builtin_profile.chip))
        } else {
            (0x766, "MT6765 (Helio P35)".to_string())
        };

        self.device.info = Some(DeviceInfo {
            hw_code,
            chip,
            soc_id: "2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a".to_string(),
            meid: "5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c".to_string(),
            secure_boot: true,
            serial_link_auth: true,
            download_auth: false,
            storage_bytes: 128 * 1024 * 1024 * 1024,
        });

        let partitions = [
            ("preloader", 4_194_304u64, 0x0u64),
            ("boot", 33_554_432, 0x1_000_000),
            ("recovery", 67_108_864, 0x3_000_000),
            ("vbmeta", 8_388_608, 0x7_000_000),
            ("system", 2_147_483_648, 0x9_000_000),
            ("vendor", 536_870_912, 0x89_000_000),
            ("userdata", 51_539_607_552, 0xA9_000_000),
            ("cache", 268_435_456, 0x100_000_000),
        ];

        self.device.partitions = partitions
            .iter()
            .map(|(name, size, address)| PartitionRow {
                name: (*name).to_string(),
                size: *size,
                address: *address,
            })
            .collect();

        self.device.progress = Some(Progress {
            label: "正在写入「system」…".to_string(),
            done: 118_000_000,
            total: 268_435_456,
        });
        self.device.busy = true;

        self.device.da_path = Some(PathBuf::from("/Users/demo/MTK_AllInOne_DA.bin"));
        self.device.preloader_path =
            Some(PathBuf::from("/Users/demo/preloader_k62v1_64_bsp.bin"));
        self.device.auth_path = Some(PathBuf::from("/Users/demo/auth_sv5.auth"));

        let chip = self.device.info.as_ref().map(|info| info.chip.clone()).unwrap_or_default();
        self.push_log(LogLevel::Success, format!("设备已连接：{chip}"));
        self.push_log(LogLevel::Info, "正在解析 scatter 文件…");
    }

    /// Queues one of the flashing actions running in the device thread.
    pub fn run_action(&mut self, index: usize) {
        if self.backend.is_none() {
            self.push_log(LogLevel::Warning, "请先连接设备");
            return;
        }

        if self.device.busy {
            self.push_log(LogLevel::Debug, "上一个操作尚未结束");
            return;
        }

        if let Some(backend) = &self.backend {
            let _ = backend.cmd_tx.send(DeviceCommand::RunAction(index));
            self.device.busy = true;
        }
    }

    pub fn require_connection(&mut self) -> bool {
        if self.backend.is_none() {
            self.push_log(LogLevel::Warning, "设备尚未连接");
            return false;
        }
        true
    }

    fn poll_worker(&mut self) {
        let Some(backend) = &self.backend else { return };

        let mut events = Vec::new();
        while let Ok(event) = backend.event_rx.try_recv() {
            events.push(event);
        }

        if matches!(backend.event_rx.try_recv(), Err(mpsc::TryRecvError::Disconnected)) {
            self.backend = None;
            self.device.status = ConnStatus::Disconnected;
        }

        for event in events {
            self.handle_device_event(event);
        }
    }

    fn handle_device_event(&mut self, event: DeviceEvent) {
        match event {
            DeviceEvent::StatusChanged(status) => {
                self.device.status = match status {
                    DeviceStatus::Disconnected => {
                        self.device.progress = None;
                        self.device.busy = false;
                        ConnStatus::Disconnected
                    }
                    DeviceStatus::Connecting => ConnStatus::Connecting,
                    DeviceStatus::Connected(kind) => ConnStatus::Connected(match kind {
                        penumbra::port::ConnectionType::Brom => ConnType::Brom,
                        penumbra::port::ConnectionType::Preloader => ConnType::Preloader,
                        penumbra::port::ConnectionType::Da => ConnType::Da,
                    }),
                };
            }

            DeviceEvent::Connected { devinfo, partitions, storage_bytes } => {
                let chip = devinfo
                    .chip
                    .map_or_else(|| "未知芯片".to_string(), |c| c.marketing_name().unwrap_or("未知").to_string());

                self.device.info = Some(DeviceInfo {
                    hw_code: devinfo.hw_code,
                    chip: chip.clone(),
                    soc_id: hex::encode(devinfo.soc_id),
                    meid: hex::encode(devinfo.meid),
                    secure_boot: devinfo.target_config & 0x1 != 0,
                    serial_link_auth: devinfo.target_config & 0x2 != 0,
                    download_auth: devinfo.target_config & 0x4 != 0,
                    storage_bytes,
                });

                self.device.partitions = partitions
                    .iter()
                    .map(|p| PartitionRow { name: p.name.clone(), size: p.size, address: p.address })
                    .collect();

                self.push_log(
                    LogLevel::Success,
                    format!("设备已连接：{}（{} 个分区）", chip, partitions.len()),
                );
            }

            DeviceEvent::PartitionsChanged(partitions) => {
                self.device.partitions = partitions
                    .iter()
                    .map(|p| PartitionRow { name: p.name.clone(), size: p.size, address: p.address })
                    .collect();
            }

            DeviceEvent::NeedPartitions => {
                self.device.busy = false;
                self.modal = Some(Modal::Partitions {
                    items: self
                        .device
                        .partitions
                        .iter()
                        .map(|p| (p.name.clone(), p.size, false))
                        .collect(),
                });
            }

            DeviceEvent::NeedFile { title, directories_only, extensions } => {
                self.open_worker_file(title, directories_only, extensions);
            }

            DeviceEvent::ProgressStart { total_bytes, message } => {
                self.device.busy = true;
                self.device.progress =
                    Some(Progress { label: message, done: 0, total: total_bytes });
            }

            DeviceEvent::ProgressUpdate { written, total, message } => {
                if let Some(progress) = &mut self.device.progress {
                    progress.done = written;
                    if let Some(total) = total {
                        progress.total = total;
                    }
                    if let Some(message) = message {
                        progress.label = message;
                    }
                }
            }

            DeviceEvent::ProgressFinish { message } => {
                self.device.progress = None;
                self.device.busy = false;
                self.push_log(LogLevel::Success, message);
            }

            DeviceEvent::HeaderStatus(message) => {
                self.device.last_message = Some(message);
            }

            DeviceEvent::ActivityChanged(activity) => {
                self.device.activity = format!("{activity:?}");
            }

            DeviceEvent::ActionFinished => {
                self.device.busy = false;
            }

            DeviceEvent::Error(message) => {
                self.device.progress = None;
                self.device.busy = false;
                self.push_log(LogLevel::Error, message);
            }

            DeviceEvent::Fatal(message) => {
                self.device.progress = None;
                self.device.busy = false;
                self.device.status = ConnStatus::Disconnected;
                self.push_log(LogLevel::Error, message);
                self.backend = None;
            }
        }
    }

    fn open_worker_file(
        &mut self,
        title: String,
        directories_only: bool,
        extensions: Option<Vec<&'static str>>,
    ) {
        if self.worker_file_rx.is_some() {
            return;
        }

        let (tx, rx) = mpsc::channel();
        self.worker_file_rx = Some(rx);

        std::thread::spawn(move || {
            let mut dialog = rfd::FileDialog::new().set_title(&title);

            if let Some(extensions) = &extensions {
                let owned: Vec<String> = extensions.iter().map(|e| (*e).to_string()).collect();
                let refs: Vec<&str> = owned.iter().map(String::as_str).collect();
                dialog = dialog.add_filter("支持的文件", &refs);
            }

            let picked =
                if directories_only { dialog.pick_folder() } else { dialog.pick_file() };

            let _ = tx.send(picked);
        });
    }

    fn poll_worker_file(&mut self) {
        let Some(rx) = &self.worker_file_rx else { return };

        match rx.try_recv() {
            Ok(picked) => {
                self.worker_file_rx = None;
                let command = picked.map_or(DeviceCommand::Cancel, DeviceCommand::FileChosen);
                if let Some(backend) = &self.backend {
                    let _ = backend.cmd_tx.send(command);
                }
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                self.worker_file_rx = None;
            }
            Err(mpsc::TryRecvError::Empty) => {}
        }
    }

    /* ------------------------------------------------------------- */
    /* External backend                                              */
    /* ------------------------------------------------------------- */

    pub fn external_mode(&self) -> bool {
        self.exe_path.is_some()
    }

    pub fn external_busy(&self) -> bool {
        self.external.is_some()
    }

    fn base_args(&self) -> Vec<String> {
        let mut args = Vec::new();

        // 内置方案的 DA / 授权也落到缓存，外部后端一样能用
        if self.da_mode == builtin::Mode::Builtin {
            if let Some(da) = self.builtin_profile.materialize_da() {
                args.push("-d".into());
                args.push(da.display().to_string());
            }
            if let Some(auth) = self.builtin_profile.materialize_auth() {
                args.push("-a".into());
                args.push(auth.display().to_string());
            }
            return args;
        }

        if let Some(da) = &self.device.da_path {
            args.push("-d".into());
            args.push(da.display().to_string());
        }
        if let Some(pl) = &self.device.preloader_path {
            args.push("-p".into());
            args.push(pl.display().to_string());
        }
        if let Some(auth) = &self.device.auth_path {
            args.push("-a".into());
            args.push(auth.display().to_string());
        }
        args
    }

    pub fn run_external(&mut self, command: &[String]) {
        if self.external.is_some() {
            self.push_log(LogLevel::Warning, "外部后端仍在运行，请等待完成");
            return;
        }

        let Some(exe) = self.exe_path.clone() else {
            self.push_log(LogLevel::Warning, "尚未设置 antumbra.exe 路径");
            return;
        };

        let mut args = self.base_args();
        args.extend(command.iter().cloned());

        self.push_log(
            LogLevel::Info,
            format!("$ {} {}", ExternalRun::exe_name(&exe), args.join(" ")),
        );

        match ExternalRun::spawn(&exe, &args) {
            Ok(run) => {
                self.external = Some(run);
                self.external_progress = Some(0.0);
                self.device.progress = Some(Progress {
                    label: "外部后端运行中…".to_string(),
                    done: 0,
                    total: 100,
                });
            }
            Err(err) => {
                self.push_log(LogLevel::Error, format!("无法启动外部后端：{err}"));
            }
        }
    }

    pub fn kill_external(&mut self) {
        if let Some(mut run) = self.external.take() {
            run.kill();
        }
        self.external_progress = None;
        self.device.progress = None;
        self.device.status = ConnStatus::Disconnected;
        self.push_log(LogLevel::Info, "已停止外部后端");
    }

    fn poll_external(&mut self) {
        let Some(run) = self.external.as_ref() else { return };
        let lines = run.drain();

        for (stream, raw) in lines {
            let text = clean(&raw);
            if text.is_empty() {
                continue;
            }
            if let Some(percent) = parse_percent(&raw) {
                self.external_progress = Some(percent);
                if let Some(progress) = &mut self.device.progress {
                    progress.done = (percent * 100.0) as u64;
                }
            }
            let level = match stream {
                Stream::Err => LogLevel::Debug,
                Stream::Out => LogLevel::Info,
            };
            self.push_log(level, text);
        }

        let code = self.external.as_mut().and_then(ExternalRun::finished);
        if let Some(code) = code {
            self.external = None;
            self.external_progress = None;
            self.device.progress = None;

            if code == 0 {
                self.push_log(LogLevel::Success, "外部后端执行完成");
                if matches!(self.device.status, ConnStatus::Disconnected) {
                    self.device.status = ConnStatus::Connected(ConnType::Da);
                    self.device.info = Some(DeviceInfo {
                        hw_code: 0,
                        chip: "外部后端会话".to_string(),
                        soc_id: String::new(),
                        meid: String::new(),
                        secure_boot: false,
                        serial_link_auth: false,
                        download_auth: false,
                        storage_bytes: 0,
                    });
                }
            } else {
                self.push_log(LogLevel::Error, format!("外部后端退出，代码 {code}"));
                self.device.status = ConnStatus::Disconnected;
            }
        }
    }

    fn run_pending(&mut self, action: PendingAction, path: PathBuf) {
        let path = path.display().to_string();
        match action {
            PendingAction::Scatter => self.run_external(&["scatter".into(), path]),
            PendingAction::ReadAll => self.run_external(&["read-all".into(), path]),
            PendingAction::WriteAll => self.run_external(&["write-all".into(), path]),
        }
    }

    /// Connects through the external binary and dumps the partition table.
    pub fn external_connect(&mut self) {
        if !self.external_mode() {
            self.start_session();
            return;
        }
        self.run_external(&["pgpt".to_string()]);
    }

    fn paint_backdrop(&mut self, ctx: &Context) {
        let rect = ctx.screen_rect();
        let painter = ctx.layer_painter(LayerId::background());

        // 渐变底色（浅色主题靠它，深色主题是照片的兜底）
        theme::paint_backdrop(&painter, rect);

        if theme::current().photo_backdrop && let Some(texture) = &self.backdrop {
            let size = texture.size_vec2();
            let uv = cover_uv(rect.size(), size);
            painter.image(texture.id(), rect, uv, Color32::WHITE);
        }

        // 顶部压暗，保证标题文字可读
        theme::paint_top_shade(&painter, rect);
    }

    fn sidebar(&mut self, ui: &mut Ui) {
        ui.add_space(6.0);
        brand(ui);
        ui.add_space(18.0);

        widgets::section_title(ui, "工作区");
        ui.add_space(4.0);

        for (page, label, icon) in Page::NAV {
            let selected = self.page == page;
            if widgets::nav_row(ui, icon, label, selected).clicked() {
                self.page = page;
            }
            ui.add_space(2.0);
        }

        ui.add_space(10.0);
        widgets::divider(ui);

        ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new(format!("v{}", env!("CARGO_PKG_VERSION")))
                    .size(11.0)
                    .color(theme::text_muted()),
            );
            ui.add_space(6.0);
            device_mini_card(ui, &self.device);
        });
    }
}

fn brand(ui: &mut Ui) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(34.0, 34.0), egui::Sense::hover());
        let painter = ui.painter();
        painter.circle_filled(rect.center(), 17.0, theme::accent_soft(40));
        painter.circle_stroke(
            rect.center(),
            17.0,
            egui::Stroke::new(1.0_f32, theme::accent_soft(120)),
        );
        // Crescent mark.
        let c = rect.center();
        painter.circle_filled(c, 8.5, theme::accent_hi());
        painter.circle_filled(c + vec2(4.0, -3.0), 7.0, theme::panel());

        ui.add_space(10.0);
        ui.vertical(|ui| {
            ui.label(
                egui::RichText::new("ANTUMBRA")
                    .size(15.0)
                    .strong()
                    .color(theme::text()),
            );
            ui.label(
                egui::RichText::new("STUDIO")
                    .size(10.5)
                    .color(theme::text_muted()),
            );
        });
    });
}

fn device_mini_card(ui: &mut Ui, device: &DeviceState) {
    let width = ui.available_width();
    let height = 62.0;
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), egui::Sense::hover());
    let painter = ui.painter();

    painter.rect(
        rect,
        egui::CornerRadius::same(12),
        theme::surface(),
        theme::border(),
        egui::StrokeKind::Inside,
    );

    let dot_center = egui::pos2(rect.left() + 16.0, rect.top() + 22.0);
    painter.circle_filled(dot_center, 3.5, device.status.color());

    painter.text(
        egui::pos2(rect.left() + 28.0, rect.top() + 22.0),
        egui::Align2::LEFT_CENTER,
        device.status.label(),
        egui::FontId::proportional(12.5),
        theme::text(),
    );

    painter.text(
        egui::pos2(rect.left() + 16.0, rect.top() + 42.0),
        egui::Align2::LEFT_CENTER,
        device.short_hint(),
        egui::FontId::proportional(11.0),
        theme::text_muted(),
    );
}

fn cover_uv(screen: Vec2, texture: Vec2) -> Rect {
    let screen_aspect = screen.x / screen.y.max(1.0);
    let texture_aspect = texture.x / texture.y.max(1.0);

    if screen_aspect > texture_aspect {
        let frac = texture_aspect / screen_aspect;
        let inset = (1.0 - frac) / 2.0;
        Rect::from_min_max(egui::pos2(0.0, inset), egui::pos2(1.0, 1.0 - inset))
    } else {
        let frac = screen_aspect / texture_aspect;
        let inset = (1.0 - frac) / 2.0;
        Rect::from_min_max(egui::pos2(inset, 0.0), egui::pos2(1.0 - inset, 1.0))
    }
}

fn load_backdrop(ctx: &Context) -> Option<TextureHandle> {
    let bytes = include_bytes!("../assets/backdrop.jpg");
    let image = image::load_from_memory(bytes).ok()?.to_rgba8();
    let size = [image.width() as usize, image.height() as usize];
    let pixels = image.into_raw();

    let color_image = egui::ColorImage::from_rgba_unmultiplied(size, &pixels);
    Some(ctx.load_texture("backdrop", color_image, TextureOptions::LINEAR))
}

fn init_snapshot() -> Option<SnapshotRun> {
    let dir = std::env::var_os("ANTUMBRA_GUI_SNAPSHOT")?;
    let pages = std::env::var("ANTUMBRA_GUI_PAGES").map_or_else(
        |_| vec![Page::Dashboard, Page::Settings, Page::Logs],
        |value| {
            value
                .split(',')
                .filter_map(Page::from_key)
                .collect::<Vec<_>>()
        },
    );

    Some(SnapshotRun {
        dir: PathBuf::from(dir),
        pages,
        index: 0,
        tick: 0,
        waiting: false,
    })
}

impl App {
    fn drive_snapshot(&mut self, ctx: &Context) {
        let Some(snap) = self.snapshot.as_mut() else { return };

        if snap.waiting {
            let image = ctx.input(|input| {
                input.events.iter().find_map(|event| match event {
                    Event::Screenshot { image, .. } => Some(image.clone()),
                    _ => None,
                })
            });

            if let Some(image) = image {
                let page = snap.pages[snap.index];
                let path = snap.dir.join(format!("gui-{}.png", page.key()));

                let _ = std::fs::create_dir_all(&snap.dir);
                let buffer: image::RgbaImage = image::ImageBuffer::from_raw(
                    image.size[0] as u32,
                    image.size[1] as u32,
                    image.pixels.iter().flat_map(|p| p.to_array()).collect::<Vec<u8>>(),
                )
                .expect("screenshot buffer");
                let _ = buffer.save(&path);

                eprintln!("snapshot: {}", path.display());

                snap.index += 1;
                snap.waiting = false;

                if snap.index >= snap.pages.len() {
                    std::process::exit(0);
                }
            }

            return;
        }

        snap.tick += 1;
        if snap.tick < 4 {
            ctx.request_repaint();
            return;
        }

        self.page = snap.pages[snap.index];
        ctx.request_repaint();
        ctx.send_viewport_cmd(ViewportCommand::Screenshot(UserData::default()));
        snap.waiting = true;
    }
}

impl App {
    fn modal_ui(&mut self, ctx: &Context) {
        let Some(Modal::Partitions { items }) = &mut self.modal else { return };

        let screen = ctx.screen_rect();

        egui::Area::new(egui::Id::new("modal-dim"))
            .order(egui::Order::Foreground)
            .fixed_pos(screen.left_top())
            .show(ctx, |ui| {
                let (rect, _) =
                    ui.allocate_exact_size(screen.size(), egui::Sense::click_and_drag());
                ui.painter().rect_filled(rect, 0, theme::scrim());
            });

        let mut confirm: Option<Vec<String>> = None;
        let mut cancel = false;

        egui::Area::new(egui::Id::new("modal-body"))
            .order(egui::Order::Foreground)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(theme::surface())
                    .stroke(theme::border())
                    .corner_radius(egui::CornerRadius::same(18))
                    .inner_margin(Margin::same(22))
                    .shadow(egui::epaint::Shadow {
                        offset: [0, 18],
                        blur: 48,
                        spread: 0,
                        color: theme::shadow(),
                    })
                    .show(ui, |ui| {
                        ui.set_width(440.0);

                        ui.label(
                            egui::RichText::new("选择分区")
                                .size(17.0)
                                .strong()
                                .color(theme::text()),
                        );
                        ui.add_space(4.0);
                        ui.label(
                            egui::RichText::new("勾选需要操作的分区，可使用搜索过滤。")
                                .size(12.0)
                                .color(theme::text_muted()),
                        );
                        ui.add_space(12.0);

                        let mut query = String::new();
                        ui.add(
                            egui::TextEdit::singleline(&mut query)
                                .hint_text("搜索分区…")
                                .desired_width(f32::INFINITY),
                        );
                        ui.add_space(8.0);

                        let query_lower = query.to_lowercase();
                        let visible: Vec<usize> = items
                            .iter()
                            .enumerate()
                            .filter(|(_, (name, _, _))| {
                                query_lower.is_empty()
                                    || name.to_lowercase().contains(&query_lower)
                            })
                            .map(|(i, _)| i)
                            .collect();

                        egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                            for index in visible {
                                let (name, size, selected) = &mut items[index];
                                let label = format!(
                                    "{}    {}",
                                    name,
                                    human_bytes::human_bytes(*size as f64)
                                );
                                let response =
                                    ui.selectable_label(*selected, egui::RichText::new(label).size(13.0));
                                if response.clicked() {
                                    *selected = !*selected;
                                }
                            }
                        });

                        ui.add_space(12.0);
                        widgets::divider(ui);
                        ui.add_space(10.0);

                        let picked: Vec<String> = items
                            .iter()
                            .filter(|(_, _, selected)| *selected)
                            .map(|(name, _, _)| name.clone())
                            .collect();

                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(format!("已选择 {} 个", picked.len()))
                                    .size(12.0)
                                    .color(theme::text_dim()),
                            );

                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let enabled = !picked.is_empty();
                                    if ui
                                        .add_enabled(
                                            enabled,
                                            egui::Button::new(
                                                egui::RichText::new("确认").size(13.0),
                                            )
                                            .fill(theme::accent())
                                            .corner_radius(egui::CornerRadius::same(9)),
                                        )
                                        .clicked()
                                    {
                                        confirm = Some(picked.clone());
                                    }

                                    if ui
                                        .add(
                                            egui::Button::new(
                                                egui::RichText::new("取消").size(13.0),
                                            )
                                            .corner_radius(egui::CornerRadius::same(9)),
                                        )
                                        .clicked()
                                    {
                                        cancel = true;
                                    }
                                },
                            );
                        });
                    });
            });

        if let Some(names) = confirm {
            if let Some(backend) = &self.backend {
                let _ = backend.cmd_tx.send(DeviceCommand::PartitionsChosen(names));
            }
            self.modal = None;
        } else if cancel {
            if let Some(backend) = &self.backend {
                let _ = backend.cmd_tx.send(DeviceCommand::Cancel);
            }
            self.modal = None;
        }
    }
}

impl eframe::App for App {
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.persist_config();
        if let Some(backend) = self.backend.take() {
            let _ = backend.cmd_tx.send(DeviceCommand::Shutdown);
        }
    }

    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        self.poll_probe();
        self.poll_picks();
        self.poll_external();
        self.poll_worker();
        self.poll_worker_file();

        if self.snapshot.is_some() {
            self.drive_snapshot(ctx);
        }

        self.paint_backdrop(ctx);
        ctx.request_repaint_after(std::time::Duration::from_millis(120));

        egui::SidePanel::left("nav")
            .exact_width(248.0)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(theme::sidebar())
                    .inner_margin(Margin::symmetric(14, 16)),
            )
            .show(ctx, |ui| {
                self.sidebar(ui);
            });

        self.modal_ui(ctx);

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(Color32::TRANSPARENT)
                    .inner_margin(Margin { left: 26, right: 38, top: 22, bottom: 22 }),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        match self.page {
                            Page::Dashboard => self.dashboard_page(ui),
                            Page::Flash => self.flash_page(ui),
                            Page::Partitions => self.partitions_page(ui),
                            Page::Backup => self.backup_page(ui),
                            Page::Bootloader => self.bootloader_page(ui),
                            Page::Logs => self.logs_page(ui),
                            Page::Settings => self.settings_page(ui),
                            Page::About => self.about_page(ui),
                        }
                    });
            });
    }
}
