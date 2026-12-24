//! 业务动作：解锁、创建、保存、复制、导入、锁定
use std::time::{Duration, Instant};

use crate::clipboard;
use crate::i18n::t;
use crate::importer;
use crate::model::{new_id, Entry, Group};
use crate::validation;
use crate::vault::Vault;

use super::state::{ChangePwState, EntryEditor, ImportDialog, ImportFormat, PwmApp, UnlockMode};
use super::util::{ MenuAction};

impl PwmApp {
    /// 构造应用：加载字体、SVG 加载器、应用主题与字体大小
    pub fn new(cc: &eframe::CreationContext<'_>, config: crate::config::Config) -> Self {
        super::util::setup_fonts(&cc.egui_ctx);
        egui_extras::install_image_loaders(&cc.egui_ctx);
        super::util::apply_theme_and_font(&cc.egui_ctx, &config);

        let path = super::util::vault_path();
        let mode = if path.exists() {
            UnlockMode::Unlock
        } else {
            UnlockMode::Create
        };
        Self {
            config,
            vault: None,
            vault_path: path,
            current_group: None,
            search: String::new(),
            unlock: super::state::UnlockState::new(mode),
            editing: None,
            new_group: None,
            settings_open: false,
            change_pw: ChangePwState::default(),
            change_pw_open: false,
            import_dialog: None,
            pending_delete: None,
            selected_entry: None,
            last_activity: Instant::now(),
            clipboard_clear_at: None,
            clipboard_last_text: String::new(),
            settings_error: String::new(),
        }
    }

    /// 锁定并回到解锁对话框
    pub(super) fn lock_now(&mut self) {
        if let Some(v) = self.vault.as_mut() {
            v.lock();
        }
        self.vault = None;
        self.unlock = super::state::UnlockState::new(UnlockMode::Unlock);
    }

    /// 提交解锁/创建（带校验）
    pub(super) fn submit_unlock(&mut self) {
        if self.unlock.mode == UnlockMode::Unlock {
            if let Err(k) = validation::validate_unlock(&self.unlock.password) {
                self.unlock.error = t(k).into();
                return;
            }
            let pw = self.unlock.password.clone();
            match Vault::open(self.vault_path.clone(), &pw) {
                Ok(v) => {
                    self.vault = Some(v);
                    self.unlock = super::state::UnlockState::new(UnlockMode::Hidden);
                    self.last_activity = Instant::now();
                }
                Err(e) => self.unlock.error = e,
            }
            return;
        }
        self.create_vault();
    }

    /// 创建新库（带主密码校验）
    fn create_vault(&mut self) {
        let p1 = self.unlock.password.clone();
        let p2 = self.unlock.confirm.clone();
        if let Err(k) = validation::validate_master(&p1, &p2) {
            self.unlock.error = t(k).into();
            return;
        }
        if let Some(parent) = self.vault_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        match Vault::create(self.vault_path.clone(), &p1) {
            Ok(v) => match v.save() {
                Ok(()) => {
                    self.vault = Some(v);
                    self.unlock = super::state::UnlockState::new(UnlockMode::Hidden);
                    self.last_activity = Instant::now();
                }
                Err(e) => self.unlock.error = e,
            },
            Err(e) => self.unlock.error = e,
        }
    }

    /// 新建条目对话框
    pub(super) fn new_entry(&mut self) {
        self.editing = Some(EntryEditor {
            id: String::new(),
            is_new: true,
            title: String::new(),
            username: String::new(),
            password: String::new(),
            url: String::new(),
            notes: String::new(),
            group_id: self.current_group.clone(),
            error: String::new(),
        });
    }

    /// 编辑条目对话框
    pub(super) fn edit_entry(&mut self, id: &str) {
        let Some(v) = self.vault.as_ref() else { return };
        let Some(e) = v.entries.iter().find(|e| e.id == id) else {
            return;
        };
        self.editing = Some(EntryEditor {
            id: e.id.clone(),
            is_new: false,
            title: e.title.clone(),
            username: e.username.clone(),
            password: e.password.clone(),
            url: e.url.clone(),
            notes: e.notes.clone(),
            group_id: e.group_id.clone(),
            error: String::new(),
        });
    }

    /// 保存条目：先校验，失败则把错误带回编辑框
    pub(super) fn save_entry(&mut self, mut ed: EntryEditor) {
        if let Err(k) = validation::validate_entry(&ed.title, &ed.password, &ed.url, &ed.notes) {
            ed.error = t(k).into();
            self.editing = Some(ed);
            return;
        }
        let Some(v) = self.vault.as_mut() else { return };
        let saved_id = if ed.is_new {
            let id = new_id();
            v.entries.push(Entry {
                id: id.clone(),
                title: ed.title.trim().to_string(),
                username: ed.username.trim().to_string(),
                password: ed.password,
                url: ed.url.trim().to_string(),
                notes: ed.notes,
                group_id: ed.group_id,
            });
            id
        } else {
            if let Some(e) = v.entries.iter_mut().find(|e| e.id == ed.id) {
                e.title = ed.title.trim().to_string();
                e.username = ed.username.trim().to_string();
                e.password = ed.password;
                e.url = ed.url.trim().to_string();
                e.notes = ed.notes;
                e.group_id = ed.group_id;
            }
            ed.id.clone()
        };
        let _ = v.save();
        self.last_activity = Instant::now();
        self.selected_entry = Some(saved_id);
    }

    /// 复制密码并登记 30 秒后清空
    pub(super) fn copy_password(&mut self, pw: &str) {
        if let Some(at) = clipboard::copy_sensitive(pw) {
            self.clipboard_clear_at = Some(at + Duration::from_secs(30));
            self.clipboard_last_text = pw.to_string();
        }
    }

    /// 按指定格式执行导入解析，返回条目列表
    pub(super) fn do_import(&mut self, dlg: &ImportDialog) -> Result<Vec<Entry>, String> {
        let path = std::path::Path::new(&dlg.path);
        match dlg.format {
            ImportFormat::Json => importer::import_json(path),
            ImportFormat::Csv => {
                let m = importer::detect_csv_mapping(path)?;
                importer::import_csv(path, &m)
            }
            ImportFormat::Auto => super::util::auto_import(path),
        }
    }

        /// 执行导入：先校验路径与格式，再解析
    pub(super) fn apply_import(&mut self, dlg: ImportDialog) {
        if let Err(k) = validation::validate_import_path(&dlg.path) {
            let mut d = dlg;
            d.error = t(k).into();
            self.import_dialog = Some(d);
            return;
        }
        match self.do_import(&dlg) {
            Ok(entries) => {
                if let Some(v) = self.vault.as_mut() {
                    v.entries.extend(entries);
                    let _ = v.save();
                }
                self.import_dialog = None;
                self.last_activity = Instant::now();
            }
            Err(e) => {
                let mut d = dlg;
                d.error = e;
                self.import_dialog = Some(d);
            }
        }
    }

    /// 提交修改主密码（校验新密码）
    pub(super) fn submit_change_pw(&mut self) {
        let p1 = self.change_pw.new_pw.clone();
        let p2 = self.change_pw.confirm.clone();
        if let Err(k) = validation::validate_change_pw(&p1, &p2) {
            self.change_pw.error = t(k).into();
            return;
        }
        if let Some(v) = self.vault.as_mut() {
            if let Err(e) = v.change_password(&p1) {
                self.change_pw.error = e;
                return;
            }
        }
        self.change_pw = ChangePwState::default();
        self.change_pw_open = false;
    }

    /// 分发菜单动作
    pub(super) fn dispatch_menu(&mut self, action: MenuAction, ctx: &eframe::egui::Context) {
        match action {
            MenuAction::None => {}
            MenuAction::NewEntry => self.new_entry(),
            MenuAction::NewGroup => {
                self.new_group = Some(super::state::NewGroupDialog::default())
            }
            MenuAction::Import => {
                self.import_dialog = Some(ImportDialog {
                    path: String::new(),
                    format: ImportFormat::Auto,
                    error: String::new(),
                })
            }
            MenuAction::Settings => self.settings_open = true,
            MenuAction::ChangePw => {
                self.change_pw = ChangePwState::default();
                self.change_pw_open = true;
            }
            MenuAction::Lock => self.lock_now(),
            MenuAction::Quit => ctx.send_viewport_cmd(eframe::egui::ViewportCommand::Close),
        }
    }

    /// 创建分组：校验非空、长度和重名，失败则保留对话框并报错
    pub(super) fn create_group(&mut self, name: &str) {
        let existing = self.vault.as_ref().map(|v| v.groups.clone()).unwrap_or_default();
        if let Err(k) = validation::validate_group(name, &existing) {
            self.new_group = Some(super::state::NewGroupDialog {
                name: name.to_string(),
                error: t(k).into(),
            });
            return;
        }
        let trimmed = name.trim().to_string();
        if let Some(v) = self.vault.as_mut() {
            v.groups.push(Group { id: new_id(), name: trimmed });
            let _ = v.save();
        }
        self.new_group = None;
    }

    /// 切换到新建库模式
    pub(super) fn switch_to_create(&mut self) {
        self.unlock = super::state::UnlockState::new(UnlockMode::Create);
    }

    /// 切换到解锁模式（库文件存在时有效）
    pub(super) fn switch_to_unlock(&mut self) {
        if self.vault_path.exists() {
            self.unlock = super::state::UnlockState::new(UnlockMode::Unlock);
        }
    }
}
