# Penumbra · Antumbra Studio

> 这是 [shomykohai/penumbra](https://github.com/shomykohai/penumbra) 的界面重制分支：
> 终端界面重新设计并完整中文化，同时新增一个面向 MediaTek 设备的桌面图形工具 **Antumbra Studio**。
> 刷机内核、协议实现与 payload 均来自上游项目，遵循 **AGPL-3.0-or-later** 发布。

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

终端界面（TUI）:

![](./docs/content/assets/antumbra-welcome.png)

</details>

## 连接设备

程序会按 `nusb (WinUSB) → libusb → serial (CDC/VCOM)` 的顺序自动探测设备端口：

- **Windows**：BROM / Preloader 模式需要 WinUSB 驱动（可用 [Zadig](https://zadig.akeo.ie/) 安装），
  或使用 MediaTek 官方 VCOM 驱动走串口后端。若两者都没装，会提示找不到设备。
- **macOS / Linux**：需要可访问的 USB 权限；Linux 还需把用户加入 `dialout` 组并安装 `libudev`。

连接过程中设备会从 BROM 重新枚举为 Preloader / DA，程序会在枚举期间自动重试打开端口。

## 外部后端

如果设备需要上游二进制里才有的 SLA 绕过，可以在 **设置 → 外部后端** 里指定 `antumbra.exe`。
指定后，刷机、备份、还原等动作会交给该程序执行，界面负责文件选择、参数组装与输出展示，
原生 worker 仍然保留，清除路径后即恢复。

注意：外部后端每次操作都是独立进程，操作前请让设备重新进入 BROM / Preloader 模式；
分区列表在外部模式下暂不解析，具体信息请看「运行日志」。

## 两个前端

| 前端 | 可执行文件 | 说明 |
| --- | --- | --- |
| GUI | `antumbra-gui` | 桌面图形界面，深色玻璃拟态风格，适合日常刷机与备份 |
| TUI / CLI | `antumbra` | 终端界面与命令行，适合脚本化与远程环境 |

### 构建与运行

```sh
# 桌面界面
cargo run -p antumbra-gui

# 终端界面
cargo run -p antumbra -- --tui
```

Linux 需要 `libudev`、`libusb` 以及 X11/Wayland 相关开发包；Windows 需要 MediaTek VCOM 驱动。
macOS 上通过 libusb 访问设备。

---

Penumbra is a Rust crate and tool for interacting with Mediatek devices.<br>
It provides flashing and readback capabilities, as well as bootloader unlocking and relocking on vulnerable devices.<br>


## Features

* Flashing, readback and erase of partitions
* Support for both V5 (XFlash) and V6 (XML) devices
* Desktop GUI (Antumbra Studio) with a modern, fully localised interface
* CLI and a modern, fully localised (简体中文) TUI
* Scatter file flashing

Furthermore, on vulnerable devices, the following features are also supported:

* Bootloader unlocking and relocking on vulnerable devices
* RPMB operations (read/write/erase, EMMC only for now)
* Arbitrary memory read/write
* ..and more!

## Requirements

* On Windows, you'll need to install MediaTek VCOM drivers. For using `linecode` exploit (also known as Kamakiri2), you'll need to install either `libusb` or `WinUSB` drivers with [Zadig](https://zadig.akeo.ie/).
* On Linux you'll need to install `libudev` and add your user to the `dialout` group. In case Penumbra doesn't recognize the device, run with sudo or allow access to the device with udev rules.

For more details, check the [installation guide](https://penumbra.itssho.my/Penumbra/Antumbra/Install).

## Usage

Penumbra can be used both as a crate for interacting directly with a device with your own code, as well as providing a CLI and [TUI](tui).

For learning how to use the TUI, [read the documentation here](https://penumbra.itssho.my/Penumbra/Antumbra/TUI)
For using the CLI, [read the documentation with all commands here](https://penumbra.itssho.my/Penumbra/Antumbra/CLI)

For using the crate, a brief introduction is provided in the [crate documentation](https://penumbra.itssho.my/Penumbra/Crate/index).

### Debug logs

Some issues may be hard to reproduce, and may require more insight of what is happening on the device.
If so, you can open an issue attaching debug logs.<br>
To get debug logs, run `antumbra` with the `-v` and `-l debug` flags. A file called `antumbra.log` will be created in the current directory.
This will also enable UART debug logging. If possible, attach UART logs too.
If you don't have UART, you can use the `--usb-log` flag in `antumbra` to enable DA logging over USB.
A file called `da.log` will be created in the current directory with the logs.

> [!NOTE]
> Penumbra currently supports both V5 (XFlash) and V6 (XML) devices. Issues reporting incompatibility with older (V3/Legacy) chipsets will be ignored until broader support is added.
> If your device falls in one of the supported protocols and you get the "unknown hardware code" warning, please open an issue attaching your device info, and relevant firmware
> files (preloader, DA, lk).

## Contributing

For contributing, you'll first need to setup a development environment.

Read on how to setup a dev environment and how to get started [here](CONTRIBUTING.md)

For contributing to the payloads, head to the [payloads repository](https://github.com/shomykohai/mtk-payloads).

### Current Roadmap

Core:
* [ ] Add V3 support
* [ ] Add amonet exploit

TUI:
* [x] Refactor the TUI code to be more maintainable
* [x] Add reusable components
* [x] Make better key bindings

CLI:
* [x] Add plstage
* [x] Add Read Offset, Write Offset and Erase Offset commands
* [x] Add register read/write commands

Documentation:
* [x] Add documentation for the crate
* [ ] Add linecode exploit documentation

## Learning Resources

Penumbra has [its own documentation](https://penumbra.itssho.my/), where you can learn more about Mediatek devices and how the Download protocol works.

Other learning resources I suggest are the following
* [mtkclient](https://github.com/bkerler/mtkclient)
* [moto-experiments](https://github.com/R0rt1z2/moto-experiments)
* [kaeru](https://github.com/R0rt1z2/kaeru)
* [Carbonara exploit](https://penumbra.itssho.my/Mediatek/Exploits/Carbonara)
* [mtk-payloads](https://github.com/shomykohai/mtk-payloads)
* [da-boot](https://github.com/mt6572-mainline/da-boot)
* [fenrir](https://github.com/R0rt1z2/fenrir)
* [sprig](https://github.com/R0rt1z2/sprig)
* [HeapB8 exploit technical writeup](https://blog.r0rt1z2.com/posts/exploiting-mediatek-datwo/)
* [hacc](https://github.com/shomykohai/hacc)

## Credits

* [ChimeraTool team](https://chimeratool.com/) - heapb8 was originally reverse-engineered from ChimeraTool.

## License

Penumbra is licensed under the GNU Affero General Public License v3 or later (AGPL-3.0-or-later), see [LICENSE](LICENSE) for details.

Logo by [@archaeopteryz](https://github.com/archaeopteryz), all rights reserved. Use is allowed only for referencing "Penumbra" or "Antumbra", unless explicit permission has been granted.
