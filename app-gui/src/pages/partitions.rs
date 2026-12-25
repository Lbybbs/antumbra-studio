/*
    SPDX-License-Identifier: AGPL-3.0-or-later
    SPDX-FileCopyrightText: 2026 Shomy
*/

use egui::{
    Align2,
    CornerRadius,
    FontId,
    RichText,
    Sense,
    Ui,
    pos2,
    vec2,
};

use crate::app::App;
use crate::device::PartitionRow;
use crate::icons::Icon;
use crate::theme;
use crate::widgets::{self, ButtonKind};

impl App {
    pub(crate) fn partitions_page(&mut self, ui: &mut Ui) {
        widgets::page_header(ui, "分区", "浏览分区表，对单个分区读取、写入或擦除");

        if !self.device.status.is_connected() {
            theme::card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                widgets::empty_state(
                    ui,
                    Icon::Partitions,
                    "尚未读取到分区表",
                    "连接设备后，分区信息会自动从引导程序读取。",
                );
                ui.add_space(6.0);
                ui.vertical_centered(|ui| {
                    if widgets::button(ui, "前往概览连接设备", Some(Icon::Usb), ButtonKind::Primary)
                        .clicked()
                    {
                        self.page = crate::pages::Page::Dashboard;
                    }
                });
            });
            return;
        }

        theme::card().show(ui, |ui| {
            ui.set_width(ui.available_width());

            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("分区表 · {} 个", self.device.partitions.len()))
                        .size(14.0)
                        .strong()
                        .color(theme::text()),
                );

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::button(ui, "擦除分区", Some(Icon::Trash), ButtonKind::Danger)
                        .clicked()
                    {
                        self.run_action(2);
                    }
                    if widgets::button(ui, "写入分区", Some(Icon::Upload), ButtonKind::Ghost)
                        .clicked()
                    {
                        self.run_action(1);
                    }
                    if widgets::button(ui, "读取分区", Some(Icon::Download), ButtonKind::Ghost)
                        .clicked()
                    {
                        self.run_action(0);
                    }
                });
            });

            ui.add_space(10.0);
            widgets::divider(ui);
            ui.add_space(6.0);

            partition_header(ui);

            let items: Vec<PartitionRow> = self.device.partitions.clone();
            let row_height = 32.0;
            let content_height = items.len() as f32 * row_height + 8.0;
            let max_height = ui.available_height().max(160.0).min(content_height + 12.0);

            egui::ScrollArea::vertical()
                .max_height(max_height)
                .auto_shrink([false, true])
                .show_rows(ui, row_height, items.len(), |ui, range| {
                    for (index, item) in items.iter().enumerate().skip(range.start).take(range.len())
                    {
                        partition_row(ui, index, item);
                    }
                });
        });
    }
}

fn partition_header(ui: &mut Ui) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(width, 26.0), Sense::hover());
    let painter = ui.painter();

    let name_x = rect.left() + 10.0;
    let size_x = rect.left() + rect.width() * 0.52;
    let addr_x = rect.left() + rect.width() * 0.72;

    for (x, text) in [(name_x, "名称"), (size_x, "大小"), (addr_x, "起始地址")] {
        painter.text(
            pos2(x, rect.center().y),
            Align2::LEFT_CENTER,
            text,
            FontId::proportional(11.5),
            theme::text_muted(),
        );
    }
}

fn partition_row(ui: &mut Ui, index: usize, item: &PartitionRow) {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(width, 32.0), Sense::hover());
    let painter = ui.painter();

    if index % 2 == 1 {
        painter.rect_filled(rect, CornerRadius::same(6), theme::stripe());
    }
    if response.hovered() {
        painter.rect_filled(rect, CornerRadius::same(6), theme::raised());
    }

    let name_x = rect.left() + 10.0;
    let size_x = rect.left() + rect.width() * 0.52;
    let addr_x = rect.left() + rect.width() * 0.72;

    painter.text(
        pos2(name_x, rect.center().y),
        Align2::LEFT_CENTER,
        &item.name,
        FontId::proportional(13.0),
        theme::text(),
    );
    painter.text(
        pos2(size_x, rect.center().y),
        Align2::LEFT_CENTER,
        human_bytes::human_bytes(item.size as f64),
        FontId::proportional(12.0),
        theme::text_dim(),
    );
    painter.text(
        pos2(addr_x, rect.center().y),
        Align2::LEFT_CENTER,
        format!("0x{:08X}", item.address),
        FontId::monospace(11.5),
        theme::text_muted(),
    );
}
