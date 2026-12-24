//! PwmApp 结构与所有辅助状态类型
use std::path::PathBuf;
use std::time::Instant;

use crate::config::Config;
use crate::vault::Vault;


/// 解锁/创建对话框模式
#[derive(PartialEq, Clone, Copy)]
pub enum UnlockMode {
    Hidden,
    Unlock,
    Create,
}

/// 解锁对话框状态
pub struct UnlockState {
    pub mode: UnlockMode,
    pub password: String,
    pub confirm: String,
    pub error: String,
}


impl UnlockState {
    pub fn new(mode: UnlockMode) -> Self {
        Self { mode, password: String::new(), confirm: String::new(), error: String::new() }
    }
}


/// 修改主密码输入状态
#[derive(Default)]
pub struct ChangePwState {
    pub new_pw: String,
    pub confirm: String,
    pub error: String,
}

/// 导入格式
#[derive(PartialEq, Clone, Copy)]
pub enum ImportFormat {
    Auto,
    Csv,
    Json,
}

/// 导入对话框状态
pub struct ImportDialog {
    pub path: String,
    pub format: ImportFormat,
    pub error: String,
}

/// 应用主状态
pub struct PwmApp {
    pub config: Config,
    pub vault: Option<Vault>,
    pub vault_path: PathBuf,
    pub current_group: Option<String>,
    pub search: String,
    pub unlock: UnlockState,
    pub editing: Option<EntryEditor>,
    
    pub settings_open: bool,
    pub change_pw: ChangePwState,
    pub change_pw_open: bool,
    pub import_dialog: Option<ImportDialog>,
    pub pending_delete: Option<String>,
    pub selected_entry: Option<String>,
    pub last_activity: Instant,
    pub clipboard_clear_at: Option<Instant>,
    pub clipboard_last_text: String,
    pub new_group: Option<NewGroupDialog>,
    pub settings_error: String,     
}

/// 条目编辑对话框
pub struct EntryEditor {
    pub id: String,
    pub is_new: bool,
    pub title: String,
    pub username: String,
    pub password: String,
    pub url: String,
    pub notes: String,
    pub group_id: Option<String>,
    pub error: String,
}

/// 新建分组对话框状态
#[derive(Default)]
pub struct NewGroupDialog {
    pub name: String,
    pub error: String,
}