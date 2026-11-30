Antumbra includes a TUI together with the CLI module.

To enter the TUI, you can run `antumbra --tui` or `antumbra -t`, or double click the `.exe` file if you are on Windows.
The TUI is designed to be intuitive and easy to use, with simple navigation and customisations.

> [!NOTE]
> The interface is localised in Simplified Chinese. Key bindings, actions and configuration keys are unchanged.

## The pages

### Welcome page

![[antumbra-welcome.png]]

The welcome page is the first page you will see when you enter the TUI. It serves as the entry point for the Device Page, and for the Options Page. You can navigate using the arrow keys `[↑/↓]`, and select an option by pressing `Enter`.

The right-hand card explains the highlighted entry, and the row under both cards shows the currently selected `DA`, `Preloader` and `Auth` files. A green dot means the file is loaded, a grey dot means it is not.

To enter the Device Page, you'll need to select at least a [[Download Agent|DA]] file. You can do so by pressing Enter on the "选择 DA 文件" option. A file explorer will open, allowing you to select the file. Allowed extension for DA is `.bin`.

### Device page

![[antumbra-device.png]]

The device page is split into three areas:

* **操作 (Actions)** — every flashing action, with a one-line description of the highlighted action pinned to the bottom of the panel.
* **设备信息 (Device info)** — hardware code, chip name, SOC ID, MEID and the security flags reported by the download agent.
* **分区 (Partitions)** — the partition table, refreshed after any action that changes the layout.

The status line at the top shows the connection state (`BROM`, `Preloader` or `DA`), the chip name and the last DA status message. The bar above the status bar shows the progress of the running operation, including throughput and a time estimate.

While the partition picker is open, `Space` toggles a partition, `Enter` confirms the selection and `Esc` cancels.

### Options page

![[antumbra-settings.png]]

Options are grouped into two sections:

* **界面 (Interface)** — theme, compatibility mode (plain ASCII glyphs for older terminals) and the animated background.
* **在线认证 (Online auth)** — remote SLA authentication settings.

Use `[↑/↓]` to move between entries, `Tab` to jump to the next field, `Enter` to edit the selected value and `Esc` to go back. Changes are written to the configuration file when leaving the page.

## Themes

Themes can be changed from the Options page. Built-in themes:

| Theme | Description |
| --- | --- |
| Penumbra | Default. Deep indigo with a violet accent. |
| Midnight | Cool blue-black, tuned for dark rooms. |
| Graphite | Neutral, low-chroma option. |
| Catppuccin Mocha | The classic Catppuccin palette. |
| Gruvbox / Gruvbox Dark | Warm retro palettes. |
| Rosé Pine Moon | Soft pastel night palette. |
| Froggy | Green-tinted palette. |
| System | Uses the terminal's own colours. |

## Screenshots

Screenshots in this documentation are generated headlessly, without a device:

```sh
ANTUMBRA_SNAPSHOT=out cargo run -p antumbra
python3 scripts/render_snapshot.py out/*.json
```
