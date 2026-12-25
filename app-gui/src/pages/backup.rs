/*
    SPDX-License-Identifier: AGPL-3.0-or-later
    SPDX-FileCopyrightText: 2026 Shomy
*/

use egui::{Color32, Ui};

use crate::app::App;
use crate::icons::Icon;
use crate::pages::flash::{bullet, feature_header, warning_card};
use crate::theme;
use crate::widgets::{self, ButtonKind};

impl App {
    pub(crate) fn backup_page(&mut self, ui: &mut Ui) {
        widgets::page_header(ui, "备份与还原", "导出分区镜像、回写备份，以及 RPMB 数据管理");

        let gap = 16.0;
        let width = ui.available_width();
        let left_w = (width * 0.62).max(380.0);
        let right_w = (width - left_w - gap).max(280.0);

        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(left_w);

                theme::card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    feature_header(
                        ui,
                        Icon::Download,
                        theme::info(),
                        "读取分区",
                        "勾选需要导出的分区并选择输出目录，每个分区会保存为 <分区名>.bin。",
                    );
                    ui.add_space(12.0);
                    if widgets::button(ui, "选择分区并导出", Some(Icon::Download), ButtonKind::Primary)
                        .clicked()
                        && self.require_connection()
                    {
                        self.run_action(0);
                    }
                });

                ui.add_space(gap);

                theme::card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    feature_header(
                        ui,
                        Icon::Backup,
                        theme::success(),
                        "备份全部分区",
                        "把除 userdata 外的全部卷导出到指定目录，适合升级前做完整快照。",
                    );
                    ui.add_space(12.0);
                    if widgets::button(ui, "选择输出目录并备份", Some(Icon::Folder), ButtonKind::Ghost)
                        .clicked()
                    {
                        if self.external_mode() {
                            self.pick_for(
                                crate::app::PickKind::Directory,
                                Some(crate::app::PendingAction::ReadAll),
                            );
                        } else if self.require_connection() {
                            self.run_action(3);
                        }
                    }
                });

                ui.add_space(gap);

                theme::card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    feature_header(
                        ui,
                        Icon::Chip,
                        theme::warning(),
                        "RPMB 数据",
                        "RPMB 保存着设备密钥与回放保护数据。读写前请确认容量与来源可靠。",
                    );
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if widgets::button(ui, "读取", Some(Icon::Download), ButtonKind::Ghost)
                            .clicked()
                            && self.require_connection()
                        {
                            self.run_action(6);
                        }
                        if widgets::button(ui, "写入", Some(Icon::Upload), ButtonKind::Ghost)
                            .clicked()
                            && self.require_connection()
                        {
                            self.run_action(7);
                        }
                        if widgets::button(ui, "擦除", Some(Icon::Trash), ButtonKind::Danger)
                            .clicked()
                            && self.require_connection()
                        {
                            self.run_action(8);
                        }
                    });
                });
            });

            ui.add_space(gap);

            ui.vertical(|ui| {
                ui.set_width(right_w);

                theme::card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    widgets::section_title(ui, "备份建议");
                    ui.add_space(8.0);
                    for line in [
                        "至少备份 boot、recovery、vbmeta 与 userdata。",
                        "备份文件按分区名命名，便于整包还原。",
                        "镜像体积较大，请预留足够空间。",
                        "重要数据建议再复制一份到移动硬盘。",
                    ] {
                        bullet(ui, line);
                    }
                });

                ui.add_space(gap);
                warning_card(
                    ui,
                    "RPMB 风险",
                    "RPMB 写入或擦除会破坏设备的密钥与防回滚状态，仅在明确知道后果时操作。",
                );
            });
        });
    }
}

#[allow(dead_code)]
fn tone_hint() -> Color32 {
    theme::info()
}
