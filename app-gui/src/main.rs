/*
    SPDX-License-Identifier: AGPL-3.0-or-later
    SPDX-FileCopyrightText: 2026 Shomy
*/

mod adb;
mod app;
mod builtin;
mod config;
mod device;
mod external;
mod fastboot;
mod icons;
mod pages;
mod theme;
mod widgets;

use app::App;

fn main() -> eframe::Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 830.0])
            .with_min_inner_size([1024.0, 680.0])
            .with_title("Antumbra Studio"),
        ..Default::default()
    };

    eframe::run_native(
        "Antumbra Studio",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}
