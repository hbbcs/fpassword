//! 应用配置：界面语言、自动锁定时间、主题、字体大小
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

/// 主题模式："dark" / "light" / "system"
#[derive(Clone, Serialize, Deserialize)]
pub struct Config {
    pub language: String,
    pub auto_lock_minutes: u32,
    pub theme: String,
    pub font_size: f32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            language: "zh".into(),
            auto_lock_minutes: 5,
            theme: "dark".into(),
            font_size: 14.0,
        }
    }
}

impl Config {
    /// 默认配置文件路径
    pub fn default_path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("fpassword")
            .join("config.json")
    }

    /// 从磁盘加载配置，兼容旧配置缺字段
    pub fn load() -> Self {
        let mut cfg = fs::read_to_string(Self::default_path())
            .ok()
            .and_then(|s| serde_json::from_str::<Config>(&s).ok())
            .unwrap_or_default();
        if cfg.font_size < 10.0 || cfg.font_size > 28.0 {
            cfg.font_size = 14.0;
        }
        cfg
    }

    /// 保存配置到磁盘
    pub fn save(&self) {
        let p = Self::default_path();
        if let Some(parent) = p.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(s) = serde_json::to_string_pretty(self) {
            let _ = fs::write(&p, s);
        }
    }
}