/*
    SPDX-License-Identifier: AGPL-3.0-or-later
    SPDX-FileCopyrightText: 2026 Shomy
*/

pub mod about;
pub mod backup;
pub mod bootloader;
pub mod dashboard;
pub mod flash;
pub mod logs;
pub mod partitions;
pub mod settings;

use crate::icons::Icon;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Dashboard,
    Flash,
    Partitions,
    Backup,
    Bootloader,
    Logs,
    Settings,
    About,
}

impl Page {
    pub fn from_key(key: &str) -> Option<Self> {
        Some(match key {
            "dashboard" => Self::Dashboard,
            "flash" => Self::Flash,
            "partitions" => Self::Partitions,
            "backup" => Self::Backup,
            "bootloader" => Self::Bootloader,
            "logs" => Self::Logs,
            "settings" => Self::Settings,
            "about" => Self::About,
            _ => return None,
        })
    }

    pub const fn key(self) -> &'static str {
        match self {
            Self::Dashboard => "dashboard",
            Self::Flash => "flash",
            Self::Partitions => "partitions",
            Self::Backup => "backup",
            Self::Bootloader => "bootloader",
            Self::Logs => "logs",
            Self::Settings => "settings",
            Self::About => "about",
        }
    }

    pub const NAV: [(Page, &'static str, Icon); 8] = [
        (Page::Dashboard, "概览", Icon::Dashboard),
        (Page::Flash, "刷机", Icon::Flash),
        (Page::Partitions, "分区", Icon::Partitions),
        (Page::Backup, "备份与还原", Icon::Backup),
        (Page::Bootloader, "Bootloader", Icon::Shield),
        (Page::Logs, "运行日志", Icon::Terminal),
        (Page::Settings, "设置", Icon::Settings),
        (Page::About, "关于", Icon::Info),
    ];
}

