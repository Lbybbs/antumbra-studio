/*
    SPDX-License-Identifier: AGPL-3.0-or-later
    SPDX-FileCopyrightText: 2026 Shomy
*/

//! Line icons drawn directly with the painter, so the UI does not depend on an
//! icon font and stays crisp at any scale.

use egui::{
    Color32,
    CornerRadius,
    Painter,
    Pos2,
    Rect,
    Shape,
    Stroke,
    StrokeKind,
    Vec2,
    pos2,
    vec2,
};

#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Dashboard,
    Flash,
    Partitions,
    Backup,
    Shield,
    Terminal,
    Settings,
    Chip,
    Folder,
    ChevronRight,
    Play,
    Download,
    Upload,
    Trash,
    Lock,
    Refresh,
    Check,
    Close,
    Minus,
    Plus,
    Search,
    Usb,
    Info,
}

fn point(rect: Rect, x: f32, y: f32) -> Pos2 {
    pos2(rect.left() + x * rect.width(), rect.top() + y * rect.height())
}

fn line(painter: &Painter, rect: Rect, points: &[(f32, f32)], stroke: Stroke) {
    let pts: Vec<Pos2> = points.iter().map(|&(x, y)| point(rect, x, y)).collect();
    painter.add(Shape::line(pts, stroke));
}

fn poly(painter: &Painter, rect: Rect, points: &[(f32, f32)], stroke: Stroke) {
    let pts: Vec<Pos2> = points.iter().map(|&(x, y)| point(rect, x, y)).collect();
    painter.add(Shape::closed_line(pts, stroke));
}

pub fn paint(painter: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let unit = rect.width().min(rect.height());
    let stroke = Stroke::new((unit * 0.085).clamp(1.2, 2.0), color);
    let thin = Stroke::new((unit * 0.07).clamp(1.0, 1.6), color);

    // Work in a normalized 24x24 box centred in `rect`.
    let size = Vec2::splat(unit);
    let box_rect = Rect::from_center_size(rect.center(), size);
    let r = |x: f32, y: f32| ((x + 3.0) / 24.0, (y + 3.0) / 24.0);

    match icon {
        Icon::Dashboard => {
            // 2x2 rounded tiles
            let tiles = [(3.0, 3.0), (13.5, 3.0), (3.0, 13.5), (13.5, 13.5)];
            for (x, y) in tiles {
                let (u, v) = r(x, y);
                let tile = Rect::from_min_max(
                    point(box_rect, u, v),
                    point(box_rect, u + 7.5 / 24.0, v + 7.5 / 24.0),
                );
                painter.rect(
                    tile,
                    CornerRadius::same((unit * 0.06) as u8),
                    Color32::TRANSPARENT,
                    stroke,
                    StrokeKind::Inside,
                );
            }
        }

        Icon::Flash => {
            let pts = [(13.5, 2.0), (5.0, 13.5), (11.0, 13.5), (10.0, 22.0), (19.0, 10.5), (13.0, 10.5)];
            let scaled: Vec<Pos2> = pts.iter().map(|&(x, y)| point(box_rect, x / 24.0, y / 24.0)).collect();
            painter.add(Shape::convex_polygon(scaled, color.gamma_multiply(0.18), stroke));
            painter.add(Shape::closed_line(
                pts.iter().map(|&(x, y)| point(box_rect, x / 24.0, y / 24.0)).collect(),
                stroke,
            ));
        }

        Icon::Partitions => {
            for row in 0..3 {
                let y = (5.5 + row as f32 * 6.5) / 24.0;
                let dot = point(box_rect, 4.0 / 24.0, y);
                painter.circle_filled(dot, unit * 0.035, color);
                line(painter, box_rect, &[(8.0 / 24.0, y), (20.0 / 24.0, y)], thin);
            }
        }

        Icon::Backup => {
            line(
                painter,
                box_rect,
                &[(12.0 / 24.0, 3.0 / 24.0), (12.0 / 24.0, 14.0 / 24.0)],
                stroke,
            );
            line(
                painter,
                box_rect,
                &[
                    (7.5 / 24.0, 9.5 / 24.0),
                    (12.0 / 24.0, 14.0 / 24.0),
                    (16.5 / 24.0, 9.5 / 24.0),
                ],
                stroke,
            );
            line(
                painter,
                box_rect,
                &[(4.0 / 24.0, 19.0 / 24.0), (20.0 / 24.0, 19.0 / 24.0)],
                thin,
            );
        }

        Icon::Upload => {
            line(
                painter,
                box_rect,
                &[(12.0 / 24.0, 15.0 / 24.0), (12.0 / 24.0, 4.0 / 24.0)],
                stroke,
            );
            line(
                painter,
                box_rect,
                &[
                    (7.5 / 24.0, 8.5 / 24.0),
                    (12.0 / 24.0, 4.0 / 24.0),
                    (16.5 / 24.0, 8.5 / 24.0),
                ],
                stroke,
            );
            line(
                painter,
                box_rect,
                &[(4.0 / 24.0, 19.0 / 24.0), (20.0 / 24.0, 19.0 / 24.0)],
                thin,
            );
        }

        Icon::Download => {
            line(
                painter,
                box_rect,
                &[(12.0 / 24.0, 4.0 / 24.0), (12.0 / 24.0, 15.0 / 24.0)],
                stroke,
            );
            line(
                painter,
                box_rect,
                &[
                    (7.5 / 24.0, 10.5 / 24.0),
                    (12.0 / 24.0, 15.0 / 24.0),
                    (16.5 / 24.0, 10.5 / 24.0),
                ],
                stroke,
            );
            line(
                painter,
                box_rect,
                &[(4.0 / 24.0, 19.0 / 24.0), (20.0 / 24.0, 19.0 / 24.0)],
                thin,
            );
        }

        Icon::Shield => {
            poly(
                painter,
                box_rect,
                &[
                    (12.0 / 24.0, 3.0 / 24.0),
                    (19.5 / 24.0, 6.0 / 24.0),
                    (19.5 / 24.0, 11.5 / 24.0),
                    (12.0 / 24.0, 21.0 / 24.0),
                    (4.5 / 24.0, 11.5 / 24.0),
                    (4.5 / 24.0, 6.0 / 24.0),
                ],
                stroke,
            );
        }

        Icon::Terminal => {
            let area = Rect::from_min_max(
                point(box_rect, 0.10, 0.16),
                point(box_rect, 0.90, 0.84),
            );
            painter.rect(
                area,
                CornerRadius::same((unit * 0.08) as u8),
                Color32::TRANSPARENT,
                stroke,
                StrokeKind::Inside,
            );
            line(
                painter,
                box_rect,
                &[(7.5 / 24.0, 9.5 / 24.0), (11.0 / 24.0, 12.0 / 24.0), (7.5 / 24.0, 14.5 / 24.0)],
                thin,
            );
            line(
                painter,
                box_rect,
                &[(13.0 / 24.0, 15.0 / 24.0), (17.0 / 24.0, 15.0 / 24.0)],
                thin,
            );
        }

        Icon::Settings => {
            let center = box_rect.center();
            painter.circle_stroke(center, unit * 0.24, stroke);
            for i in 0..8 {
                let angle = std::f32::consts::TAU * (i as f32) / 8.0;
                let dir = vec2(angle.cos(), angle.sin());
                let inner = center + dir * unit * 0.34;
                let outer = center + dir * unit * 0.47;
                painter.line_segment([inner, outer], stroke);
            }
        }

        Icon::Chip => {
            let area = Rect::from_min_max(
                point(box_rect, 0.28, 0.28),
                point(box_rect, 0.72, 0.72),
            );
            painter.rect(
                area,
                CornerRadius::same((unit * 0.06) as u8),
                Color32::TRANSPARENT,
                stroke,
                StrokeKind::Inside,
            );
            for i in 0..3 {
                let t = 0.36 + i as f32 * 0.14;
                line(painter, box_rect, &[(t, 0.10), (t, 0.26)], thin);
                line(painter, box_rect, &[(t, 0.74), (t, 0.90)], thin);
                line(painter, box_rect, &[(0.10, t), (0.26, t)], thin);
                line(painter, box_rect, &[(0.74, t), (0.90, t)], thin);
            }
        }

        Icon::Folder => {
            poly(
                painter,
                box_rect,
                &[
                    (3.0 / 24.0, 6.5 / 24.0),
                    (9.5 / 24.0, 6.5 / 24.0),
                    (11.5 / 24.0, 9.0 / 24.0),
                    (21.0 / 24.0, 9.0 / 24.0),
                    (21.0 / 24.0, 19.0 / 24.0),
                    (3.0 / 24.0, 19.0 / 24.0),
                ],
                stroke,
            );
        }

        Icon::ChevronRight => {
            line(
                painter,
                box_rect,
                &[(10.0 / 24.0, 7.0 / 24.0), (16.0 / 24.0, 12.0 / 24.0), (10.0 / 24.0, 17.0 / 24.0)],
                stroke,
            );
        }

        Icon::Play => {
            let pts = [(8.5, 5.0), (19.0, 12.0), (8.5, 19.0)];
            let scaled: Vec<Pos2> =
                pts.iter().map(|&(x, y)| point(box_rect, x / 24.0, y / 24.0)).collect();
            painter.add(Shape::convex_polygon(scaled, color, Stroke::NONE));
        }

        Icon::Trash => {
            line(
                painter,
                box_rect,
                &[(4.5 / 24.0, 7.0 / 24.0), (19.5 / 24.0, 7.0 / 24.0)],
                stroke,
            );
            line(
                painter,
                box_rect,
                &[(9.5 / 24.0, 4.0 / 24.0), (14.5 / 24.0, 4.0 / 24.0)],
                thin,
            );
            poly(
                painter,
                box_rect,
                &[
                    (6.0 / 24.0, 7.5 / 24.0),
                    (7.0 / 24.0, 20.0 / 24.0),
                    (17.0 / 24.0, 20.0 / 24.0),
                    (18.0 / 24.0, 7.5 / 24.0),
                ],
                stroke,
            );
        }

        Icon::Lock => {
            let body = Rect::from_min_max(
                point(box_rect, 0.27, 0.45),
                point(box_rect, 0.73, 0.85),
            );
            painter.rect(
                body,
                CornerRadius::same((unit * 0.06) as u8),
                Color32::TRANSPARENT,
                stroke,
                StrokeKind::Inside,
            );
            let arc_rect = Rect::from_min_max(
                point(box_rect, 0.34, 0.16),
                point(box_rect, 0.66, 0.52),
            );
            painter.add(Shape::line(
                vec![
                    pos2(arc_rect.left(), arc_rect.bottom()),
                    pos2(arc_rect.left(), arc_rect.center().y),
                    pos2(arc_rect.center().x, arc_rect.top()),
                    pos2(arc_rect.right(), arc_rect.center().y),
                    pos2(arc_rect.right(), arc_rect.bottom()),
                ],
                stroke,
            ));
        }

        Icon::Refresh => {
            let center = box_rect.center();
            painter.circle_stroke(center, unit * 0.32, stroke);
            let arrow = vec![
                center + vec2(unit * 0.20, -unit * 0.26),
                center + vec2(unit * 0.36, -unit * 0.10),
                center + vec2(unit * 0.12, -unit * 0.04),
            ];
            painter.add(Shape::line(arrow, stroke));
        }

        Icon::Check => {
            line(
                painter,
                box_rect,
                &[(5.0 / 24.0, 12.5 / 24.0), (10.0 / 24.0, 17.5 / 24.0), (19.5 / 24.0, 6.5 / 24.0)],
                stroke,
            );
        }

        Icon::Close => {
            line(painter, box_rect, &[(6.0 / 24.0, 6.0 / 24.0), (18.0 / 24.0, 18.0 / 24.0)], stroke);
            line(painter, box_rect, &[(18.0 / 24.0, 6.0 / 24.0), (6.0 / 24.0, 18.0 / 24.0)], stroke);
        }

        Icon::Minus => {
            line(
                painter,
                box_rect,
                &[(5.5 / 24.0, 12.0 / 24.0), (18.5 / 24.0, 12.0 / 24.0)],
                stroke,
            );
        }

        Icon::Plus => {
            line(
                painter,
                box_rect,
                &[(5.5 / 24.0, 12.0 / 24.0), (18.5 / 24.0, 12.0 / 24.0)],
                stroke,
            );
            line(
                painter,
                box_rect,
                &[(12.0 / 24.0, 5.5 / 24.0), (12.0 / 24.0, 18.5 / 24.0)],
                stroke,
            );
        }

        Icon::Search => {
            painter.circle_stroke(center_offset(box_rect, -0.06, -0.06), unit * 0.20, stroke);
            line(
                painter,
                box_rect,
                &[(15.0 / 24.0, 15.0 / 24.0), (20.0 / 24.0, 20.0 / 24.0)],
                stroke,
            );
        }

        Icon::Info => {
            let center = box_rect.center();
            painter.circle_stroke(center, unit * 0.34, stroke);
            painter.circle_filled(
                point(box_rect, 12.0 / 24.0, 7.6 / 24.0),
                unit * 0.055,
                color,
            );
            line(
                painter,
                box_rect,
                &[(12.0 / 24.0, 11.0 / 24.0), (12.0 / 24.0, 17.2 / 24.0)],
                stroke,
            );
        }

        Icon::Usb => {
            line(
                painter,
                box_rect,
                &[(12.0 / 24.0, 3.0 / 24.0), (12.0 / 24.0, 20.0 / 24.0)],
                stroke,
            );
            poly(
                painter,
                box_rect,
                &[
                    (9.0 / 24.0, 6.0 / 24.0),
                    (12.0 / 24.0, 3.0 / 24.0),
                    (15.0 / 24.0, 6.0 / 24.0),
                ],
                thin,
            );
            line(
                painter,
                box_rect,
                &[(12.0 / 24.0, 10.0 / 24.0), (7.0 / 24.0, 14.0 / 24.0), (7.0 / 24.0, 18.0 / 24.0)],
                thin,
            );
            painter.circle_filled(point(box_rect, 7.0 / 24.0, 19.0 / 24.0), unit * 0.045, color);
            painter.circle_filled(point(box_rect, 12.0 / 24.0, 21.0 / 24.0), unit * 0.04, color);
        }
    }
}

fn center_offset(rect: Rect, dx: f32, dy: f32) -> Pos2 {
    rect.center() + vec2(dx * rect.width(), dy * rect.height())
}
