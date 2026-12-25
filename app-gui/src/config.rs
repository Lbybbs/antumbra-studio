/*
    SPDX-License-Identifier: AGPL-3.0-or-later
    SPDX-FileCopyrightText: 2026 Shomy
*/

//! Small persisted settings file, so the selected images survive restarts.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct GuiConfig {
    #[serde(default)]
    pub da: Option<PathBuf>,
    #[serde(default)]
    pub preloader: Option<PathBuf>,
    #[serde(default)]
    pub auth: Option<PathBuf>,
    /// Optional path to an external `antumbra` binary used as a backend.
    #[serde(default)]
    pub exe: Option<PathBuf>,
    /// 界面主题（见 `theme::ThemeId::slug`）。
    #[serde(default)]
    pub theme: Option<String>,
    /// 取文件方式（见 `builtin::Mode::slug`）。
    #[serde(default)]
    pub da_mode: Option<String>,
    /// 内置方案 id（见 `builtin::Profile::id`）。
    #[serde(default)]
    pub builtin: Option<String>,
}

impl GuiConfig {
    pub fn path() -> Option<PathBuf> {
        dirs::config_dir().map(|dir| dir.join("antumbra-studio").join("config.toml"))
    }

    pub fn load() -> Self {
        let Some(path) = Self::path() else { return Self::default() };
        let Ok(text) = std::fs::read_to_string(path) else { return Self::default() };
        toml::from_str(&text).unwrap_or_default()
    }

    pub fn save(&self) {
        let Some(path) = Self::path() else { return };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(text) = toml::to_string_pretty(self) {
            let _ = std::fs::write(path, text);
        }
    }
}
