/*
    SPDX-License-Identifier: AGPL-3.0-or-later

    fastboot 辅助：设备落在 fastboot（天玑机型 PID 0x201C）时，
    用 `fastboot oem edl` 让机器自己跳进下载模式，省得用户去按组合键。
*/

use std::process::Command;

/// fastboot 是否可用（PATH 里能找到）。
pub fn available() -> bool {
    Command::new("fastboot")
        .arg("--version")
        .output()
        .map(|out| out.status.success())
        .unwrap_or(false)
}

/// 当前 fastboot 是否能看到设备。
pub fn has_device() -> bool {
    if !available() {
        return false;
    }
    match Command::new("fastboot").arg("devices").output() {
        Ok(out) => String::from_utf8_lossy(&out.stdout)
            .lines()
            .any(|line| !line.trim().is_empty()),
        Err(_) => false,
    }
}

/// 让 fastboot 里的设备进入 EDL。
pub fn reboot_edl() -> Result<String, String> {
    if !available() {
        return Err("找不到 fastboot，请先安装 platform-tools 并加入 PATH".to_string());
    }
    if !has_device() {
        return Err("fastboot 看不到设备，请确认设备还在 fastboot 模式".to_string());
    }

    let out = Command::new("fastboot")
        .args(["oem", "edl"])
        .output()
        .map_err(|err| format!("调用 fastboot 失败：{err}"))?;

    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let lower = text.to_lowercase();

    // 进 EDL 的瞬间设备会断开，fastboot 报错是正常的
    if lower.contains("fail") || lower.contains("unknown") || lower.contains("not allowed") {
        Err(format!("fastboot 返回：{}", text.trim()))
    } else {
        Ok("已让 fastboot 设备进入 EDL（设备会断开，属正常）".to_string())
    }
}
