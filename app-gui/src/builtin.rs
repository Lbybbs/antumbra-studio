/*
    SPDX-License-Identifier: AGPL-3.0-or-later
    SPDX-FileCopyrightText: 2026 Shomy
*/

//! 内置方案：随程序提供的、经过验证的 DA 与授权文件。
//!
//! 用户无需自行准备 DA 文件：选择「内置方案」即可直接连接设备。目前仅包含**真机验证通过**的型号
//! （天玑 9500 / MT6993），未经验证的芯片不会添加。

use std::path::PathBuf;

/// 首页上的两种文件获取方式，二选一。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// 使用程序内置的 DA 与授权文件（目前仅天玑 9500）。
    Builtin,
    /// 用户自行选择 DA、Preloader 和 Auth 文件。
    Custom,
}

impl Mode {
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Builtin => "builtin",
            Self::Custom => "custom",
        }
    }

    pub fn from_slug(value: &str) -> Option<Self> {
        match value {
            "builtin" => Some(Self::Builtin),
            "custom" => Some(Self::Custom),
            _ => None,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Builtin => "内置方案",
            Self::Custom => "自定义配置",
        }
    }
}

/// 一档内置方案：一组已配置并验证过的文件。
#[derive(Clone, Copy)]
pub struct Profile {
    /// 写入配置文件的稳定标识。
    pub id: &'static str,
    /// 界面显示的名称。
    pub label: &'static str,
    /// 芯片/平台代号。
    pub chip: &'static str,
    /// 简要说明，标注适用机型与验证状态。
    pub note: &'static str,
    /// 是否通过真机测试。
    pub verified: bool,
    pub da: &'static [u8],
    pub auth: &'static [u8],
}

pub const MT6993: Profile = Profile {
    id: "mt6993",
    label: "天玑 9500（MT6993）",
    chip: "MT6993",
    note: "DA 与 all-in-one signature 已内置，实测可完成 DA SLA 溢出绕过并读取分区表。",
    verified: true,
    da: include_bytes!("../assets/builtin/mt6993/DA_MT6993_9500.bin"),
    auth: include_bytes!("../assets/builtin/mt6993/all-in-one-signature.bin"),
};

/// 所有内置方案。新增芯片时在此处添加条目。
pub const ALL: [&Profile; 1] = [&MT6993];

pub fn by_id(id: &str) -> &'static Profile {
    ALL.iter().copied().find(|profile| profile.id == id).unwrap_or(&MT6993)
}

impl Profile {
    /// 把内置文件落到缓存目录，返回路径。
    ///
    /// 核心库是按路径读 all-in-one signature 的（`set_allinone_signature_path`），
    /// 外部后端也只认路径，所以这里落地一次、之后复用。
    fn materialize(&self, file: &str, bytes: &'static [u8]) -> Option<PathBuf> {
        let dir = dirs::cache_dir()?.join("antumbra-studio").join("builtin");
        std::fs::create_dir_all(&dir).ok()?;

        let path = dir.join(format!("{}-{}", self.id, file));
        let up_to_date = std::fs::metadata(&path)
            .map(|meta| meta.len() == bytes.len() as u64)
            .unwrap_or(false);

        if !up_to_date {
            std::fs::write(&path, bytes).ok()?;
        }

        Some(path)
    }

    pub fn materialize_da(&self) -> Option<PathBuf> {
        self.materialize("da.bin", self.da)
    }

    pub fn materialize_auth(&self) -> Option<PathBuf> {
        self.materialize("all-in-one-signature.bin", self.auth)
    }

    /// 界面上给人看的 DA 名字（内置的不显示路径）。
    pub fn da_label(&self) -> String {
        format!("内置 · {}", self.chip)
    }

    pub fn auth_label(&self) -> String {
        "内置 · all-in-one signature".to_string()
    }
}
