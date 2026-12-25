/*
    SPDX-License-Identifier: AGPL-3.0-or-later
    SPDX-FileCopyrightText: 2026 Shomy
*/

use egui::{Color32, CornerRadius, RichText, Sense, Ui};

use crate::app::App;
use crate::icons::Icon;
use crate::theme;
use crate::widgets::{self, ButtonKind};

impl App {
    pub(crate) fn flash_page(&mut self, ui: &mut Ui) {
        widgets::page_header(ui, "刷机", "按 scatter 脚本或整目录镜像写入设备");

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
                        Icon::Flash,
                        theme::accent(),
                        "Scatter 刷机",
                        "选择 MTK scatter 文件（txt / xml），程序会解析分区表并按顺序写入。适合整包固件。",
                    );
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if widgets::button(
                            ui,
                            "选择 scatter 并开始",
                            Some(Icon::Play),
                            ButtonKind::Primary,
                        )
                        .clicked()
                        {
                            if self.external_mode() {
                                self.pick_for(
                                    crate::app::PickKind::File,
                                    Some(crate::app::PendingAction::Scatter),
                                );
                            } else {
                                self.require_connection();
                                self.run_action(5);
                            }
                        }
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new("将先请求选择文件")
                                .size(11.0)
                                .color(theme::text_muted()),
                        );
                    });
                });

                ui.add_space(gap);

                theme::card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    feature_header(
                        ui,
                        Icon::Upload,
                        theme::info(),
                        "从备份还原",
                        "选择一个包含 <分区名>.bin 的目录，把其中的镜像逐个写回对应分区，缺失的分区会自动跳过。",
                    );
                    ui.add_space(12.0);
                    if widgets::button(ui, "选择备份目录", Some(Icon::Folder), ButtonKind::Ghost)
                        .clicked()
                    {
                        if self.external_mode() {
                            self.pick_for(
                                crate::app::PickKind::Directory,
                                Some(crate::app::PendingAction::WriteAll),
                            );
                        } else {
                            self.require_connection();
                            self.run_action(4);
                        }
                    }
                });
            });

            ui.add_space(gap);

            ui.vertical(|ui| {
                ui.set_width(right_w);

                theme::card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    widgets::section_title(ui, "刷机须知");
                    ui.add_space(8.0);
                    for line in [
                        "写入前请确认镜像与设备型号完全匹配。",
                        "刷机过程中不要断开数据线或退出程序。",
                        "写入成功后建议重新进入 BROM 校验分区表。",
                        "Bootloader 已锁定的设备可能需要先解锁。",
                    ] {
                        bullet(ui, line);
                    }
                });

                ui.add_space(gap);

                warning_card(
                    ui,
                    "数据风险",
                    "擦除与写入会永久覆盖分区内容，请提前备份 userdata 等重要分区。",
                );
            });
        });
    }
}

pub(crate) fn feature_header(
    ui: &mut Ui,
    icon: Icon,
    tone: Color32,
    title: &str,
    body: &str,
) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(40.0, 40.0), Sense::hover());
        ui.painter()
            .rect_filled(rect, CornerRadius::same(12), theme::blend(theme::panel(), tone, 0.20));
        crate::icons::paint(
            ui.painter(),
            egui::Rect::from_center_size(rect.center(), egui::Vec2::splat(20.0)),
            icon,
            tone,
        );

        ui.add_space(6.0);
        ui.vertical(|ui| {
            ui.label(RichText::new(title).size(15.0).strong().color(theme::text()));
            ui.add_space(2.0);
            ui.label(
                RichText::new(body)
                    .size(12.0)
                    .color(theme::text_muted()),
            );
        });
    });
}

pub(crate) fn bullet(ui: &mut Ui, text: &str) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(14.0, 16.0), Sense::hover());
        ui.painter().circle_filled(
            egui::pos2(rect.left() + 3.0, rect.center().y),
            2.5,
            theme::accent(),
        );
        ui.label(RichText::new(text).size(12.0).color(theme::text_dim()));
    });
    ui.add_space(4.0);
}

pub(crate) fn warning_card(ui: &mut Ui, title: &str, body: &str) {
    egui::Frame::new()
        .fill(theme::tint(theme::warning(), 0.12))
        .stroke(egui::Stroke::new(
            1.0_f32,
            theme::with_alpha(theme::warning(), 70),
        ))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(egui::Margin::same(16))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), Sense::hover());
                crate::icons::paint(
                    ui.painter(),
                    egui::Rect::from_center_size(rect.center(), egui::Vec2::splat(16.0)),
                    Icon::Shield,
                    theme::warning(),
                );
                ui.add_space(4.0);
                ui.label(RichText::new(title).size(13.0).strong().color(theme::warning()));
            });
            ui.add_space(6.0);
            ui.label(RichText::new(body).size(11.5).color(theme::text_dim()));
        });
}
