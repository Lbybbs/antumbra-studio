# Antumbra Studio

> 面向 MediaTek（联发科）设备的图形化刷机 / 救砖工具箱：玻璃拟态界面（默认奶油白）、全中文化、开箱即用。
> 协议内核来自 [shomykohai/penumbra](https://github.com/shomykohai/penumbra)，遵循 **AGPL-3.0-or-later** 许可。

[![CI](https://github.com/Lbybbs/antumbra-studio/actions/workflows/ci.yml/badge.svg)](https://github.com/Lbybbs/antumbra-studio/actions/workflows/ci.yml)
[![Release](https://github.com/Lbybbs/antumbra-studio/actions/workflows/release.yml/badge.svg)](https://github.com/Lbybbs/antumbra-studio/actions/workflows/release.yml)

<p align="center">
  <img src="./docs/content/assets/gui-dashboard.jpg" alt="Antumbra Studio" width="900">
</p>

<details>
<summary><b>更多界面截图</b></summary>

| | |
|---|---|
| ![](./docs/content/assets/gui-partitions.jpg) | ![](./docs/content/assets/gui-flash.jpg) |
| ![](./docs/content/assets/gui-backup.jpg) | ![](./docs/content/assets/gui-bootloader.jpg) |
| ![](./docs/content/assets/gui-settings.jpg) | ![](./docs/content/assets/gui-logs.jpg) |

终端界面（TUI）：

![](./docs/content/assets/antumbra-welcome.png)

</details>

## ✨ 特性

- **Antumbra Studio** 图形界面：概览、刷机、分区、备份与还原、Bootloader、运行日志、设置、关于
- **4 套配色**：默认 Claude 浅色（奶油白），另有 Claude 深色、Penumbra 深色 / 浅色，设置里一键切换并记住
- **内置方案**：天玑 9500 的 DA + 授权文件随程序提供，开箱即用，不用自己找文件
- 同时支持 **V5（XFlash）** 与 **V6（XML）** 两代 DA 协议
- 分区读写 / 擦除 / 刷机、scatter 线刷、全量备份与还原
- **天玑 9500（MT6993）救砖**：自动进 Preloader、DA SLA 溢出绕过（CVE-2026-68600）
- 解锁 / 回锁 Bootloader（seccfg）、RPMB 操作、任意内存读写（可被利用的设备）
- 命令行 / TUI 前端 `antumbra`，适合脚本化与远程环境

## 🚀 快速开始

### 构建

```sh
# 桌面界面（Antumbra Studio）
cargo run -p antumbra-gui

# 终端界面 / 命令行
cargo run -p antumbra -- --tui
```

### 系统依赖

| 平台 | 依赖 |
| --- | --- |
| Windows | MediaTek VCOM 驱动；`linecode`（Kamakiri2）等 exploit 需要 WinUSB / libusb（[Zadig](https://zadig.akeo.ie/)） |
| Linux | `libudev`、`libusb`、X11 / Wayland 开发包；当前用户加入 `dialout` 组 |
| macOS | `libusb`（`brew install libusb`） |

### 连接设备

程序会按 `nusb (WinUSB) → libusb → serial (CDC/VCOM)` 的顺序自动探测端口，
并在设备重新枚举期间自动重试打开端口。

- **Windows**：BROM / Preloader 需要 WinUSB 驱动（Zadig），或安装 MediaTek 官方 VCOM 驱动走串口后端。
- **macOS / Linux**：确保当前用户有 USB 访问权限。

## 🎨 主题

**设置 → 外观** 里可以实时切换，选择会写进配置文件，下次启动直接生效。

| Penumbra 浅色 | Claude 浅色 | Claude 深色 |
|---|---|---|
| ![](./docs/content/assets/theme-penumbra-light.jpg) | ![](./docs/content/assets/theme-claude-light.jpg) | ![](./docs/content/assets/theme-claude-dark.jpg) |

默认的 Penumbra 深色（玻璃拟态 + 背景照片）保持不变；浅色两套用纯色纵向渐变打底，
不需要额外素材。所有颜色都收在 `app-gui/src/theme.rs` 的 `Palette` 里，加一套新主题只要再写一个常量。

<p align="center">
  <img src="./docs/content/assets/theme-picker.jpg" alt="主题选择器" width="820">
</p>

## 📦 内置方案 / 自定义配置

概览页顶上两个标签，二选一（没选中的灰着，随时点回来）：

- **内置方案**（默认）：程序自带 DA 与授权文件，选一下就能「进入 DA 模式」。
  目前只有**天玑 9500（MT6993）**一档，因为只有它真机验证过；其它芯片请切到自定义。
- **自定义配置**：自己选 Download Agent / Preloader / Auth 文件，老流程照旧。

内置文件放在 `app-gui/assets/builtin/`，编译时打进可执行文件（不额外下载），
来源与声明见 [那份 README](app-gui/assets/builtin/README.md)。想加新的一档，在
`app-gui/src/builtin.rs` 里加个 `Profile` 就行。

> CLI（`antumbra`）目前还得自己用 `--da` 指定文件，内置方案暂时只在 GUI 里生效。

## 🛠 天玑 9500（MT6993）救砖

### 进入 EDL（BROM / Preloader）

很多天玑机型按音量键会落到 **fastboot**（PID `0x201C`）而不是 BROM / Preloader，
所以「设备列表里看不到手机」通常是这个原因。

**手机开不了机（典型救砖场景）**：关机 → 按住音量上 / 音量下 → 插线，
然后在概览页选好 DA、点「进入 DA 模式」。天玑 9500 连 DA 都不用找——首页选「内置方案」就行。

**手机还能开机**：插上线后概览页会自己认出设备（`adb` 或 `fastboot`），
这时才出现一行小字「检测到已开机的设备 → 重启到 EDL」——
点了会先开始轮询端口，再用 `adb shell su -c 'reboot edl'`（或 `fastboot oem edl`）把设备踢进去。
Preloader 端口只出现一两秒，程序以 50ms 间隔轮询，正常都能抓到。

前置条件：adb 需要 USB 调试 + root（`su`）；fastboot 需要 bootloader 已解锁。
两个都不可用时，回到上面的手动方式。

什么都没认到的时候，概览页会多一行「**找不到设备？展开救砖步骤**」，
点开就是逐步指引（关机 → 按住音量键 → 插线 → 对端口号），不用翻文档：

<p align="center">
  <img src="./docs/content/assets/gui-rescue-help.jpg" alt="救砖步骤" width="820">
</p>

### DA SLA 绕过（CVE-2026-68600）

天玑 9500 的 DA 要求 DA SLA 签名，而内置 keyring 里没有对应的 key（`No signer available for DA SLA`）。
在 **Auth 文件** 里选上 all-in-one signature（`all-in-one-signature.bin`，209,088 字节）后，
`handle_sla` 在没有可用签名器时会自动尝试：

1. 发 `CMD:SECURITY-SET-ALLINONE-SIGNATURE`，把 all-in-one signature 传给 DA（`source_file` 用 Auth 文件路径）；
2. 发 `CMD:SECURITY-SET-FLASH-POLICY`，把要下载的字节数报成 `0xFFFFFFFD`：
   DA 里 `malloc(size + 4)` 是 32 位运算，`0xFFFFFFFD + 4` 回绕成 `1`（只分配 1 字节），
   随后下载循环仍按 `packet_length` 往缓冲区写 —— 写入构造好的 payload 后，用坏包头发一个 abort 帧打断下载；
3. 等 3 秒让 DA 的出错路径跑完，再用普通 `READ-PARTITION misc` 探测：
   能收到数据（`READ-PARTITION answered with N bytes — full access`）就说明权限已放开。

仅对**没打 CVE-2026-68600 补丁的旧 DA** 有效（如 `MTK_DA_v6_2026-05-14`）；修补过的 DA 会返回错误，
程序会照旧报 `No signer available for DA SLA`。溢出 payload（376 字节）按 MT6993 的 DA2 地址（`0x80000000`）构造，
换别的 DA 不一定适用。

代码在 `core/src/da/xml/sla_overflow.rs`。all-in-one signature 路径优先级：
GUI / CLI 的 Auth 文件路径 → 环境变量 `PENUMBRA_ALLINONE_SIG` → 当前目录的 `all-in-one-signature.bin`。

## 🔌 外部后端

如果设备需要上游二进制里才有的 SLA 绕过，可以在 **设置 → 外部后端** 里指定 `antumbra.exe`。
指定后，刷机、备份、还原等动作会交给该程序执行，界面负责文件选择、参数组装与输出展示；
原生 worker 仍然保留，清除路径后即恢复。

注意：外部后端每次操作都是独立进程，操作前请让设备重新进入 BROM / Preloader 模式；
分区列表在外部模式下暂不解析，具体信息请看「运行日志」。

## 🧭 两个前端

| 前端 | 可执行文件 | 说明 |
| --- | --- | --- |
| GUI | `antumbra-gui` | 桌面图形界面，深色玻璃拟态风格，适合日常刷机与备份 |
| TUI / CLI | `antumbra` | 终端界面与命令行，适合脚本化与远程环境 |

## 📁 目录结构

```
core/       penumbra-mtk 协议内核（V5 / V6、exploit、auth）
app/        antumbra —— CLI 与 TUI
app-gui/    antumbra-gui —— Antumbra Studio 桌面界面
scripts/    打包 / 版本号 / 发行脚本
.github/    自动 CI 与手动发行工作流
docs/       文档与截图资源
```

## 🧪 构建与发行

- **自动 CI**：每次 push 到 `main`、每个 PR 都会跑格式检查、clippy、单元测试，外加 Linux / macOS / Windows 三平台构建。
- **手动发行**：`Actions → Release → Run workflow`，填版本号、选 `stable` 或 `rc`、写自定义发行说明；本地也可以一条命令：

```sh
scripts/release.sh 2.1.0-rc.1 --rc --notes "修了天玑 9500 的 SLA 绕过"
```

- 打包细节、版本号约定、出问题怎么办，见 [docs/RELEASING.md](docs/RELEASING.md)。

## 🤝 贡献

| 贡献者 | 说明 |
| --- | --- |
| **Lbybbs** | 项目维护 · 天玑 9500 救砖适配 |
| **@Awa昴**（酷安） | 天玑 9500 救砖适配 |
| **糯米** | DA SLA 溢出绕过（`sla_overflow`） |

欢迎到 [仓库](https://github.com/Lbybbs/antumbra-studio) 提交 Issue / PR。

## 🙏 致谢

- [shomykohai/penumbra](https://github.com/shomykohai/penumbra) 与 [hacc](https://github.com/shomykohai/hacc)——协议内核与文档
- [ChimeraTool team](https://chimeratool.com/)——heapb8 的原始逆向
- [R0rt1z2](https://github.com/R0rt1z2)——Carbonara 等 exploit 与 writeup
- [mtkclient](https://github.com/bkerler/mtkclient) 等社区项目

## 📄 许可

本项目遵循 **GNU Affero General Public License v3 or later（AGPL-3.0-or-later）**，详见 [LICENSE](LICENSE)。

Logo by [@archaeopteryz](https://github.com/archaeopteryz)，保留所有权利；仅允许用于引用 "Penumbra" / "Antumbra" 的场合。
