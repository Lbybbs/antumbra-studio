/*
    SPDX-License-Identifier: AGPL-3.0-or-later
    SPDX-FileCopyrightText: 2026 Shomy
*/

//! 内置方案：随程序编译进来的、验证过的 DA / 授权文件。
//!
//! 用户不用再自己去找 DA：选「内置方案」就能直接连设备。目前只放**真机验证过**的一档
//! （天玑 9500 / MT6993），没验证过的芯片不往里塞。

use std::path::PathBuf;

/// 首页上的两种取文件方式，二选一。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// 用程序自带的那套（目前只有天玑 9500）。
    Builtin,
    /// 用户自己选 DA / Preloader / Auth。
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

/// 一档内置方案：一组已经配好、验证过的文件。
#[derive(Clone, Copy)]
pub struct Profile {
    /// 写进配置文件的稳定 id。
    pub id: &'static str,
    /// 界面上显示的名字。
    pub label: &'static str,
    /// 芯片/平台代号。
    pub chip: &'static str,
    /// 一小句说明，写清适用机型和验证状态。
    pub note: &'static str,
    /// 真机跑通过没有。
    pub verified: bool,
    pub da: &'static [u8],
    pub auth: &'static [u8],
}

pub const MT6993: Profile = Profile {
    id: "mt6993",
    label: "天玑 9500（MT6993）",
    chip: "MT6993",
    note: "DA + all-in-one signature 已内置，实测能完成 DA SLA 溢出绕过并读通分区表。",
    verified: true,
    da: include_bytes!("../assets/builtin/mt6993/DA_MT6993_9500.bin"),
    auth: include_bytes!("../assets/builtin/mt6993/all-in-one-signature.bin"),
};

/// 所有内置方案。加新芯片就在这里加一条。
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
