/*
    SPDX-License-Identifier: AGPL-3.0-or-later
    SPDX-FileCopyrightText: 2026 Shomy
*/

use egui::{RichText, ScrollArea, Ui};

use crate::app::App;
use crate::pages::dashboard::log_row;
use crate::theme;
use crate::widgets::{self, ButtonKind};

impl App {
    pub(crate) fn logs_page(&mut self, ui: &mut Ui) {
        widgets::page_header(ui, "运行日志", "设备会话、协议握手与操作记录");

        theme::card().show(ui, |ui| {
            ui.set_width(ui.available_width());

            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("共 {} 条记录", self.log.len()))
                        .size(12.5)
                        .color(theme::text_muted()),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::button(ui, "清空", Some(crate::icons::Icon::Trash), ButtonKind::Subtle)
                        .clicked()
                    {
                        self.log.clear();
                    }
                });
            });

            ui.add_space(8.0);
            widgets::divider(ui);
            ui.add_space(8.0);

            if self.log.is_empty() {
                widgets::empty_state(
                    ui,
                    crate::icons::Icon::Terminal,
                    "还没有日志",
                    "连接设备后，握手与烧写过程会记录在这里。",
                );
                return;
            }

            ScrollArea::vertical()
                .max_height(460.0)
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    for line in &self.log {
                        log_row(ui, &line.time, line.level, &line.text);
                    }
                });
        });
    }
}
