//! 程序入口：加载配置、设置语言、启动 eframe
mod crypto;
mod model;
mod vault;
mod config;
mod i18n;
mod password_gen;
mod importer;
mod clipboard;
mod validation; 
mod app;

use eframe::egui;

fn main() -> eframe::Result<()> {
    let cfg = config::Config::load();
    i18n::set_language(&cfg.language);

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1000.0, 650.0])
            .with_min_inner_size([700.0, 500.0])
            .with_title(i18n::t("app.title")),
        ..Default::default()
    };

    eframe::run_native(
        "pwm",
        options,
        Box::new(move |cc| Ok(Box::new(app::PwmApp::new(cc, cfg)))),
    )
}