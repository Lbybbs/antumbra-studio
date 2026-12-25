/*
    SPDX-License-Identifier: AGPL-3.0-or-later
    SPDX-FileCopyrightText: 2026 Shomy
*/

use egui::{
    Align2,
    Color32,
    CornerRadius,
    FontId,
    Rect,
    Response,
    RichText,
    Sense,
    Stroke,
    pos2,
    vec2,
};

use crate::app::{App, LogLevel, PickKind};
use crate::device::{ConnStatus, DeviceState};
use crate::icons::{self, Icon};
use crate::pages::Page;
use crate::theme;
use crate::widgets::{self, ButtonKind};

impl App {
    pub(crate) fn dashboard_page(&mut self, ui: &mut egui::Ui) {
        widgets::page_header(ui, "概览", "设备连接状态、常用操作与最近活动");

        let gap = 16.0;
        let width = ui.available_width();
        let left_w = (width * 0.62).max(380.0);
        let right_w = (width - left_w - gap).max(280.0);

        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(left_w);
                self.device_card(ui);
                ui.add_space(gap);
                self.stats_row(ui);
            });

            ui.add_space(gap);

            ui.vertical(|ui| {
                ui.set_width(right_w);
                self.quick_start_card(ui);
                ui.add_space(gap);
                self.activity_card(ui);
            });
        });
    }

    fn device_card(&mut self, ui: &mut egui::Ui) {
        theme::card().show(ui, |ui| {
            ui.set_width(ui.available_width());

            ui.horizontal(|ui| {
                widgets::dot(ui, self.device.status.color(), 5.0);
                ui.add_space(3.0);
                ui.label(
                    RichText::new(match self.device.status {
                        ConnStatus::Disconnected => "设备未连接",
                        ConnStatus::Connecting => "正在建立连接",
                        ConnStatus::Connected(_) => "设备已就绪",
                    })
                    .size(15.0)
                    .strong()
                    .color(theme::TEXT),
                );

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let (label, color) = match self.device.status {
                        ConnStatus::Disconnected => ("待机", theme::TEXT_MUTED),
                        ConnStatus::Connecting => ("握手", theme::WARNING),
                        ConnStatus::Connected(kind) => (kind.label(), theme::SUCCESS),
                    };
                    widgets::pill(ui, label, color);
                });
            });

            ui.add_space(10.0);

            if let Some(info) = &self.device.info {
                ui.label(
                    RichText::new(format!("{} · 硬件代号 0x{:X}", info.chip, info.hw_code))
                        .size(13.0)
                        .color(theme::TEXT_DIM),
                );
            } else {
                ui.label(
                    RichText::new("将设备置于 BROM 或 Preloader 模式后接入 USB 数据线。")
                        .size(13.0)
                        .color(theme::TEXT_DIM),
                );
                ui.add_space(3.0);
                ui.label(
                    RichText::new("选择 DA 文件是进入下载模式的必要条件。")
                        .size(12.0)
                        .color(theme::TEXT_MUTED),
                );
            }

            ui.add_space(14.0);

            let session_active =
                self.device.status != ConnStatus::Disconnected || self.external_busy();

            ui.horizontal(|ui| {
                if session_active {
                    if widgets::button(ui, "断开连接", Some(Icon::Close), ButtonKind::Ghost)
                        .clicked()
                    {
                        if self.external_busy() {
                            self.kill_external();
                        } else {
                            self.stop_session();
                        }
                    }
                } else {
                    if widgets::button(ui, "选择 DA 文件", Some(Icon::Folder), ButtonKind::Primary)
                        .clicked()
                    {
                        self.pick_file(PickKind::Da);
                    }

                    if widgets::button(ui, "进入 DA 模式", Some(Icon::Play), ButtonKind::Ghost)
                        .clicked()
                    {
                        self.external_connect();
                    }

                    if widgets::button(ui, "自动进 Preloader", Some(Icon::Refresh), ButtonKind::Primary)
                        .on_hover_text(
                            "用 adb 触发 reboot edl，并自动等待 Preloader 端口。\n                             需要：手机已开机 + USB 调试已开启 + 已 root（su）。",
                        )
                        .clicked()
                    {
                        self.auto_enter_preloader();
                    }
                }
            });

            if let Some(progress) = &self.device.progress {
                ui.add_space(14.0);
                progress_block(ui, progress);
            }

            ui.add_space(16.0);
            widgets::divider(ui);
            ui.add_space(10.0);

            file_row(ui, "DA", &self.device.da_path, theme::ACCENT);
            file_row(ui, "Preloader", &self.device.preloader_path, theme::INFO);
            file_row(ui, "Auth", &self.device.auth_path, theme::WARNING);
        });
    }

    fn stats_row(&mut self, ui: &mut egui::Ui) {
        let gap = 12.0;
        let width = (ui.available_width() - gap * 2.0) / 3.0;

        ui.horizontal_top(|ui| {
            stat_card(
                ui,
                width,
                Icon::Partitions,
                "分区数量",
                &format!("{}", self.device.partition_count()),
                "个",
                theme::ACCENT,
            );
            ui.add_space(gap);
            stat_card(
                ui,
                width,
                Icon::Chip,
                "存储容量",
                &self
                    .device
                    .capacity()
                    .map_or_else(|| "--".to_string(), |b| human_bytes::human_bytes(b as f64)),
                "",
                theme::INFO,
            );
            ui.add_space(gap);

            let (secure_label, secure_color) = match &self.device.info {
                Some(info) if info.secure_boot => ("已开启", theme::SUCCESS),
                Some(_) => ("已关闭", theme::WARNING),
                None => ("--", theme::TEXT_MUTED),
            };

            stat_card(
                ui,
                width,
                Icon::Shield,
                "安全启动",
                secure_label,
                "",
                secure_color,
            );
        });
    }

    fn quick_start_card(&mut self, ui: &mut egui::Ui) {
        theme::card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            widgets::section_title(ui, "快速开始");
            ui.add_space(6.0);

            if action_row(ui, Icon::Folder, "选择 DA 文件", "下载代理，进入 DA 模式的前提").clicked()
            {
                self.pick_file(PickKind::Da);
            }
            if action_row(ui, Icon::Usb, "选择 Preloader", "自定义预引导程序").clicked() {
                self.pick_file(PickKind::Preloader);
            }
            if action_row(ui, Icon::Shield, "选择 Auth 文件", "安全启动设备所需").clicked() {
                self.pick_file(PickKind::Auth);
            }
        });
    }

    fn activity_card(&mut self, ui: &mut egui::Ui) {
        theme::card().show(ui, |ui| {
            ui.set_width(ui.available_width());

            ui.horizontal(|ui| {
                widgets::section_title(ui, "最近活动");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::button(ui, "全部", None, ButtonKind::Subtle).clicked() {
                        self.page = Page::Logs;
                    }
                });
            });

            ui.add_space(6.0);
            widgets::divider(ui);
            ui.add_space(6.0);

            let recent: Vec<_> = self.log.iter().rev().take(6).rev().cloned().collect();

            if recent.is_empty() {
                ui.label(
                    RichText::new("暂无记录")
                        .size(12.5)
                        .color(theme::TEXT_MUTED),
                );
                return;
            }

            for line in recent {
                log_row(ui, &line.time, line.level, &line.text);
            }
        });
    }

}

fn progress_block(ui: &mut egui::Ui, progress: &crate::device::Progress) {
    let ratio = progress.ratio();

    ui.horizontal(|ui| {
        ui.label(
            RichText::new(progress.label.clone())
                .size(12.0)
                .color(theme::TEXT_DIM),
        );

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(format!(
                    "{} / {}",
                    human_bytes::human_bytes(progress.done as f64),
                    human_bytes::human_bytes(progress.total as f64)
                ))
                .size(11.5)
                .color(theme::TEXT_MUTED),
            );
        });
    });

    ui.add_space(6.0);

    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), 7.0),
        egui::Sense::hover(),
    );
    let painter = ui.painter();
    painter.rect_filled(rect, egui::CornerRadius::same(4), theme::RAISED);
    let filled = egui::Rect::from_min_size(rect.min, egui::vec2(rect.width() * ratio, rect.height()));
    painter.rect_filled(filled, egui::CornerRadius::same(4), theme::ACCENT);

    ui.add_space(4.0);
    ui.label(
        RichText::new(format!("{:.0}%", ratio * 100.0))
            .size(11.0)
            .color(theme::ACCENT_HI),
    );
}

fn stat_card(
    ui: &mut egui::Ui,
    width: f32,
    icon: Icon,
    label: &str,
    value: &str,
    suffix: &str,
    tone: Color32,
) {
    let height = 112.0;
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let painter = ui.painter();

    painter.rect(
        rect,
        CornerRadius::same(16),
        theme::surface(),
        theme::border(),
        egui::StrokeKind::Inside,
    );

    let icon_center = pos2(rect.left() + 28.0, rect.top() + 26.0);
    painter.circle_filled(icon_center, 15.0, theme::blend(theme::PANEL, tone, 0.18));
    icons::paint(
        painter,
        Rect::from_center_size(icon_center, egui::Vec2::splat(16.0)),
        icon,
        tone,
    );

    painter.text(
        pos2(rect.left() + 20.0, rect.top() + 54.0),
        Align2::LEFT_TOP,
        value,
        FontId::proportional(23.0),
        theme::TEXT,
    );

    if !suffix.is_empty() {
        let vw = ui
            .painter()
            .layout_no_wrap(value.to_owned(), FontId::proportional(23.0), theme::TEXT)
            .size()
            .x;
        painter.text(
            pos2(rect.left() + 22.0 + vw, rect.top() + 64.0),
            Align2::LEFT_TOP,
            suffix,
            FontId::proportional(12.0),
            theme::TEXT_MUTED,
        );
    }

    painter.text(
        pos2(rect.left() + 20.0, rect.top() + 88.0),
        Align2::LEFT_TOP,
        label,
        FontId::proportional(12.0),
        theme::TEXT_MUTED,
    );
}

fn file_row(ui: &mut egui::Ui, label: &str, path: &Option<std::path::PathBuf>, tone: Color32) {
    let name = DeviceState::file_name(path);
    let (color, text) = match &name {
        Some(name) => (tone, name.clone()),
        None => (theme::TEXT_MUTED, "未选择".to_string()),
    };

    ui.horizontal(|ui| {
        ui.add_space(2.0);
        widgets::dot(ui, color, 3.5);
        ui.add_space(4.0);
        ui.label(
            RichText::new(label)
                .size(12.0)
                .color(theme::TEXT_MUTED),
        );

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add(
                egui::Label::new(
                    RichText::new(text)
                        .size(12.5)
                        .color(if name.is_some() { theme::TEXT } else { theme::TEXT_MUTED }),
                )
                .truncate(),
            );
        });
    });
    ui.add_space(4.0);
}

fn action_row(ui: &mut egui::Ui, icon: Icon, title: &str, subtitle: &str) -> Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(width, 52.0), Sense::click());
    let painter = ui.painter();

    if response.hovered() {
        painter.rect_filled(rect, CornerRadius::same(11), theme::RAISED);
    }

    let icon_center = pos2(rect.left() + 24.0, rect.center().y);
    painter.circle_filled(icon_center, 14.0, theme::accent_tint());
    icons::paint(
        painter,
        Rect::from_center_size(icon_center, egui::Vec2::splat(15.0)),
        icon,
        theme::ACCENT_HI,
    );

    painter.text(
        pos2(rect.left() + 46.0, rect.center().y - 9.0),
        Align2::LEFT_CENTER,
        title,
        FontId::proportional(13.5),
        theme::TEXT,
    );
    painter.text(
        pos2(rect.left() + 46.0, rect.center().y + 9.0),
        Align2::LEFT_CENTER,
        subtitle,
        FontId::proportional(11.5),
        theme::TEXT_MUTED,
    );

    icons::paint(
        painter,
        Rect::from_center_size(pos2(rect.right() - 16.0, rect.center().y), egui::Vec2::splat(12.0)),
        Icon::ChevronRight,
        if response.hovered() { theme::TEXT_DIM } else { theme::TEXT_MUTED },
    );

    response
}

pub(crate) fn log_row(ui: &mut egui::Ui, time: &str, level: LogLevel, text: &str) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(time)
                .monospace()
                .size(11.0)
                .color(theme::TEXT_MUTED),
        );
        widgets::dot(ui, level.color(), 3.0);
        ui.add_space(2.0);
        ui.add(
            egui::Label::new(
                RichText::new(format!("[{}] {}", level.label(), text))
                    .size(12.0)
                    .color(theme::TEXT_DIM),
            )
            .truncate(),
        );
    });
    ui.add_space(2.0);
}

#[allow(dead_code)]
fn unused_stroke() -> Stroke {
    Stroke::NONE
}
