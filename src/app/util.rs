//! 辅助工具：字体、SVG 图标、主题与字体应用、库路径、菜单动作
use std::path::PathBuf;

use eframe::egui;

/// 菜单动作
pub enum MenuAction {
    None,
    NewEntry,
    NewGroup,
    Import,
    Settings,
    ChangePw,
    Lock,
    Quit,
}

/// 内嵌 SVG 图标定义（每个图标有唯一 URI，避免缓存冲突）
#[derive(Clone, Copy)]
pub struct Icon {
    pub uri: &'static str,
    pub svg: &'static str,
}

pub const ICON_OK: Icon = Icon {
    uri: "bytes://ok.svg",
    svg: r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="#fff"><path d="M9 16.17L4.83 12l-1.42 1.41L9 19 21 7l-1.41-1.41z"/></svg>"##,
};
pub const ICON_CANCEL: Icon = Icon {
    uri: "bytes://cancel.svg",
    svg: r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="#fff"><path d="M19 6.41L17.59 5 12 10.59 6.41 5 5 6.41 10.59 12 5 17.59 6.41 19 12 13.41 17.59 19 19 17.59 13.41 12z"/></svg>"##,
};
pub const ICON_ADD: Icon = Icon {
    uri: "bytes://add.svg",
    svg: r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="#fff"><path d="M11 5h2v6h6v2h-6v6h-2v-6H5v-2h6z"/></svg>"##,
};
pub const ICON_FOLDER: Icon = Icon {
    uri: "bytes://folder.svg",
    svg: r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="#fff"><path d="M3 5h7l2 2h9v12H3z"/></svg>"##,
};
pub const ICON_IMPORT: Icon = Icon {
    uri: "bytes://import.svg",
    svg: r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="#fff"><path d="M11 4h2v9l3-3 1.4 1.4L12 16.8 6.6 11.4 8 10l3 3zM5 19h14v2H5z"/></svg>"##,
};
pub const ICON_SETTINGS: Icon = Icon {
    uri: "bytes://settings.svg",
    svg: r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="#fff"><path d="M12 8a4 4 0 100 8 4 4 0 000-8zm8.5 4a7 7 0 01-.1 1.2l2 1.6-2 3.4-2.4-1a7 7 0 01-2 1.2L15.6 21h-4l-.4-2.6a7 7 0 01-2-1.2l-2.4 1-2-3.4 2-1.6A7 7 0 016.7 12a7 7 0 01.1-1.2l-2-1.6 2-3.4 2.4 1a7 7 0 012-1.2L11.6 3h4l.4 2.6a7 7 0 012 1.2l2.4-1 2 3.4-2 1.6c.1.4.1.8.1 1.2z"/></svg>"##,
};
pub const ICON_KEY: Icon = Icon {
    uri: "bytes://key.svg",
    svg: r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="#fff"><path d="M14 7a4 4 0 11-2.8 6.8L9 16H7v2H5v2H3v-4l6.2-6.2A4 4 0 0114 7zm2 2a2 2 0 100 4 2 2 0 000-4z"/></svg>"##,
};
pub const ICON_LOCK: Icon = Icon {
    uri: "bytes://lock.svg",
    svg: r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="#fff"><path d="M7 10V7a5 5 0 0110 0v3h2v11H5V10h2zm2 0h6V7a3 3 0 00-6 0v3z"/></svg>"##,
};
pub const ICON_QUIT: Icon = Icon {
    uri: "bytes://quit.svg",
    svg: r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="#fff"><path d="M10 4h9v16h-9v-2h7V6h-7V4zm3 7h6v2h-6v3l-5-4 5-4v3z"/></svg>"##,
};
pub const ICON_EDIT: Icon = Icon {
    uri: "bytes://edit.svg",
    svg: r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="#fff"><path d="M4 17.2V20h2.8L18 8.8 15.2 6 4 17.2zM20.7 7.3a1 1 0 000-1.4l-1.6-1.6a1 1 0 00-1.4 0L16.2 5.8 19 8.6l1.7-1.3z"/></svg>"##,
};
pub const ICON_DELETE: Icon = Icon {
    uri: "bytes://delete.svg",
    svg: r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="#fff"><path d="M6 7h12l-1 13H7L6 7zm3-3h6l1 2H8l1-2zM4 6h16v2H4V6z"/></svg>"##,
};
pub const ICON_COPY: Icon = Icon {
    uri: "bytes://copy.svg",
    svg: r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="#fff"><path d="M8 3h11v14H8V3zm-3 4h2v12h9v2H5V7z"/></svg>"##,
};
pub const ICON_EYE: Icon = Icon {
    uri: "bytes://eye.svg",
    svg: r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="#fff"><path d="M12 5c5 0 9 4 10 7-1 3-5 7-10 7S3 15 2 12c1-3 5-7 10-7zm0 3a4 4 0 100 8 4 4 0 000-8zm0 2a2 2 0 110 4 2 2 0 010-4z"/></svg>"##,
};
pub const ICON_EYE_OFF: Icon = Icon {
    uri: "bytes://eye_off.svg",
    svg: r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="#fff"><path d="M3.3 4.7l16 16 1.4-1.4L5 3.3 3.3 4.7zM12 7c4.4 0 8 3.4 9 5-.5 1.3-1.9 3-4 4.2L15.4 14A4 4 0 0110 8.6L8.6 7.2C9.6 7.1 10.7 7 12 7zm0 3a2 2 0 110 4 2 2 0 010-4z"/></svg>"##,
};
pub const ICON_GENERATE: Icon = Icon {
    uri: "bytes://generate.svg",
    svg: r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="#fff"><path d="M5 4h14v16H5zM7 6v12h10V6H7zm1 2h2v2H8V8zm4 0h4v2h-4V8zm-4 4h8v2H8v-2z"/></svg>"##,
};
pub const ICON_URL: Icon = Icon {
    uri: "bytes://url.svg",
    svg: r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="#fff"><path d="M3.9 12a3.1 3.1 0 013.1-3.1h4v-2h-4A5.1 5.1 0 001.9 12a5.1 5.1 0 005.1 5.1h4v-2h-4A3.1 3.1 0 013.9 12zm4.1 1h8v-2H8v2zm8-6.1h-4v2h4a3.1 3.1 0 010 6.2h-4v2h4a5.1 5.1 0 000-10.2z"/></svg>"##,
};
/// 根据当前深浅主题返回与按钮背景反差较大的图标颜色
pub fn icon_color(ui: &egui::Ui) -> egui::Color32 {
    if ui.visuals().dark_mode {
        egui::Color32::from_rgb(240, 245, 250)
    } else {
        egui::Color32::from_rgb(20, 25, 30)
    }
}

/// 将 SVG 转为指定颜色的 egui 图片元素
pub fn icon_image_tinted(icon: Icon, size: f32, tint: egui::Color32) -> egui::Image<'static> {
    egui::Image::new(egui::ImageSource::Bytes {
        uri: icon.uri.into(),
        bytes: egui::load::Bytes::Static(icon.svg.as_bytes()),
    })
    .fit_to_exact_size(egui::vec2(size, size))
    .tint(tint)
}

/// 图文按钮（用于对话框、详情区）
pub fn icon_button(ui: &mut egui::Ui, icon: Icon, text: &str) -> egui::Response {
    let tint = icon_color(ui);
    ui.add(egui::Button::image_and_text(
        icon_image_tinted(icon, 16.0, tint),
        text,
    ))
}

/// 纯图标按钮：只显示图标，悬停显示提示文字
pub fn icon_only_button(ui: &mut egui::Ui, icon: Icon, tooltip: &str) -> egui::Response {
    let tint = icon_color(ui);
    ui.add(
        egui::Button::image(icon_image_tinted(icon, 18.0, tint)).min_size(egui::vec2(32.0, 28.0)),
    )
    .on_hover_text(tooltip)
}

/// 应用主题与字体大小
pub fn apply_theme_and_font(ctx: &egui::Context, cfg: &crate::config::Config) {
    // 直接使用 Visuals，避免不同 egui 0.28 小版本 Theme API 差异
    let visuals = match cfg.theme.as_str() {
        "light" => egui::Visuals::light(),
        "dark" => egui::Visuals::dark(),
        _ => {
            // 跟随系统：0.28 下无法稳定读取系统主题时，默认深色兜底
            egui::Visuals::dark()
        }
    };
    ctx.set_visuals(visuals);

    let base = cfg.font_size;
    ctx.style_mut(|style| {
        style
            .text_styles
            .insert(egui::TextStyle::Body, egui::FontId::proportional(base));
        style.text_styles.insert(
            egui::TextStyle::Button,
            egui::FontId::proportional(base + 1.0),
        );
        style.text_styles.insert(
            egui::TextStyle::Small,
            egui::FontId::proportional((base - 2.0).max(9.0)),
        );
        style.text_styles.insert(
            egui::TextStyle::Heading,
            egui::FontId::proportional(base + 6.0),
        );
        style
            .text_styles
            .insert(egui::TextStyle::Monospace, egui::FontId::monospace(base));
    });
}

/// 库文件默认路径
pub fn vault_path() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("fpassword")
        .join("vault.pwm")
}

/// 加载系统中文字体
pub fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    if let Some(bytes) = load_cjk_font() {
        fonts
            .font_data
            .insert("cjk".to_owned(), egui::FontData::from_owned(bytes).into());
        fonts
            .families
            .get_mut(&egui::FontFamily::Proportional)
            .unwrap()
            .insert(0, "cjk".to_owned());
        fonts
            .families
            .get_mut(&egui::FontFamily::Monospace)
            .unwrap()
            .push("cjk".to_owned());
    }
    ctx.set_fonts(fonts);
}

/// 寻找系统中文字体
fn load_cjk_font() -> Option<Vec<u8>> {
    let paths = [
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/wqy/wqy-microhei.ttc",
        "/usr/share/fonts/truetype/wqy/wqy-zenhei.ttc",
    ];
    paths.iter().find_map(|p| std::fs::read(p).ok())
}

/// 按扩展名自动导入
pub fn auto_import(path: &std::path::Path) -> Result<Vec<crate::model::Entry>, String> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    match ext.as_str() {
        "json" => crate::importer::import_json(path),
        "csv" => {
            let m = crate::importer::detect_csv_mapping(path)?;
            crate::importer::import_csv(path, &m)
        }
        _ => Err("无法识别文件扩展名".into()),
    }
}
