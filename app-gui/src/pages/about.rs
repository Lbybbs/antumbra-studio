/*
    SPDX-License-Identifier: AGPL-3.0-or-later
    SPDX-FileCopyrightText: 2026 Shomy
*/

use egui::{RichText, Ui};

use crate::app::App;
use crate::theme;
use crate::widgets;

const REPO_URL: &str = "https://github.com/Lbybbs/antumbra-studio";
const UPSTREAM_URL: &str = "https://github.com/shomykohai/penumbra";

/// (名字, 贡献)
const CONTRIBUTORS: [(&str, &str); 3] = [
    ("Lbybbs", "项目维护 · 天玑 9500 救砖适配"),
    ("@Awa昴", "酷安 · 天玑 9500 救砖适配"),
    ("糯米", "DA SLA 溢出绕过（sla_overflow）"),
];

impl App {
    pub(crate) fn about_page(&mut self, ui: &mut Ui) {
        widgets::page_header(ui, "关于", "Antumbra Studio · MediaTek 设备刷机工具");

        let gap = 16.0;
        let width = ui.available_width();
        let left_w = (width * 0.62).max(380.0);
        let right_w = (width - left_w - gap).max(280.0);

        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(left_w);
                self.about_project_card(ui);
                ui.add_space(gap);
                self.about_contributors_card(ui);
            });

            ui.add_space(gap);

            ui.vertical(|ui| {
                ui.set_width(right_w);
                self.about_credits_card(ui);
            });
        });
    }

    fn about_project_card(&mut self, ui: &mut Ui) {
        theme::card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            widgets::section_title(ui, "项目");
            ui.add_space(8.0);

            widgets::kv_row(ui, "产品", "Antumbra Studio", false);
            widgets::kv_row(ui, "版本", &format!("v{}", env!("CARGO_PKG_VERSION")), true);
            widgets::kv_row(ui, "内核", "penumbra-mtk", true);
            widgets::kv_row(ui, "许可", "AGPL-3.0-or-later", true);

            ui.add_space(10.0);
            widgets::divider(ui);
            ui.add_space(10.0);

            ui.label(RichText::new("仓库").size(12.0).strong().color(theme::text_muted()));
            ui.add_space(3.0);
            ui.hyperlink_to(
                RichText::new(REPO_URL).size(13.0).color(theme::accent_hi()),
                REPO_URL,
            );

            ui.add_space(10.0);
            ui.label(RichText::new("上游项目").size(12.0).strong().color(theme::text_muted()));
            ui.add_space(3.0);
            ui.hyperlink_to(
                RichText::new(UPSTREAM_URL).size(13.0).color(theme::accent_hi()),
                UPSTREAM_URL,
            );

            ui.add_space(12.0);
            ui.label(
                RichText::new(
                    "面向 MediaTek 设备的图形化刷机工具，支持 V5（XFlash）与 V6（XML）协议。",
                )
                .size(11.5)
                .color(theme::text_muted()),
            );
        });
    }

    fn about_contributors_card(&mut self, ui: &mut Ui) {
        theme::card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            widgets::section_title(ui, "贡献");
            ui.add_space(8.0);

            for (name, role) in CONTRIBUTORS {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(name).size(13.5).strong().color(theme::text()));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(role).size(12.0).color(theme::text_dim()));
                    });
                });
                ui.add_space(8.0);
                widgets::divider(ui);
                ui.add_space(8.0);
            }

            ui.label(
                RichText::new("欢迎提交 Issue 或 Pull Request。")
                    .size(11.5)
                    .color(theme::text_muted()),
            );
        });
    }

    fn about_credits_card(&mut self, ui: &mut Ui) {
        theme::card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            widgets::section_title(ui, "致谢");
            ui.add_space(8.0);

            ui.label(RichText::new("Penumbra / Antumbra").size(13.0).color(theme::text()));
            ui.label(
                RichText::new("by Shomy（shomykohai）")
                    .size(12.0)
                    .color(theme::text_dim()),
            );

            ui.add_space(10.0);
            widgets::divider(ui);
            ui.add_space(10.0);

            ui.label(
                RichText::new("DA SLA 溢出绕过")
                    .size(13.0)
                    .color(theme::text()),
            );
            ui.label(
                RichText::new("CVE-2026-68600 · SECURITY-SET-FLASH-POLICY 下载大小整数溢出")
                    .size(11.5)
                    .color(theme::text_dim()),
            );

            ui.add_space(12.0);
            ui.label(
                RichText::new("本项目与 MediaTek 官方无关。刷机存在风险，操作前请备份数据。")
                    .size(11.5)
                    .color(theme::text_muted()),
            );
        });
    }
}
