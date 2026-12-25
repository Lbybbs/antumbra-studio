/*
    SPDX-License-Identifier: AGPL-3.0-or-later
    SPDX-FileCopyrightText: 2026 Shomy
*/

use egui::{RichText, Ui};

use crate::app::{App, PickKind};
use crate::device::DeviceState;
use crate::icons::Icon;
use crate::builtin;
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

            if self.da_mode == builtin::Mode::Builtin {
                let profile = self.builtin_profile;
                ui.label(
                    RichText::new(format!("内置方案：{}", profile.label))
                        .size(13.5)
                        .color(theme::text()),
                );
                ui.add_space(3.0);
                ui.label(RichText::new(profile.note).size(11.5).color(theme::text_muted()));
                ui.add_space(3.0);
                ui.label(
                    RichText::new("DA 与授权文件随程序提供，不需要自己选。")
                        .size(11.5)
                        .color(theme::text_muted()),
                );
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if widgets::button(ui, "改为自定义配置", Some(Icon::Folder), ButtonKind::Ghost)
                        .clicked()
                    {
                        self.set_da_mode(builtin::Mode::Custom);
                    }
                });
            } else {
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
            }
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
                ui.label(RichText::new(title).size(13.5).color(theme::text()));
                ui.add_space(2.0);
                ui.label(RichText::new(hint).size(11.5).color(theme::text_muted()));
                ui.add_space(3.0);

                let name = DeviceState::file_name(path).unwrap_or_else(|| "未选择".to_string());
                ui.add(
                    egui::Label::new(
                        RichText::new(name)
                            .monospace()
                            .size(11.5)
                            .color(if path.is_some() { theme::success() } else { theme::text_muted() }),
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
                .color(theme::text_muted()),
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
                .color(if exe.is_some() { theme::success() } else { theme::text_muted() }),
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
                    ui.label(RichText::new("主题").size(13.5).color(theme::text()));
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new(format!(
                            "{} · {}",
                            theme::current_id().label(),
                            theme::current_id().hint()
                        ))
                        .size(11.5)
                        .color(theme::text_muted()),
                    );
                });
            });

            ui.add_space(12.0);

            let mut picked = None;
            let gap = 10.0;
            let avail = ui.available_width();
            let tile = ((avail - gap * 3.0) / 4.0).floor().max(104.0);

            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for id in theme::ThemeId::ALL {
                    let (rect, response) =
                        ui.allocate_exact_size(egui::vec2(tile, 96.0), egui::Sense::click());
                    let p = theme::palette_of(id);
                    let selected = self.theme == id;
                    let stroke = if selected {
                        egui::Stroke::new(2.0_f32, theme::accent())
                    } else {
                        theme::border()
                    };

                    let painter = ui.painter();
                    painter.rect(
                        rect,
                        egui::CornerRadius::same(12),
                        p.panel,
                        stroke,
                        egui::StrokeKind::Inside,
                    );

                    // 上半截是迷你窗口预览，下半截放名字
                    let preview_h = 58.0;
                    let preview = egui::Rect::from_min_size(
                        rect.min,
                        egui::vec2(rect.width(), preview_h),
                    );
                    painter.rect_filled(
                        preview,
                        egui::CornerRadius { nw: 12, ne: 12, sw: 0, se: 0 },
                        p.backdrop_top,
                    );

                    let strip = theme::blend(
                        p.backdrop_top,
                        p.text,
                        if p.is_light { 0.06 } else { 0.10 },
                    );
                    painter.rect_filled(
                        egui::Rect::from_min_size(
                            preview.min + egui::vec2(6.0, 7.0),
                            egui::vec2(16.0, preview_h - 14.0),
                        ),
                        egui::CornerRadius::same(4),
                        strip,
                    );

                    let card = egui::Rect::from_min_size(
                        preview.min + egui::vec2(28.0, 9.0),
                        egui::vec2(preview.width() - 36.0, 26.0),
                    );
                    painter.rect(
                        card,
                        egui::CornerRadius::same(5),
                        p.surface,
                        egui::Stroke::new(1.0_f32, p.hairline),
                        egui::StrokeKind::Inside,
                    );
                    painter.circle_filled(card.left_top() + egui::vec2(9.0, 8.0), 2.8, p.accent);
                    painter.rect_filled(
                        egui::Rect::from_min_size(
                            card.left_top() + egui::vec2(16.0, 6.0),
                            egui::vec2((card.width() - 26.0).max(8.0), 3.5),
                        ),
                        egui::CornerRadius::same(2),
                        theme::with_alpha(p.text, 150),
                    );
                    painter.rect_filled(
                        egui::Rect::from_min_size(
                            card.left_top() + egui::vec2(16.0, 14.0),
                            egui::vec2((card.width() - 26.0).max(8.0) * 0.55, 3.0),
                        ),
                        egui::CornerRadius::same(2),
                        theme::with_alpha(p.text_muted, 140),
                    );

                    painter.text(
                        egui::pos2(rect.left() + 9.0, preview.bottom() + 7.0),
                        egui::Align2::LEFT_TOP,
                        id.label(),
                        egui::FontId::proportional(11.0),
                        p.text,
                    );
                    painter.text(
                        egui::pos2(rect.left() + 9.0, preview.bottom() + 22.0),
                        egui::Align2::LEFT_TOP,
                        id.hint(),
                        egui::FontId::proportional(9.0),
                        p.text_muted,
                    );

                    if response.clicked() {
                        picked = Some(id);
                    }
                    if response.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                }
            });

            if let Some(id) = picked {
                self.set_theme(ui.ctx(), id);
            }

            ui.add_space(10.0);
            widgets::divider(ui);
            ui.add_space(8.0);

            let colors = [
                (theme::accent(), "强调"),
                (theme::success(), "成功"),
                (theme::warning(), "警告"),
                (theme::danger(), "危险"),
                (theme::info(), "信息"),
            ];

            let avail = ui.available_width();
            let (rect, _) = ui.allocate_exact_size(egui::vec2(avail, 34.0), egui::Sense::hover());
            let step = (rect.width() - 24.0) / colors.len() as f32;
            for (index, (color, label)) in colors.into_iter().enumerate() {
                let x = rect.left() + 14.0 + step * index as f32;
                ui.painter()
                    .circle_filled(egui::pos2(x + 5.0, rect.center().y), 5.5, color);
                ui.painter().text(
                    egui::pos2(x + 14.0, rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    label,
                    egui::FontId::proportional(11.0),
                    theme::text_muted(),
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
                .color(theme::text_muted()),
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
                    .color(theme::text_muted()),
            );
            ui.add_space(3.0);
            ui.add(
                egui::Label::new(
                    RichText::new(path)
                        .monospace()
                        .size(11.0)
                        .color(theme::text_dim()),
                )
                .truncate(),
            );

            ui.add_space(10.0);
            ui.label(
                RichText::new("文件路径会随会话保存，下次启动自动恢复。")
                    .size(11.5)
                    .color(theme::text_muted()),
            );
        });
    }
}
