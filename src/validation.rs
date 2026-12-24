//! 所有表单的输入校验规则（返回 i18n 键）
use crate::model::Group;

/// 校验解锁密码：不能为空
pub fn validate_unlock(pw: &str) -> Result<(), &'static str> {
    if pw.trim().is_empty() {
        return Err("err.password_empty");
    }
    Ok(())
}

/// 校验主密码：不能为空、至少 8 位、两次一致
pub fn validate_master(pw: &str, confirm: &str) -> Result<(), &'static str> {
    if pw.is_empty() {
        return Err("err.password_empty");
    }
    if pw.chars().count() < 8 {
        return Err("err.password_short");
    }
    if pw != confirm {
        return Err("err.mismatch");
    }
    Ok(())
}

/// 校验修改主密码（只校验新密码与确认）
pub fn validate_change_pw(new_pw: &str, confirm: &str) -> Result<(), &'static str> {
    validate_master(new_pw, confirm)
}

/// 校验条目字段
pub fn validate_entry(
    title: &str,
    password: &str,
    url: &str,
    notes: &str,
) -> Result<(), &'static str> {
    let t = title.trim();
    if t.is_empty() {
        return Err("err.title_empty");
    }
    if t.chars().count() > 200 {
        return Err("err.title_too_long");
    }
    if password.is_empty() {
        return Err("err.entry_password_empty");
    }
    if password.chars().count() > 1000 {
        return Err("err.password_too_long");
    }
    validate_url(url)?;
    if notes.chars().count() > 5000 {
        return Err("err.notes_too_long");
    }
    Ok(())
}

/// 校验 URL：可为空；非空时不能含空白/控制字符
pub fn validate_url(url: &str) -> Result<(), &'static str> {
    let u = url.trim();
    if u.is_empty() {
        return Ok(());
    }
    if u.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("err.url_invalid");
    }
    let lower = u.to_lowercase();
    if lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("ftp://")
    {
        let rest = u.splitn(2, "://").nth(1).unwrap_or("");
        if rest.is_empty() {
            return Err("err.url_invalid");
        }
        return Ok(());
    }
    if u.contains("://") {
        return Err("err.url_invalid");
    }
    if !u.contains('.') && u != "localhost" {
        return Err("err.url_invalid");
    }
    Ok(())
}

/// 校验分组名：非空、长度限制、不允许重名
pub fn validate_group(name: &str, groups: &[Group]) -> Result<(), &'static str> {
    let n = name.trim();
    if n.is_empty() {
        return Err("err.group_empty");
    }
    if n.chars().count() > 50 {
        return Err("err.group_too_long");
    }
    if groups
        .iter()
        .any(|g| g.name.eq_ignore_ascii_case(n) || g.name == n)
    {
        return Err("err.group_duplicate");
    }
    Ok(())
}

/// 校验导入路径：非空且必须是已存在的文件
pub fn validate_import_path(path: &str) -> Result<(), &'static str> {
    let p = path.trim();
    if p.is_empty() {
        return Err("err.file_empty");
    }
    let path = std::path::Path::new(p);
    if !path.exists() || !path.is_file() {
        return Err("err.file_not_found");
    }
    Ok(())
}

/// 校验设置值范围
pub fn validate_settings(
    auto_lock: u32,
    font_size: f32,
    theme: &str,
    language: &str,
) -> Result<(), &'static str> {
    if auto_lock > 120 {
        return Err("err.auto_lock_range");
    }
    if !(10.0..=24.0).contains(&font_size) {
        return Err("err.font_size_range");
    }
    if !matches!(theme, "dark" | "light" | "system") {
        return Err("err.theme_invalid");
    }
    if !matches!(language, "zh" | "en") {
        return Err("err.language_invalid");
    }
    Ok(())
}