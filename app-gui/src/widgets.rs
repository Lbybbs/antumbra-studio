/*
    SPDX-License-Identifier: AGPL-3.0-or-later
    SPDX-FileCopyrightText: 2026 Shomy
*/

//! Reusable pieces of the interface: navigation rows, buttons, cards, chips.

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
    StrokeKind,
    Ui,
    Vec2,
    pos2,
    vec2,
};

use crate::icons::{self, Icon};
use crate::theme;

/* ------------------------------------------------------------------ */
/* Navigation                                                          */
/* ------------------------------------------------------------------ */

pub fn nav_row(ui: &mut Ui, icon: Icon, label: &str, selected: bool) -> Response {
    let width = ui.available_width();
    let height = 42.0;
    let (rect, response) =
        ui.allocate_exact_size(vec2(width, height), Sense::click());

    let hovered = response.hovered();
    let painter = ui.painter();

    if selected {
        painter.rect_filled(rect, CornerRadius::same(12), theme::blend(theme::PANEL, theme::ACCENT, 0.22));
        let bar = Rect::from_min_size(
            pos2(rect.left() + 1.0, rect.top() + 9.0),
            vec2(3.0, height - 18.0),
        );
        painter.rect_filled(bar, CornerRadius::same(2), theme::ACCENT);
    } else if hovered {
        painter.rect_filled(rect, CornerRadius::same(12), theme::RAISED);
    }

    let icon_rect = Rect::from_center_size(
        pos2(rect.left() + 26.0, rect.center().y),
        Vec2::splat(19.0),
    );
    let icon_color = if selected { theme::ACCENT_HI } else { theme::TEXT_DIM };
    icons::paint(painter, icon_rect, icon, icon_color);

    let text_color = if selected { theme::TEXT } else { theme::TEXT_DIM };
    painter.text(
        pos2(rect.left() + 46.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(14.5),
        text_color,
    );

    if selected {
        icons::paint(
            painter,
            Rect::from_center_size(pos2(rect.right() - 18.0, rect.center().y), Vec2::splat(13.0)),
            Icon::ChevronRight,
            theme::ACCENT_HI,
        );
    }

    response
}

/* ------------------------------------------------------------------ */
/* Buttons                                                             */
/* ------------------------------------------------------------------ */

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    Primary,
    Ghost,
    Danger,
    Subtle,
}

pub fn button(ui: &mut Ui, label: &str, icon: Option<Icon>, kind: ButtonKind) -> Response {
    let font = FontId::proportional(14.0);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), theme::TEXT);

    let icon_w = if icon.is_some() { 20.0 } else { 0.0 };
    let width = galley.size().x + icon_w + 34.0;
    let (rect, response) = ui.allocate_exact_size(vec2(width, 36.0), Sense::click());

    let hovered = response.hovered();
    let pressed = response.is_pointer_button_down_on();

    let (fill, stroke, fg) = match kind {
        ButtonKind::Primary => {
            let fill = if pressed {
                theme::ACCENT_DEEP
            } else if hovered {
                theme::ACCENT_HI
            } else {
                theme::ACCENT
            };
            (fill, Stroke::NONE, Color32::WHITE)
        }
        ButtonKind::Ghost => (
            if hovered { theme::RAISED_HI } else { theme::RAISED },
            theme::border(),
            theme::TEXT,
        ),
        ButtonKind::Danger => (
            if hovered {
                Color32::from_rgba_unmultiplied(248, 113, 113, 60)
            } else {
                Color32::from_rgba_unmultiplied(248, 113, 113, 28)
            },
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(248, 113, 113, 90)),
            theme::DANGER,
        ),
        ButtonKind::Subtle => (Color32::TRANSPARENT, Stroke::NONE, theme::TEXT_DIM),
    };

    let painter = ui.painter();
    painter.rect(rect, CornerRadius::same(10), fill, stroke, StrokeKind::Inside);

    let mut x = rect.center().x - (galley.size().x + icon_w) / 2.0;

    if let Some(icon) = icon {
        let icon_rect =
            Rect::from_center_size(pos2(x + 8.0, rect.center().y), Vec2::splat(16.0));
        icons::paint(painter, icon_rect, icon, fg);
        x += icon_w;
    }

    painter.text(
        pos2(x, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        font,
        fg,
    );

    response
}

/* ------------------------------------------------------------------ */
/* Cards and sections                                                  */
/* ------------------------------------------------------------------ */

pub fn section_title(ui: &mut Ui, text: &str) {
    ui.add_space(2.0);
    ui.label(
        RichText::new(text)
            .size(12.0)
            .color(theme::TEXT_MUTED)
            .strong(),
    );
    ui.add_space(2.0);
}

pub fn page_header(ui: &mut Ui, title: &str, subtitle: &str) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(RichText::new(title).size(26.0).strong().color(theme::TEXT));
            ui.add_space(3.0);
            ui.label(RichText::new(subtitle).size(13.0).color(theme::TEXT_DIM));
        });
    });
    ui.add_space(14.0);
}

pub fn divider(ui: &mut Ui) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(width, 1.0), Sense::hover());
    ui.painter().rect_filled(rect, 0, theme::HAIRLINE);
}

/* ------------------------------------------------------------------ */
/* Chips and status                                                    */
/* ------------------------------------------------------------------ */

pub fn dot(ui: &mut Ui, color: Color32, radius: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(radius * 2.0), Sense::hover());
    ui.painter().circle_filled(rect.center(), radius, color);
}

pub fn pill(ui: &mut Ui, text: &str, color: Color32) {
    let font = FontId::proportional(12.0);
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font.clone(), color);
    let size = vec2(galley.size().x + 18.0, 22.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());

    ui.painter().rect(
        rect,
        CornerRadius::same(11),
        theme::blend(theme::PANEL, color, 0.16),
        Stroke::new(1.0_f32, theme::blend(theme::PANEL, color, 0.45)),
        StrokeKind::Inside,
    );
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        text,
        font,
        color,
    );
}

/* ------------------------------------------------------------------ */
/* Empty state                                                         */
/* ------------------------------------------------------------------ */

pub fn empty_state(ui: &mut Ui, icon: Icon, title: &str, body: &str) {
    ui.vertical_centered(|ui| {
        ui.add_space(18.0);
        let (rect, _) = ui.allocate_exact_size(vec2(52.0, 52.0), Sense::hover());
        ui.painter()
            .circle_filled(rect.center(), 26.0, theme::RAISED);
        icons::paint(ui.painter(), Rect::from_center_size(rect.center(), Vec2::splat(24.0)), icon, theme::TEXT_MUTED);
        ui.add_space(12.0);
        ui.label(RichText::new(title).size(15.0).color(theme::TEXT));
        ui.add_space(4.0);
        ui.label(
            RichText::new(body)
                .size(12.5)
                .color(theme::TEXT_MUTED),
        );
        ui.add_space(14.0);
    });
}

/* ------------------------------------------------------------------ */
/* Misc                                                                */
/* ------------------------------------------------------------------ */

pub fn kv_row(ui: &mut Ui, key: &str, value: &str, mono: bool) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(key).size(12.5).color(theme::TEXT_MUTED));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let text = if mono {
                RichText::new(value).monospace().size(12.5)
            } else {
                RichText::new(value).size(12.5)
            };
            ui.label(text.color(theme::TEXT));
        });
    });
}
