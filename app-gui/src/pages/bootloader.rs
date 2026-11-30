/*
    SPDX-License-Identifier: AGPL-3.0-or-later
    SPDX-FileCopyrightText: 2026 Shomy
*/

use egui::{Color32, CornerRadius, RichText, Sense, Ui};

use crate::app::App;
use crate::icons::Icon;
use crate::pages::flash::warning_card;
use crate::theme;
use crate::widgets::{self, ButtonKind};

impl App {
    pub(crate) fn bootloader_page(&mut self, ui: &mut Ui) {
        widgets::page_header(ui, "Bootloader", "查看安全配置并执行解锁 / 锁定");

        let gap = 16.0;
        let width = ui.available_width();
        let left_w = (width * 0.62).max(380.0);
        let right_w = (width - left_w - gap).max(280.0);

        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(left_w);

                theme::card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("安全配置")
                                .size(14.0)
                                .strong()
                                .color(theme::TEXT),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let (label, color) = match &self.device.info {
                                Some(info) if info.secure_boot => ("安全启动已开启", theme::WARNING),
                                Some(_) => ("安全启动已关闭", theme::SUCCESS),
                                None => ("未读取", theme::TEXT_MUTED),
                            };
                            widgets::pill(ui, label, color);
                        });
                    });

                    ui.add_space(12.0);
                    widgets::divider(ui);
                    ui.add_space(10.0);

                    let flags = [
                        ("安全启动 (SBC)", self.device.info.as_ref().map(|i| i.secure_boot)),
                        (
                            "串行链路认证 (SLA)",
                            self.device.info.as_ref().map(|i| i.serial_link_auth),
                        ),
                        (
                            "下载代理认证 (DAA)",
                            self.device.info.as_ref().map(|i| i.download_auth),
                        ),
                    ];

                    for (label, enabled) in flags {
                        flag_row(ui, label, enabled);
                        ui.add_space(6.0);
                    }
                });

                ui.add_space(gap);

                theme::card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new("解锁与锁定")
                            .size(14.0)
                            .strong()
                            .color(theme::TEXT),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(
                            "解锁仅在 bootloader 存在已知漏洞的设备上有效。锁定会恢复安全启动校验，可能导致第三方系统无法启动。",
                        )
                        .size(12.0)
                        .color(theme::TEXT_MUTED),
                    );
                    ui.add_space(14.0);

                    ui.horizontal(|ui| {
                        if widgets::button(ui, "解锁 Bootloader", Some(Icon::Shield), ButtonKind::Primary)
                            .clicked()
                            && self.require_connection()
                        {
                            self.run_action(10);
                        }

                        if widgets::button(ui, "锁定 Bootloader", Some(Icon::Lock), ButtonKind::Danger)
                            .clicked()
                            && self.require_connection()
                        {
                            self.run_action(9);
                        }
                    });
                });
            });

            ui.add_space(gap);

            ui.vertical(|ui| {
                ui.set_width(right_w);

                theme::card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    widgets::section_title(ui, "设备指纹");
                    ui.add_space(8.0);

                    let info = self.device.info.clone();
                    widgets::kv_row(
                        ui,
                        "芯片型号",
                        info.as_ref().map_or("--", |i| i.chip.as_str()),
                        false,
                    );
                    widgets::kv_row(ui, "硬件代号", &format!("0x{:04X}", info.as_ref().map_or(0, |i| i.hw_code)), true);
                    widgets::kv_row(ui, "SOC ID", &short(info.as_ref().map_or("", |i| i.soc_id.as_str())), true);
                    widgets::kv_row(ui, "MEID", &short(info.as_ref().map_or("", |i| i.meid.as_str())), true);
                });

                ui.add_space(gap);
                warning_card(
                    ui,
                    "法律责任",
                    "解锁会绕过厂商的安全校验。请仅在你自己拥有的设备上操作，并遵守当地法律与厂商条款。",
                );
            });
        });
    }
}

fn short(value: &str) -> String {
    if value.len() > 18 {
        format!("{}…", &value[..18])
    } else if value.is_empty() {
        "--".to_string()
    } else {
        value.to_string()
    }
}

fn flag_row(ui: &mut Ui, label: &str, enabled: Option<bool>) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 34.0), Sense::hover());
    let painter = ui.painter();

    painter.rect_filled(rect, CornerRadius::same(9), theme::STRIPE);

    let (text, color) = match enabled {
        Some(true) => ("已开启", theme::WARNING),
        Some(false) => ("已关闭", theme::SUCCESS),
        None => ("--", theme::TEXT_MUTED),
    };

    painter.text(
        egui::pos2(rect.left() + 14.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(12.5),
        theme::TEXT_DIM,
    );
    painter.text(
        egui::pos2(rect.right() - 14.0, rect.center().y),
        egui::Align2::RIGHT_CENTER,
        text,
        egui::FontId::proportional(12.0),
        color,
    );

    let _ = Color32::WHITE;
}
