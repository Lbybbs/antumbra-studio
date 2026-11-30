/*
    SPDX-License-Identifier: AGPL-3.0-or-later
    SPDX-FileCopyrightText: 2026 Shomy
*/

//! Device model shared by every page.
//!
//! This mirrors what the worker thread reports, but stays a plain value so the
//! immediate-mode UI can read it without locking.

pub mod actions;
pub mod scatter;
pub mod worker;

use std::path::PathBuf;

use egui::Color32;

use crate::theme;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum ConnType {
    #[default]
    Brom,
    Preloader,
    Da,
}

impl ConnType {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Brom => "BROM",
            Self::Preloader => "Preloader",
            Self::Da => "DA",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum ConnStatus {
    #[default]
    Disconnected,
    Connecting,
    Connected(ConnType),
}

impl ConnStatus {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Disconnected => "未连接",
            Self::Connecting => "正在连接",
            Self::Connected(_) => "已连接",
        }
    }

    pub const fn color(self) -> Color32 {
        match self {
            Self::Disconnected => theme::TEXT_MUTED,
            Self::Connecting => theme::WARNING,
            Self::Connected(_) => theme::SUCCESS,
        }
    }

    pub const fn is_connected(self) -> bool {
        matches!(self, Self::Connected(_))
    }
}

#[derive(Clone, Default)]
pub struct DeviceInfo {
    pub hw_code: u16,
    pub chip: String,
    pub soc_id: String,
    pub meid: String,
    pub secure_boot: bool,
    pub serial_link_auth: bool,
    pub download_auth: bool,
    pub storage_bytes: u64,
}

#[derive(Clone)]
pub struct PartitionRow {
    pub name: String,
    pub size: u64,
    pub address: u64,
}

pub struct Progress {
    pub label: String,
    pub done: u64,
    pub total: u64,
}

impl Progress {
    pub fn ratio(&self) -> f32 {
        if self.total == 0 { 0.0 } else { (self.done as f32 / self.total as f32).clamp(0.0, 1.0) }
    }
}

#[derive(Default)]
pub struct DeviceState {
    pub status: ConnStatus,
    pub info: Option<DeviceInfo>,
    pub partitions: Vec<PartitionRow>,
    pub activity: String,
    pub progress: Option<Progress>,
    pub da_path: Option<PathBuf>,
    pub preloader_path: Option<PathBuf>,
    pub auth_path: Option<PathBuf>,
    pub busy: bool,
    pub last_message: Option<String>,
}

impl DeviceState {
    pub fn short_hint(&self) -> String {
        match self.status {
            ConnStatus::Disconnected => "等待设备接入".to_string(),
            ConnStatus::Connecting => "正在握手…".to_string(),
            ConnStatus::Connected(_) => {
                self.info.as_ref().map_or_else(|| "已就绪".into(), |i| i.chip.clone())
            }
        }
    }

    pub fn partition_count(&self) -> usize {
        self.partitions.len()
    }

    pub fn capacity(&self) -> Option<u64> {
        self.info.as_ref().and_then(|i| (i.storage_bytes > 0).then_some(i.storage_bytes))
    }

    pub fn file_name(path: &Option<PathBuf>) -> Option<String> {
        path.as_ref()
            .map(|p| p.file_name().unwrap_or_default().to_string_lossy().to_string())
    }
}
