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
use crate::device::ConnStatus;
use crate::icons::{self, Icon};
use crate::pages::Page;
use crate::builtin;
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
                    .color(theme::text()),
                );

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let (label, color) = match self.device.status {
                        ConnStatus::Disconnected => ("待机", theme::text_muted()),
                        ConnStatus::Connecting => ("握手", theme::warning()),
                        ConnStatus::Connected(kind) => (kind.label(), theme::success()),
                    };
                    widgets::pill(ui, label, color);
                });
            });

            let session_active =
                self.device.status != ConnStatus::Disconnected || self.external_busy();

            ui.add_space(12.0);

            // 内置方案 / 自定义配置：二选一，没选中的灰着但可以点回来
            ui.horizontal(|ui| {
                if widgets::tab(
                    ui,
                    builtin::Mode::Builtin.label(),
                    self.da_mode == builtin::Mode::Builtin,
                )
                .on_hover_text("程序自带、已经验证过的 DA / 授权文件，开箱即用")
                .clicked()
                {
                    self.set_da_mode(builtin::Mode::Builtin);
                }

                ui.add_space(2.0);

                if widgets::tab(
                    ui,
                    builtin::Mode::Custom.label(),
                    self.da_mode == builtin::Mode::Custom,
                )
                .on_hover_text("自己选 DA / Preloader / Auth 文件")
                .clicked()
                {
                    self.set_da_mode(builtin::Mode::Custom);
                }

                if self.da_mode == builtin::Mode::Builtin {
                    let profile = self.builtin_profile;
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if profile.verified {
                            widgets::pill(ui, "已验证", theme::success());
                        } else {
                            widgets::pill(ui, "未验证", theme::warning());
                        }
                    });
                }
            });

            ui.add_space(10.0);

            if let Some(info) = &self.device.info {
                ui.label(
                    RichText::new(format!("{} · 硬件代号 0x{:X}", info.chip, info.hw_code))
                        .size(13.0)
                        .color(theme::text_dim()),
                );
            } else if self.da_mode == builtin::Mode::Builtin {
                let profile = self.builtin_profile;
                ui.horizontal(|ui| {
                    widgets::dot(ui, theme::success(), 3.5);
                    ui.add_space(2.0);
                    ui.label(RichText::new(profile.label).size(13.0).color(theme::text()));
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new("内置 DA + 授权，不用选文件")
                            .size(11.5)
                            .color(theme::text_muted()),
                    );
                });
                ui.add_space(3.0);
                ui.label(RichText::new(profile.note).size(12.0).color(theme::text_muted()));
            } else {
                ui.label(
                    RichText::new("将设备置于 BROM 或 Preloader 模式后接入 USB 数据线。")
                        .size(13.0)
                        .color(theme::text_dim()),
                );
                ui.add_space(3.0);
                ui.label(
                    RichText::new("开不了机：关机 → 按住音量键 → 插线；能开机：插上后会自动认出设备。")
                        .size(12.0)
                        .color(theme::text_muted()),
                );
            }

            // 什么都没认到的时候，给一条「怎么救砖」的入口
            if self.device.info.is_none() && !session_active && self.probe.is_none() {
                ui.add_space(6.0);
                brick_help(ui, &mut self.help_open);
            }

            ui.add_space(14.0);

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
                    let builtin = self.da_mode == builtin::Mode::Builtin;

                    if !builtin
                        && widgets::button(ui, "选择 DA 文件", Some(Icon::Folder), ButtonKind::Ghost)
                            .clicked()
                    {
                        self.pick_file(PickKind::Da);
                    }

                    let kind = if builtin { ButtonKind::Primary } else { ButtonKind::Ghost };
                    if widgets::button(ui, "进入 DA 模式", Some(Icon::Play), kind).clicked() {
                        self.external_connect();
                    }
                }
            });

            // 只有系统里真的看得到设备时才出现：避免黑砖用户以为必须先开机
            if !session_active && let Some(way) = self.probe {
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(format!(
                            "检测到已开机的设备（{}），可以直接重启进 EDL。",
                            way.label()
                        ))
                        .size(11.5)
                        .color(theme::text_muted()),
                    );
                    if widgets::button(ui, "重启到 EDL", Some(Icon::Refresh), ButtonKind::Ghost)
                        .on_hover_text(way.hint())
                        .clicked()
                    {
                        self.auto_enter_preloader(way);
                    }
                });
            }

            if let Some(progress) = &self.device.progress {
                ui.add_space(14.0);
                progress_block(ui, progress);
            }

            ui.add_space(16.0);
            widgets::divider(ui);
            ui.add_space(10.0);

            if self.da_mode == builtin::Mode::Builtin {
                let profile = self.builtin_profile;
                file_row(ui, "DA", Some(profile.da_label()), theme::accent());
                file_row(ui, "Preloader", Some("内置方案不使用".to_string()), theme::text_muted());
                file_row(ui, "Auth", Some(profile.auth_label()), theme::warning());
            } else {
                file_row(ui, "DA", self.device.da_path.as_deref().and_then(name_of), theme::accent());
                file_row(
                    ui,
                    "Preloader",
                    self.device.preloader_path.as_deref().and_then(name_of),
                    theme::info(),
                );
                file_row(ui, "Auth", self.device.auth_path.as_deref().and_then(name_of), theme::warning());
            }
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
                theme::accent(),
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
                theme::info(),
            );
            ui.add_space(gap);

            let (secure_label, secure_color) = match &self.device.info {
                Some(info) if info.secure_boot => ("已开启", theme::success()),
                Some(_) => ("已关闭", theme::warning()),
                None => ("--", theme::text_muted()),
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

            let hint = if self.da_mode == builtin::Mode::Builtin {
                "会先切换到自定义配置"
            } else {
                "下载代理，进入 DA 模式的前提"
            };
            if action_row(ui, Icon::Folder, "选择 DA 文件", hint).clicked() {
                self.set_da_mode(builtin::Mode::Custom);
                self.pick_file(PickKind::Da);
            }
            if action_row(ui, Icon::Usb, "选择 Preloader", "自定义预引导程序").clicked() {
                self.set_da_mode(builtin::Mode::Custom);
                self.pick_file(PickKind::Preloader);
            }
            if action_row(ui, Icon::Shield, "选择 Auth 文件", "安全启动设备所需").clicked() {
                self.set_da_mode(builtin::Mode::Custom);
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
                        .color(theme::text_muted()),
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
                .color(theme::text_dim()),
        );

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(format!(
                    "{} / {}",
                    human_bytes::human_bytes(progress.done as f64),
                    human_bytes::human_bytes(progress.total as f64)
                ))
                .size(11.5)
                .color(theme::text_muted()),
            );
        });
    });

    ui.add_space(6.0);

    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), 7.0),
        egui::Sense::hover(),
    );
    let painter = ui.painter();
    painter.rect_filled(rect, egui::CornerRadius::same(4), theme::raised());
    let filled = egui::Rect::from_min_size(rect.min, egui::vec2(rect.width() * ratio, rect.height()));
    painter.rect_filled(filled, egui::CornerRadius::same(4), theme::accent());

    ui.add_space(4.0);
    ui.label(
        RichText::new(format!("{:.0}%", ratio * 100.0))
            .size(11.0)
            .color(theme::accent_hi()),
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
    painter.circle_filled(icon_center, 15.0, theme::blend(theme::panel(), tone, 0.18));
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
        theme::text(),
    );

    if !suffix.is_empty() {
        let vw = ui
            .painter()
            .layout_no_wrap(value.to_owned(), FontId::proportional(23.0), theme::text())
            .size()
            .x;
        painter.text(
            pos2(rect.left() + 22.0 + vw, rect.top() + 64.0),
            Align2::LEFT_TOP,
            suffix,
            FontId::proportional(12.0),
            theme::text_muted(),
        );
    }

    painter.text(
        pos2(rect.left() + 20.0, rect.top() + 88.0),
        Align2::LEFT_TOP,
        label,
        FontId::proportional(12.0),
        theme::text_muted(),
    );
}


/// 空状态里的救砖指引：默认收起，点开才展开，免得把页面撑满。
fn brick_help(ui: &mut egui::Ui, open: &mut bool) {
    let label = if *open { "收起救砖步骤" } else { "找不到设备？展开救砖步骤" };
    let font = egui::FontId::proportional(12.0);
    let galley = ui.painter().layout_no_wrap(label.to_string(), font.clone(), theme::text_muted());
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(galley.size().x + 26.0, 24.0),
        egui::Sense::click(),
    );

    let color = if response.hovered() { theme::text() } else { theme::text_muted() };
    let painter = ui.painter();
    let dot = rect.left_center() + egui::vec2(7.0, 0.0);
    painter.circle_filled(dot, 6.5, theme::with_alpha(theme::info(), 60));
    painter.text(
        dot,
        egui::Align2::CENTER_CENTER,
        "?",
        egui::FontId::proportional(9.5),
        theme::info(),
    );
    painter.text(
        rect.left_center() + egui::vec2(19.0, 0.0),
        egui::Align2::LEFT_CENTER,
        label,
        font,
        color,
    );

    if response.clicked() {
        *open = !*open;
    }
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    if !*open {
        return;
    }

    ui.add_space(6.0);
    egui::Frame::new()
        .fill(theme::current().surface_sunken)
        .stroke(theme::border())
        .corner_radius(egui::CornerRadius::same(10))
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            brick_step(
                ui,
                "1",
                "先关机",
                "能拔电池就等 10 秒，让残余电量放掉。",
            );
            brick_step(
                ui,
                "2",
                "按住音量键别松",
                "多数天玑是音量 +，少数是音量 -，也可以两个一起按住。",
            );
            brick_step(
                ui,
                "3",
                "保持按住，插上 USB",
                "电脑认出 MTK 端口后松手，再回到上面点「进入 DA 模式」。",
            );
            brick_step(
                ui,
                "4",
                "对一下端口号",
                "BROM 0x0003 / Preloader 0x2000 才对；如果是 0x201C，那是 fastboot，不是下载模式。",
            );

            ui.add_space(4.0);
            ui.label(
                RichText::new(
                    "Windows 需要 WinUSB（Zadig）或 MTK VCOM 驱动；Linux 记得把用户加进 dialout。\
                     还是不行就换根线、换个口，确认不是没电。",
                )
                .size(11.0)
                .color(theme::text_muted()),
            );
        });
}

fn brick_step(ui: &mut egui::Ui, num: &str, title: &str, body: &str) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::hover());
        ui.painter()
            .circle_filled(rect.center(), 9.0, theme::accent_soft(90));
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            num,
            egui::FontId::proportional(10.5),
            theme::accent(),
        );

        ui.vertical(|ui| {
            ui.label(RichText::new(title).size(12.0).color(theme::text()));
            ui.label(RichText::new(body).size(11.0).color(theme::text_muted()));
        });
    });
    ui.add_space(4.0);
}

fn name_of(path: &std::path::Path) -> Option<String> {
    path.file_name().map(|name| name.to_string_lossy().to_string())
}

fn file_row(ui: &mut egui::Ui, label: &str, name: Option<String>, tone: Color32) {
    let (color, text) = match &name {
        Some(name) => (tone, name.clone()),
        None => (theme::text_muted(), "未选择".to_string()),
    };

    ui.horizontal(|ui| {
        ui.add_space(2.0);
        widgets::dot(ui, color, 3.5);
        ui.add_space(4.0);
        ui.label(
            RichText::new(label)
                .size(12.0)
                .color(theme::text_muted()),
        );

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add(
                egui::Label::new(
                    RichText::new(text)
                        .size(12.5)
                        .color(if name.is_some() { theme::text() } else { theme::text_muted() }),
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
        painter.rect_filled(rect, CornerRadius::same(11), theme::raised());
    }

    let icon_center = pos2(rect.left() + 24.0, rect.center().y);
    painter.circle_filled(icon_center, 14.0, theme::accent_tint());
    icons::paint(
        painter,
        Rect::from_center_size(icon_center, egui::Vec2::splat(15.0)),
        icon,
        theme::accent_hi(),
    );

    painter.text(
        pos2(rect.left() + 46.0, rect.center().y - 9.0),
        Align2::LEFT_CENTER,
        title,
        FontId::proportional(13.5),
        theme::text(),
    );
    painter.text(
        pos2(rect.left() + 46.0, rect.center().y + 9.0),
        Align2::LEFT_CENTER,
        subtitle,
        FontId::proportional(11.5),
        theme::text_muted(),
    );

    icons::paint(
        painter,
        Rect::from_center_size(pos2(rect.right() - 16.0, rect.center().y), egui::Vec2::splat(12.0)),
        Icon::ChevronRight,
        if response.hovered() { theme::text_dim() } else { theme::text_muted() },
    );

    response
}

pub(crate) fn log_row(ui: &mut egui::Ui, time: &str, level: LogLevel, text: &str) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(time)
                .monospace()
                .size(11.0)
                .color(theme::text_muted()),
        );
        widgets::dot(ui, level.color(), 3.0);
        ui.add_space(2.0);
        ui.add(
            egui::Label::new(
                RichText::new(format!("[{}] {}", level.label(), text))
                    .size(12.0)
                    .color(theme::text_dim()),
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
