//! eframe::App 实现与主界面渲染
use std::collections::HashMap;
use std::time::{Duration, Instant};

use eframe::egui;
use egui_extras::{Column, TableBuilder};

use crate::clipboard;
use crate::i18n::t;
use crate::model::Entry;
use crate::password_gen;

use super::dialogs;
use super::state::{PwmApp, UnlockMode};
use super::util::{
    icon_button, icon_only_button, MenuAction, ICON_ADD, ICON_COPY, ICON_DELETE, ICON_EDIT,
    ICON_EYE, ICON_EYE_OFF, ICON_FOLDER, ICON_IMPORT, ICON_KEY, ICON_LOCK, ICON_QUIT,
    ICON_SETTINGS,ICON_URL,
};

impl eframe::App for PwmApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.input(|i| !i.events.is_empty()) {
            self.last_activity = Instant::now();
        }
        self.check_auto_lock();
        self.check_clipboard_clear();

        if self.unlock.mode != UnlockMode::Hidden {
            self.show_unlock_window(ctx);
            ctx.request_repaint_after(Duration::from_secs(1));
            return;
        }
        self.show_menu_bar(ctx);
        self.show_groups_panel(ctx);
        self.show_entry_detail(ctx);
        self.show_entries_panel(ctx);
        dialogs::show_all_dialogs(self, ctx);
        ctx.request_repaint_after(Duration::from_secs(1));
    }
}

impl PwmApp {
    /// 自动锁定检查
    fn check_auto_lock(&mut self) {
        if self.vault.is_none() {
            return;
        }
        let minutes = self.config.auto_lock_minutes;
        if minutes == 0 {
            return;
        }
        if self.last_activity.elapsed() >= Duration::from_secs(minutes as u64 * 60) {
            self.lock_now();
        }
    }

    /// 剪贴板到期清理
    fn check_clipboard_clear(&mut self) {
        let Some(at) = self.clipboard_clear_at else {
            return;
        };
        if Instant::now() >= at {
            clipboard::clear_if_unchanged(&self.clipboard_last_text);
            self.clipboard_clear_at = None;
            self.clipboard_last_text.clear();
        }
    }

    /// 解锁/创建窗口
    fn show_unlock_window(&mut self, ctx: &egui::Context) {
        let title = if self.unlock.mode == UnlockMode::Create {
            t("create.title")
        } else {
            t("unlock.title")
        };
        egui::Window::new(title)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| self.render_unlock_body(ui));
    }

    /// 解锁窗口内容：Grid 两列对齐
    fn render_unlock_body(&mut self, ui: &mut egui::Ui) {
        egui::Grid::new("unlock_grid")
            .num_columns(2)
            .spacing([12.0, 10.0])
            .show(ui, |ui| {
                ui.label(t("create.password"));
                ui.add(egui::TextEdit::singleline(&mut self.unlock.password).password(true));
                ui.end_row();
                if self.unlock.mode == UnlockMode::Create {
                    ui.label(t("create.confirm"));
                    ui.add(egui::TextEdit::singleline(&mut self.unlock.confirm).password(true));
                    ui.end_row();
                }
            });
        if !self.unlock.error.is_empty() {
            ui.colored_label(egui::Color32::RED, &self.unlock.error);
        }
        ui.add_space(6.0);
        ui.horizontal(|ui| self.render_unlock_buttons(ui));
    }

    /// 解锁/创建按钮与模式切换（带图标）
    fn render_unlock_buttons(&mut self, ui: &mut egui::Ui) {
        let (icon, submit_label) = if self.unlock.mode == UnlockMode::Create {
            (ICON_ADD, t("common.create"))
        } else {
            (ICON_KEY, t("common.unlock"))
        };
        if icon_button(ui, icon, submit_label).clicked() {
            self.submit_unlock();
        }
        if self.unlock.mode == UnlockMode::Unlock {
            if icon_button(ui, ICON_ADD, t("unlock.new_vault")).clicked() {
                self.switch_to_create();
            }
        } else if self.vault_path.exists() {
            if icon_button(ui, ICON_KEY, t("create.back_unlock")).clicked() {
                self.switch_to_unlock();
            }
        }
    }

    /// 顶部工具栏：只显示高反差图标，悬停显示功能名称
    fn show_menu_bar(&mut self, ctx: &egui::Context) {
        let mut action = MenuAction::None;
        let frame = egui::Frame::side_top_panel(&ctx.style())
            .inner_margin(egui::Margin::symmetric(8.0, 8.0));
        egui::TopBottomPanel::top("menu_bar")
            .frame(frame)
            .show(ctx, |ui| {
                ui.spacing_mut().button_padding = egui::vec2(8.0, 6.0);
                ui.spacing_mut().item_spacing.x = 6.0;

                ui.horizontal(|ui| {
                    if icon_only_button(ui, ICON_ADD, t("menu.new_entry")).clicked() {
                        action = MenuAction::NewEntry;
                    }
                    if icon_only_button(ui, ICON_FOLDER, t("menu.new_group")).clicked() {
                        action = MenuAction::NewGroup;
                    }
                    if icon_only_button(ui, ICON_IMPORT, t("menu.import")).clicked() {
                        action = MenuAction::Import;
                    }
                    if icon_only_button(ui, ICON_SETTINGS, t("menu.settings")).clicked() {
                        action = MenuAction::Settings;
                    }
                    if icon_only_button(ui, ICON_KEY, t("menu.change_password")).clicked() {
                        action = MenuAction::ChangePw;
                    }
                    if icon_only_button(ui, ICON_LOCK, t("menu.lock")).clicked() {
                        action = MenuAction::Lock;
                    }
                    if icon_only_button(ui, ICON_QUIT, t("menu.quit")).clicked() {
                        action = MenuAction::Quit;
                    }
                });
            });
        self.dispatch_menu(action, ctx);
    }

    /// 左侧分组面板：占满宽度 + 行间距
    fn show_groups_panel(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("groups")
            .resizable(true)
            .default_width(200.0)
            .show(ctx, |ui| {
                ui.add_space(4.0);
                ui.heading(t("group.title"));
                ui.separator();
                ui.add_space(4.0);
                egui::ScrollArea::vertical().show(ui, |ui| {
                    let row_height = 36.0;
                    let row_spacing = 8.0;
                    let width = ui.available_width();
                    if ui
                        .add_sized(
                            [width, row_height],
                            egui::SelectableLabel::new(
                                self.current_group.is_none(),
                                t("group.all"),
                            ),
                        )
                        .clicked()
                    {
                        self.current_group = None;
                    }
                    ui.add_space(row_spacing);
                    let groups = self
                        .vault
                        .as_ref()
                        .map(|v| v.groups.clone())
                        .unwrap_or_default();
                    for g in groups {
                        let sel = self.current_group.as_deref() == Some(&g.id);
                        if ui
                            .add_sized(
                                [width, row_height],
                                egui::SelectableLabel::new(sel, &g.name),
                            )
                            .clicked()
                        {
                            self.current_group = Some(g.id.clone());
                        }
                        ui.add_space(row_spacing);
                    }
                });
            });
    }

    /// 中央条目面板：搜索 + 表格
    fn show_entries_panel(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(t("search.placeholder"));
                ui.text_edit_singleline(&mut self.search);
            });
            ui.separator();
            let entries = self.filtered_entries();
            let group_names: HashMap<String, String> = self
                .vault
                .as_ref()
                .map(|v| {
                    v.groups
                        .iter()
                        .map(|g| (g.id.clone(), g.name.clone()))
                        .collect()
                })
                .unwrap_or_default();
            self.render_entry_table(ui, &entries, &group_names);
        });
    }

        /// 条目表格：点击选中，右键显示操作菜单
    fn render_entry_table(
        &mut self,
        ui: &mut egui::Ui,
        entries: &[Entry],
        group_names: &HashMap<String, String>,
    ) {
        let mut acts = RowActions::default();
        let selected = self.selected_entry.clone();

        TableBuilder::new(ui)
            .striped(true)
            .sense(egui::Sense::click())
            .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
            .column(Column::remainder().at_least(120.0))
            .column(Column::remainder().at_least(120.0))
            .column(Column::remainder().at_least(100.0))
            .column(Column::auto())
            .header(30.0, |mut header| {
                header.col(|ui| { ui.strong(t("entry.field.title")); });
                header.col(|ui| { ui.strong(t("entry.field.username")); });
                header.col(|ui| { ui.strong(t("entry.field.group")); });
                header.col(|ui| { ui.strong(""); });
            })
            .body(|body| {
                body.rows(48.0, entries.len(), |mut row| {
                    let idx = row.index();
                    let e = &entries[idx];
                    row.set_selected(selected.as_deref() == Some(e.id.as_str()));
                    row.col(|ui| { ui.label(&e.title); });
                    row.col(|ui| { ui.label(&e.username); });
                    row.col(|ui| {
                        let gname = e.group_id.as_ref()
                            .and_then(|id| group_names.get(id))
                            .map(|s| s.as_str())
                            .unwrap_or(t("group.none"));
                        ui.label(gname);
                    });
                    let mut btn_clicked = false;
                    row.col(|ui| {
                        ui.horizontal(|ui| {
                            if icon_only_button(ui, ICON_COPY, t("entry.copy_password")).clicked() {
                                acts.copy_password = Some(e.password.clone());
                                btn_clicked = true;
                            }
                            if icon_only_button(ui, ICON_EDIT, t("common.edit")).clicked() {
                                acts.edit = Some(e.id.clone());
                                btn_clicked = true;
                            }
                            if icon_only_button(ui, ICON_DELETE, t("common.delete")).clicked() {
                                acts.delete = Some(e.id.clone());
                                btn_clicked = true;
                            }
                        });
                    });
                    let resp = row.response();
                    if !btn_clicked && resp.clicked() {
                        acts.select = Some(e.id.clone());
                    }
                    resp.context_menu(|ui| entry_context_menu(ui, e, &mut acts));
                });
            });

        self.apply_row_actions(acts);
    }

        /// 执行右键/按钮产生的延迟动作
    fn apply_row_actions(&mut self, acts: RowActions) {
        if let Some(id) = acts.select {
            self.selected_entry = Some(id);
        }
        if let Some(pw) = acts.copy_password {
            self.copy_password(&pw);
        }
        if let Some(user) = acts.copy_username {
            if !user.is_empty() {
                clipboard::copy_plain(&user);
            }
        }
        if let Some(url) = acts.copy_url {
            if !url.is_empty() {
                clipboard::copy_plain(&url);
            }
        }
        if let Some(id) = acts.edit {
            self.edit_entry(&id);
        }
        if let Some(id) = acts.delete {
            self.pending_delete = Some(id);
        }
    }

    /// 应用搜索与分组过滤
    fn filtered_entries(&self) -> Vec<Entry> {
        let Some(v) = self.vault.as_ref() else {
            return Vec::new();
        };
        let filter = self.search.to_lowercase();
        v.entries
            .iter()
            .filter(|e| {
                if let Some(ref gid) = self.current_group {
                    if e.group_id.as_deref() != Some(gid.as_str()) {
                        return false;
                    }
                }
                if !filter.is_empty() {
                    let hit = e.title.to_lowercase().contains(&filter)
                        || e.username.to_lowercase().contains(&filter);
                    if !hit {
                        return false;
                    }
                }
                true
            })
            .cloned()
            .collect()
    }

    /// 底部详细信息面板：上边缘可拖动调整高度
    fn show_entry_detail(&mut self, ctx: &egui::Context) {
        let Some(id) = self.selected_entry.clone() else {
            return;
        };
        let entry = self
            .vault
            .as_ref()
            .and_then(|v| v.entries.iter().find(|e| e.id == id).cloned());
        let Some(e) = entry else {
            self.selected_entry = None;
            return;
        };

        let group_name = e
            .group_id
            .as_ref()
            .and_then(|gid| {
                self.vault
                    .as_ref()
                    .and_then(|v| v.groups.iter().find(|g| &g.id == gid))
                    .map(|g| g.name.clone())
            })
            .unwrap_or_else(|| t("group.none").to_string());

        let max_h = (ctx.available_rect().height() * 0.7).max(160.0);
        egui::TopBottomPanel::bottom("entry_detail")
            .resizable(true)
            .show_separator_line(true)
            .default_height(220.0)
            .min_height(120.0)
            .max_height(max_h)
            .frame(
                egui::Frame::side_top_panel(&ctx.style())
                    .inner_margin(egui::Margin::symmetric(10.0, 8.0)),
            )
            .show(ctx, |ui| {
                
                self.render_entry_detail(ui, &e, &group_name);
            });
    }

        /// 详细信息内容
    fn render_entry_detail(&mut self, ui: &mut egui::Ui, e: &Entry, group_name: &str) {
        let mut acts = RowActions::default();
        let header = ui.horizontal(|ui| {
            ui.heading(&e.title);
            if icon_button(ui, ICON_COPY, t("entry.copy_password")).clicked() {
                acts.copy_password = Some(e.password.clone());
            }
            if icon_button(ui, ICON_EDIT, t("common.edit")).clicked() {
                acts.edit = Some(e.id.clone());
            }
            if icon_button(ui, ICON_DELETE, t("common.delete")).clicked() {
                acts.delete = Some(e.id.clone());
            }
        });
        header.response.context_menu(|ui| entry_context_menu(ui, e, &mut acts));
        ui.separator();
        egui::Grid::new("detail_grid").num_columns(2).spacing([16.0, 8.0]).show(ui, |ui| {
            ui.label(t("entry.field.username"));
            ui.label(&e.username);
            ui.end_row();
            ui.label(t("entry.field.password"));
            self.render_detail_password(ui, &e.password);
            ui.end_row();
            ui.label(t("entry.field.url"));
            Self::render_detail_url(ui, &e.url);
            ui.end_row();
            ui.label(t("entry.field.group"));
            ui.label(group_name);
            ui.end_row();
            ui.label(t("entry.field.notes"));
            ui.label(&e.notes);
            ui.end_row();
        });
        self.apply_row_actions(acts);
    }

    /// 详情密码行：显示/隐藏 + 复制 + 强度
    fn render_detail_password(&mut self, ui: &mut egui::Ui, password: &str) {
        let reveal_id = egui::Id::new("detail_password_reveal");
        let revealed = ui.memory(|m| m.data.get_temp::<bool>(reveal_id).unwrap_or(false));
        let mut copy_clicked = false;
        ui.horizontal(|ui| {
            if revealed {
                ui.label(password);
            } else {
                ui.label("••••••••");
            }
            let eye = if revealed { ICON_EYE_OFF } else { ICON_EYE };
            if icon_only_button(
                ui,
                eye,
                if revealed {
                    "隐藏密码"
                } else {
                    "显示密码"
                },
            )
            .clicked()
            {
                ui.memory_mut(|m| m.data.insert_temp(reveal_id, !revealed));
            }
            if icon_only_button(ui, ICON_COPY, t("entry.copy_password")).clicked() {
                copy_clicked = true;
            }
            let (_, desc) = password_gen::strength(password);
            ui.label(desc);
        });
        if copy_clicked {
            self.copy_password(password);
        }
    }

    /// 详情 URL 行：可点击打开 + 复制
    fn render_detail_url(ui: &mut egui::Ui, url: &str) {
        if url.is_empty() {
            ui.label("");
            return;
        }
        ui.horizontal(|ui| {
            if ui.link(url).clicked() {
                open_url(url);
            }
            if icon_only_button(ui, ICON_COPY, t("common.copy")).clicked() {
                clipboard::copy_plain(url);
            }
        });
    }
}

/// 表格行/右键菜单产生的延迟动作
#[derive(Default)]
struct RowActions {
    select: Option<String>,
    copy_password: Option<String>,
    copy_username: Option<String>,
    copy_url: Option<String>,
    edit: Option<String>,
    delete: Option<String>,
}

/// 条目右键菜单内容（复制用户名/密码/URL、编辑、删除）
fn entry_context_menu(ui: &mut egui::Ui, e: &Entry, acts: &mut RowActions) {
    if icon_button(ui, ICON_COPY, t("entry.copy_username")).clicked() {
        acts.copy_username = Some(e.username.clone());
        ui.close_menu();
    }
    if icon_button(ui, ICON_KEY, t("entry.copy_password")).clicked() {
        acts.copy_password = Some(e.password.clone());
        ui.close_menu();
    }
    if icon_button(ui, ICON_URL, t("entry.copy_url")).clicked() {
        acts.copy_url = Some(e.url.clone());
        ui.close_menu();
    }
    ui.separator();
    if icon_button(ui, ICON_EDIT, t("common.edit")).clicked() {
        acts.edit = Some(e.id.clone());
        ui.close_menu();
    }
    if icon_button(ui, ICON_DELETE, t("common.delete")).clicked() {
        acts.delete = Some(e.id.clone());
        ui.close_menu();
    }
}
/// 用系统浏览器打开 URL
fn open_url(url: &str) {
    if url.is_empty() {
        return;
    }
    let target = if url.starts_with("http://") || url.starts_with("https://") {
        url.to_string()
    } else {
        format!("https://{}", url)
    };
    let _ = std::process::Command::new("xdg-open").arg(target).spawn();
}
