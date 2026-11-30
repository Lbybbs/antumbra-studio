/*
    SPDX-License-Identifier: AGPL-3.0-or-later
    SPDX-FileCopyrightText: 2026 Shomy
*/

use egui::{RichText, Ui};

use crate::app::{App, PickKind};
use crate::device::DeviceState;
use crate::icons::Icon;
use crate::theme;
use crate::widgets::{self, ButtonKind};

impl App {
    pub(crate) fn settings_page(&mut self, ui: &mut Ui) {
        widgets::page_header(ui, "设置", "文件路径、界面外观与关于信息");

        let gap = 16.0;
        let width = ui.available_width();
        let left_w = (width * 0.62).max(380.0);
        let right_w = (width - left_w - gap).max(280.0);

        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(left_w);
                self.files_card(ui);
                ui.add_space(gap);
                self.about_card(ui);
            });

            ui.add_space(gap);

            ui.vertical(|ui| {
                ui.set_width(right_w);
                self.external_card(ui);
                ui.add_space(gap);
                self.appearance_card(ui);
                ui.add_space(gap);
                self.config_card(ui);
            });
        });
    }

    fn files_card(&mut self, ui: &mut Ui) {
        theme::card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            widgets::section_title(ui, "默认文件");
            ui.add_space(8.0);

            self.file_setting(
                ui,
                "Download Agent",
                "进入 DA 模式使用的代理文件（.bin）",
                &self.device.da_path.clone(),
                PickKind::Da,
            );
            self.file_setting(
                ui,
                "Preloader",
                "自定义预引导程序（.bin）",
                &self.device.preloader_path.clone(),
                PickKind::Preloader,
            );
            self.file_setting(
                ui,
                "Auth 文件",
                "安全启动设备的 BROM 认证文件",
                &self.device.auth_path.clone(),
                PickKind::Auth,
            );
        });
    }

    fn file_setting(
        &mut self,
        ui: &mut Ui,
        title: &str,
        hint: &str,
        path: &Option<std::path::PathBuf>,
        kind: PickKind,
    ) {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new(title).size(13.5).color(theme::TEXT));
                ui.add_space(2.0);
                ui.label(RichText::new(hint).size(11.5).color(theme::TEXT_MUTED));
                ui.add_space(3.0);

                let name = DeviceState::file_name(path).unwrap_or_else(|| "未选择".to_string());
                ui.add(
                    egui::Label::new(
                        RichText::new(name)
                            .monospace()
                            .size(11.5)
                            .color(if path.is_some() { theme::SUCCESS } else { theme::TEXT_MUTED }),
                    )
                    .truncate(),
                );
            });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::button(ui, "浏览", Some(Icon::Folder), ButtonKind::Ghost).clicked() {
                    self.pick_file(kind);
                }
            });
        });

        ui.add_space(8.0);
        widgets::divider(ui);
        ui.add_space(8.0);
    }

    fn external_card(&mut self, ui: &mut Ui) {
        theme::card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            widgets::section_title(ui, "外部后端");
            ui.add_space(8.0);

            ui.label(
                RichText::new(
                    "指定后，刷机动作会交给 Antumbra 可执行文件执行，界面只负责参数与输出。",
                )
                .size(11.5)
                .color(theme::TEXT_MUTED),
            );
            ui.add_space(8.0);

            let exe = self.exe_path.clone();
            ui.label(
                RichText::new(
                    exe.as_ref()
                        .map(|p| p.display().to_string())
                        .unwrap_or_else(|| "未设置".to_string()),
                )
                .monospace()
                .size(11.0)
                .color(if exe.is_some() { theme::SUCCESS } else { theme::TEXT_MUTED }),
            );

            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if widgets::button(ui, "选择可执行文件", Some(Icon::Folder), ButtonKind::Ghost)
                    .clicked()
                {
                    self.pick_file(crate::app::PickKind::Exe);
                }
                if exe.is_some()
                    && widgets::button(ui, "清除", Some(Icon::Close), ButtonKind::Subtle).clicked()
                {
                    self.exe_path = None;
                    self.persist_config();
                    self.push_log(crate::app::LogLevel::Info, "已清除外部后端");
                }
            });
        });
    }

    fn appearance_card(&mut self, ui: &mut Ui) {
        theme::card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            widgets::section_title(ui, "外观");
            ui.add_space(8.0);

            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new("主题").size(13.5).color(theme::TEXT));
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new("深色 · Penumbra（当前唯一配色）")
                            .size(11.5)
                            .color(theme::TEXT_MUTED),
                    );
                });
            });

            ui.add_space(10.0);

            let avail = ui.available_width();
            let (rect, _) = ui.allocate_exact_size(egui::vec2(avail, 46.0), egui::Sense::hover());
            ui.painter().rect(
                rect,
                egui::CornerRadius::same(10),
                theme::RAISED,
                theme::border(),
                egui::StrokeKind::Inside,
            );

            let colors = [
                (theme::ACCENT, "强调"),
                (theme::SUCCESS, "成功"),
                (theme::WARNING, "警告"),
                (theme::DANGER, "危险"),
                (theme::INFO, "信息"),
            ];

            let step = (rect.width() - 24.0) / colors.len() as f32;
            for (index, (color, label)) in colors.into_iter().enumerate() {
                let x = rect.left() + 14.0 + step * index as f32;
                ui.painter().circle_filled(
                    egui::pos2(x + 5.0, rect.center().y),
                    5.5,
                    color,
                );
                ui.painter().text(
                    egui::pos2(x + 14.0, rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    label,
                    egui::FontId::proportional(11.0),
                    theme::TEXT_MUTED,
                );
            }
        });
    }

    fn about_card(&mut self, ui: &mut Ui) {
        theme::card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            widgets::section_title(ui, "关于");
            ui.add_space(8.0);

            widgets::kv_row(ui, "产品", "Antumbra Studio", false);
            widgets::kv_row(ui, "版本", env!("CARGO_PKG_VERSION"), true);
            widgets::kv_row(ui, "内核", "penumbra-mtk", true);
            widgets::kv_row(ui, "许可", "AGPL-3.0-or-later", true);

            ui.add_space(10.0);
            ui.label(
                RichText::new(
                    "界面参考现代桌面工具箱的视觉语言，功能基于 Penumbra 的 MediaTek 下载协议实现。",
                )
                .size(11.5)
                .color(theme::TEXT_MUTED),
            );
        });
    }

    fn config_card(&mut self, ui: &mut Ui) {
        theme::card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            widgets::section_title(ui, "配置");
            ui.add_space(8.0);

            let path = dirs::config_dir()
                .map(|p| p.join("antumbra-studio"))
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| "（未知）".to_string());

            ui.label(
                RichText::new("配置文件目录")
                    .size(11.5)
                    .color(theme::TEXT_MUTED),
            );
            ui.add_space(3.0);
            ui.add(
                egui::Label::new(
                    RichText::new(path)
                        .monospace()
                        .size(11.0)
                        .color(theme::TEXT_DIM),
                )
                .truncate(),
            );

            ui.add_space(10.0);
            ui.label(
                RichText::new("文件路径会随会话保存，下次启动自动恢复。")
                    .size(11.5)
                    .color(theme::TEXT_MUTED),
            );
        });
    }
}
