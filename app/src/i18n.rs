/*
    SPDX-License-Identifier: AGPL-3.0-or-later
    SPDX-FileCopyrightText: 2026 Shomy
*/

#![allow(dead_code)]

//! TUI 文案与本地化。
//!
//! The command line interface keeps its original English output; everything
//! rendered by the terminal interface goes through the helpers in this module
//! so the wording stays consistent.

pub const APP_NAME: &str = "ANTUMBRA";
pub const APP_TAGLINE: &str = "MediaTek 设备刷机工具箱";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/* ---------------- 主菜单 ---------------- */

pub const MENU_ENTER_DA: &str = "进入 DA 模式";
pub const MENU_ENTER_DA_DESC: &str = "连接设备并进入 Download Agent（DA）模式。";

pub const MENU_SELECT_DA: &str = "选择 DA 文件";
pub const MENU_SELECT_DA_DESC: &str = "指定自定义 Download Agent 文件（.bin）。";

pub const MENU_SELECT_PRELOADER: &str = "选择 Preloader";
pub const MENU_SELECT_PRELOADER_DESC: &str = "指定自定义 Preloader 文件（.bin）。";

pub const MENU_SELECT_AUTH: &str = "选择 Auth 文件";
pub const MENU_SELECT_AUTH_DESC: &str = "为安全启动设备指定 BROM Auth 文件。";

pub const MENU_OPTIONS: &str = "设置";
pub const MENU_OPTIONS_DESC: &str = "调整主题、兼容性与在线认证。";

pub const MENU_QUIT: &str = "退出";
pub const MENU_QUIT_DESC: &str = "退出 Antumbra。";

pub const MENU_START: &str = "开始";
pub const MENU_DETAIL: &str = "说明";

pub const FILES_TITLE: &str = "当前文件";
pub const FILE_DA: &str = "DA";
pub const FILE_PRELOADER: &str = "Preloader";
pub const FILE_AUTH: &str = "Auth";
pub const FILE_NONE: &str = "未选择";

/* ---------------- 设备页 ---------------- */

pub const ACTIONS_TITLE: &str = "操作";
pub const DEVICE_INFO_TITLE: &str = "设备信息";
pub const PARTITIONS_TITLE: &str = "分区";
pub const BACK_TO_MENU: &str = "返回主菜单";

pub const STATUS_DISCONNECTED: &str = "未连接";
pub const STATUS_CONNECTING: &str = "连接中";
pub const STATUS_CONNECTED: &str = "已连接";
pub const STATUS_READY: &str = "就绪";
pub const STATUS_BUSY: &str = "忙碌";
pub const STATUS_READING: &str = "读取中";
pub const STATUS_WRITING: &str = "写入中";
pub const STATUS_ERASING: &str = "擦除中";

pub const CONN_BROM: &str = "BROM";
pub const CONN_PRELOADER: &str = "Preloader";
pub const CONN_DA: &str = "DA";

pub const LABEL_HW_CODE: &str = "硬件代号";
pub const LABEL_CHIP: &str = "芯片型号";
pub const LABEL_SOC_ID: &str = "SOC ID";
pub const LABEL_MEID: &str = "MEID";
pub const LABEL_SBC: &str = "安全启动";
pub const LABEL_SLA: &str = "链路认证";
pub const LABEL_DAA: &str = "代理认证";
pub const YES: &str = "是";
pub const NO: &str = "否";

pub const WAITING_TITLE: &str = "等待设备连接";
pub const WAITING_HINT: &str = "请将设备置于 BOOTROM 或 Preloader 模式后接入 USB。";

pub const IDLE_OPERATION: &str = "当前没有进行中的操作";

pub const DEVICE_NOT_CONNECTED: &str = "设备尚未连接";
pub const NO_DA_SELECTED: &str = "尚未选择 DA 文件，请先在主菜单中选择。";

/* ---------------- 设置页 ---------------- */

pub const SETTINGS_TITLE: &str = "设置";
pub const SECTION_INTERFACE: &str = "界面";
pub const SECTION_AUTH: &str = "在线认证";

pub const OPT_THEME: &str = "主题";
pub const OPT_THEME_DESC: &str = "选择界面配色方案";
pub const OPT_COMPAT: &str = "兼容模式";
pub const OPT_COMPAT_DESC: &str = "仅使用 ASCII 字符，适配老旧终端";
pub const OPT_STARS: &str = "背景星空";
pub const OPT_STARS_DESC: &str = "在背景中绘制动态星点";
pub const OPT_ONLINE_AUTH: &str = "在线认证";
pub const OPT_ONLINE_AUTH_DESC: &str = "启用远程 SLA 认证";
pub const OPT_ENDPOINT: &str = "认证地址";
pub const OPT_ENDPOINT_DESC: &str = "远程认证服务端点";
pub const OPT_USERNAME: &str = "用户名";
pub const OPT_USERNAME_DESC: &str = "认证账号";
pub const OPT_PASSWORD: &str = "密码";
pub const OPT_PASSWORD_DESC: &str = "认证密码";
pub const BACK: &str = "返回";

/* ---------------- 通用 ---------------- */

pub const OK: &str = "确定";
pub const CANCEL: &str = "取消";
pub const CONFIRM: &str = "确认";
pub const YES_BUTTON: &str = "是";
pub const NO_BUTTON: &str = "否";

pub const HINT_NAV: &str = "导航";
pub const HINT_SELECT: &str = "选择";
pub const HINT_TOGGLE: &str = "切换";
pub const HINT_CONFIRM: &str = "确认";
pub const HINT_BACK: &str = "返回";
pub const HINT_CANCEL: &str = "取消";
pub const HINT_NEXT: &str = "下一个";
pub const HINT_PREV: &str = "上一个";
pub const HINT_QUIT: &str = "退出";

pub const BUSY_HINT: &str = "正在执行操作…";

pub const DIALOG_ERROR_TITLE: &str = "错误";
pub const DIALOG_INFO_TITLE: &str = "提示";
pub const DIALOG_NOTICE_TITLE: &str = "确认";

/* ---------------- 文件浏览器 ---------------- */

pub const EXPLORER_NEW_FOLDER: &str = "新建文件夹";
pub const EXPLORER_PATH: &str = "当前位置";
pub const EXPLORER_EMPTY: &str = "（空目录）";
pub const EXPLORER_SELECT_FILE: &str = "选择文件";
pub const EXPLORER_SELECT_DIR: &str = "选择目录";

/// Translates the English action labels defined in `pages::device::actions`
/// into their Chinese UI counterparts.
pub fn action_label(label: &str) -> &'static str {
    match label {
        "Read Partition" => "读取分区",
        "Write Partition" => "写入分区",
        "Erase Partition" => "擦除分区",
        "Dump all partitions" => "备份全部分区",
        "Write all partitions" => "写入全部分区",
        "Flash from scatter file" => "按 Scatter 刷机",
        "Read RPMB" => "读取 RPMB",
        "Write RPMB" => "写入 RPMB",
        "Erase RPMB" => "擦除 RPMB",
        "Lock Bootloader" => "锁定 Bootloader",
        "Unlock Bootloader" => "解锁 Bootloader",
        _ => "未知操作",
    }
}

/// A one line explanation shown next to the selected action.
pub fn action_description(label: &str) -> &'static str {
    match label {
        "Read Partition" => "导出所选分区为镜像",
        "Write Partition" => "为所选分区写入镜像",
        "Erase Partition" => "清除所选分区内容",
        "Dump all partitions" => "备份全部分区到目录",
        "Write all partitions" => "从目录还原全部分区",
        "Flash from scatter file" => "按 scatter 批量刷写",
        "Read RPMB" => "读取并保存 RPMB",
        "Write RPMB" => "写入 RPMB 备份",
        "Erase RPMB" => "擦除 RPMB",
        "Lock Bootloader" => "重新锁定 Bootloader",
        "Unlock Bootloader" => "解锁 Bootloader",
        _ => "",
    }
}
