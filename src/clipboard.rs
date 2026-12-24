//! 剪贴板：复制敏感文本并支持延迟清空
use std::time::Instant;

/// 将文本复制到剪贴板，成功返回当前时刻
pub fn copy_sensitive(text: &str) -> Option<Instant> {
    let mut cb = arboard::Clipboard::new().ok()?;
    cb.set_text(text.to_string()).ok()?;
    Some(Instant::now())
}

/// 若剪贴板内容仍等于 expected，则清空，避免误清用户后来复制的内容
pub fn clear_if_unchanged(expected: &str) {
    if let Ok(mut cb) = arboard::Clipboard::new() {
        if let Ok(cur) = cb.get_text() {
            if cur == expected {
                let _ = cb.set_text(String::new());
            }
        }
    }
}

/// 直接复制文本，不登记自动清空（用于 URL 等非敏感内容）
pub fn copy_plain(text: &str) {
    if let Ok(mut cb) = arboard::Clipboard::new() {
        let _ = cb.set_text(text.to_string());
    }
}