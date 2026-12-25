/*
    SPDX-License-Identifier: AGPL-3.0-or-later

    ADB 辅助：天玑机型的 BROM / Preloader 端口只在重启后的极短窗口内出现，
    按音量键在很多机型上会落到 fastboot（PID 0x201C）而不是 preloader。
    这里用 `adb shell su -c 'reboot edl'` 主动触发，配合 worker 的端口轮询，
    就能稳定抓到那个窗口。
*/

use std::process::Command;

/// adb 是否可用（PATH 里能找到）。
pub fn available() -> bool {
    Command::new("adb")
        .arg("version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// 当前 adb 是否能看到一个处于 `device` 状态的设备。
pub fn has_device() -> bool {
    match Command::new("adb").arg("devices").output() {
        Ok(out) => String::from_utf8_lossy(&out.stdout)
            .lines()
            .skip(1)
            .any(|line| line.split_whitespace().nth(1) == Some("device")),
        Err(_) => false,
    }
}

/// 触发 `reboot edl`。
///
/// 注意：命令成功时手机会立刻断开 adb，所以返回非 0 退出码是**正常现象**，
/// 这里只把「根本没法执行 adb」当作错误。
pub fn reboot_edl() -> Result<String, String> {
    if !available() {
        return Err("找不到 adb，请先安装 platform-tools 并加入 PATH".to_string());
    }
    if !has_device() {
        return Err("adb 看不到设备，请先开机并打开 USB 调试".to_string());
    }

    let out = Command::new("adb")
        .args(["shell", "su -c 'reboot edl'"])
        .output()
        .map_err(|e| format!("调用 adb 失败：{e}"))?;

    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    // 设备断开导致的报错属于正常
    if stderr.contains("no devices") || stderr.contains("closed") || stderr.is_empty() {
        Ok("已发出 reboot edl（手机稍后会自己回到系统，属正常）".to_string())
    } else {
        Err(format!("adb 返回：{stderr}"))
    }
}
