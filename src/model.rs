//! 数据模型：分组与密码条目
use serde::{Deserialize, Serialize};

/// 分组（不嵌套）
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Group {
    pub id: String,
    pub name: String,
}

/// 密码条目
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Entry {
    pub id: String,
    pub title: String,
    pub username: String,
    pub password: String,
    pub url: String,
    pub notes: String,
    pub group_id: Option<String>,
}

/// 落盘记录：分组或条目
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum Record {
    Group(Group),
    Entry(Entry),
}

/// 生成随机 ID（16 位十六进制）
pub fn new_id() -> String {
    let bytes = crate::crypto::random_bytes::<8>();
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}