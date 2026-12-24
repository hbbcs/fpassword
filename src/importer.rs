//! 导入器：通用 CSV（自动列映射）与 JSON
use crate::model::{new_id, Entry};

/// CSV 列映射（0-based 列索引）
#[derive(Clone, Debug)]
pub struct CsvMapping {
    pub title: usize,
    pub username: usize,
    pub password: usize,
    pub url: Option<usize>,
    pub notes: Option<usize>,
}

/// 根据表头自动推断列映射
pub fn detect_csv_mapping(path: &std::path::Path) -> Result<CsvMapping, String> {
    let mut rdr = csv::ReaderBuilder::new()
        .has_headers(true)
        .from_path(path)
        .map_err(|e| format!("打开 CSV 失败: {e}"))?;
    let headers = rdr.headers().map_err(|e| format!("读取表头失败: {e}"))?.clone();
    let find = |keys: &[&str]| -> Option<usize> {
        headers.iter().position(|h| {
            let hl = h.to_lowercase();
            keys.iter().any(|k| hl.contains(k))
        })
    };
    let title = find(&["title", "标题", "name", "名称"]).ok_or("未找到标题列")?;
    let password = find(&["password", "pass", "密码"]).ok_or("未找到密码列")?;
    let username = find(&["username", "user", "用户名", "账号", "login"]).unwrap_or(title);
    let url = find(&["url", "网址", "site", "website"]);
    let notes = find(&["notes", "备注", "comment"]);
    Ok(CsvMapping { title, username, password, url, notes })
}

/// 解析 CSV（跳过表头）为条目列表
pub fn import_csv(path: &std::path::Path, mapping: &CsvMapping) -> Result<Vec<Entry>, String> {
    let mut rdr = csv::ReaderBuilder::new()
        .has_headers(true)
        .from_path(path)
        .map_err(|e| format!("打开 CSV 失败: {e}"))?;
    let mut out = Vec::new();
    for rec in rdr.records() {
        let rec = rec.map_err(|e| format!("CSV 行错误: {e}"))?;
        let get = |i: Option<usize>| -> String {
            i.and_then(|idx| rec.get(idx)).unwrap_or("").to_string()
        };
        out.push(Entry {
            id: new_id(),
            title: get(Some(mapping.title)),
            username: get(Some(mapping.username)),
            password: get(Some(mapping.password)),
            url: get(mapping.url),
            notes: get(mapping.notes),
            group_id: None,
        });
    }
    Ok(out)
}

/// 解析 JSON 数组（字段名与 Entry 一致）
pub fn import_json(path: &std::path::Path) -> Result<Vec<Entry>, String> {
    let s = std::fs::read_to_string(path).map_err(|e| format!("读取失败: {e}"))?;
    let arr: Vec<serde_json::Value> =
        serde_json::from_str(&s).map_err(|e| format!("JSON 解析失败: {e}"))?;
    let mut out = Vec::new();
    for v in arr {
        let s = |k: &str| -> String {
            v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string()
        };
        out.push(Entry {
            id: new_id(),
            title: s("title"),
            username: s("username"),
            password: s("password"),
            url: s("url"),
            notes: s("notes"),
            group_id: v.get("group_id").and_then(|x| x.as_str()).map(|x| x.to_string()),
        });
    }
    Ok(out)
}