//! 所有对话框：条目编辑、分组、设置、改密、导入、删除确认
use eframe::egui;

use crate::i18n::{self, t};
use crate::password_gen::{self, GenOptions};

use super::state::{EntryEditor, ImportFormat, PwmApp};
use super::util::{
    apply_theme_and_font, icon_button, icon_only_button, ICON_CANCEL, ICON_DELETE, ICON_GENERATE,
    ICON_KEY, ICON_OK, ICON_QUIT,
};

/// 统一入口
pub fn show_all_dialogs(app: &mut PwmApp, ctx: &egui::Context) {
    show_entry_editor(app, ctx);
    show_new_group(app, ctx);
    show_settings(app, ctx);
    show_change_pw(app, ctx);
    show_import(app, ctx);
    show_delete_confirm(app, ctx);
}

/// 条目编辑窗口
fn show_entry_editor(app: &mut PwmApp, ctx: &egui::Context) {
    let Some(mut editor) = app.editing.take() else {
        return;
    };
    let groups = app
        .vault
        .as_ref()
        .map(|v| {
            v.groups
                .iter()
                .map(|g| (g.id.clone(), g.name.clone()))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let mut open = true;
    let mut submit = false;
    egui::Window::new(t("entry.title"))
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .default_width(460.0)
        .show(ctx, |ui| {
            egui::Grid::new("entry_edit_grid")
                .num_columns(2)
                .spacing([16.0, 12.0])
                .show(ui, |ui| {
                    render_editor_form(ui, &mut editor, &groups, &mut submit);
                });
            if !editor.error.is_empty() {
                ui.colored_label(egui::Color32::RED, &editor.error);
            }
        });
    if submit {
        app.save_entry(editor);
    } else if open {
        app.editing = Some(editor);
    }
}

/// 编辑表单内容（Grid 两列对齐）
fn render_editor_form(
    ui: &mut egui::Ui,
    editor: &mut EntryEditor,
    groups: &[(String, String)],
    submit: &mut bool,
) {
    ui.label(t("entry.field.title"));
    ui.add(egui::TextEdit::singleline(&mut editor.title).desired_width(300.0));
    ui.end_row();

    ui.label(t("entry.field.username"));
    ui.add(egui::TextEdit::singleline(&mut editor.username).desired_width(300.0));
    ui.end_row();

    ui.label(t("entry.field.password"));
    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(&mut editor.password)
                .password(true)
                .desired_width(200.0),
        );
        if icon_only_button(ui, ICON_GENERATE, t("entry.generate")).clicked() {
            editor.password = GenOptions::default().generate();
        }
        let (_, desc) = password_gen::strength(&editor.password);
        ui.label(desc);
    });
    ui.end_row();

    ui.label(t("entry.field.url"));
    ui.add(egui::TextEdit::singleline(&mut editor.url).desired_width(300.0));
    ui.end_row();

    ui.label(t("entry.field.notes"));
    ui.add(egui::TextEdit::singleline(&mut editor.notes).desired_width(300.0));
    ui.end_row();

    ui.label(t("entry.field.group"));
    render_group_combo(ui, editor, groups);
    ui.end_row();

    ui.label("");
    ui.horizontal(|ui| {
        if icon_button(ui, ICON_OK, t("common.ok")).clicked() {
            *submit = true;
        }
        if icon_button(ui, ICON_CANCEL, t("common.cancel")).clicked() {
            *submit = false;
        }
    });
}

/// 分组下拉框
fn render_group_combo(ui: &mut egui::Ui, editor: &mut EntryEditor, groups: &[(String, String)]) {
    let cur = editor
        .group_id
        .as_deref()
        .and_then(|id| groups.iter().find(|(gid, _)| gid == id))
        .map(|(_, n)| n.clone())
        .unwrap_or_else(|| t("group.none").to_string());
    egui::ComboBox::from_id_source("entry_group_combo")
        .selected_text(cur)
        .show_ui(ui, |ui| {
            if ui
                .selectable_label(editor.group_id.is_none(), t("group.none"))
                .clicked()
            {
                editor.group_id = None;
            }
            for (id, name) in groups {
                let sel = editor.group_id.as_deref() == Some(id.as_str());
                if ui.selectable_label(sel, name).clicked() {
                    editor.group_id = Some(id.clone());
                }
            }
        });
}

/// 新建分组窗口
fn show_new_group(app: &mut PwmApp, ctx: &egui::Context) {
    let Some(mut dlg) = app.new_group.take() else {
        return;
    };
    let mut open = true;
    let mut submit = false;
    egui::Window::new(t("group.new"))
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .show(ctx, |ui| {
            egui::Grid::new("new_group_grid")
                .num_columns(2)
                .spacing([12.0, 10.0])
                .show(ui, |ui| {
                    ui.label(t("group.name"));
                    ui.text_edit_singleline(&mut dlg.name);
                    ui.end_row();
                });
            if !dlg.error.is_empty() {
                ui.colored_label(egui::Color32::RED, &dlg.error);
            }
            ui.add_space(8.0);
            if icon_button(ui, ICON_OK, t("common.ok")).clicked() {
                submit = true;
            }
        });
    if submit {
        app.create_group(&dlg.name);
    } else if open {
        app.new_group = Some(dlg);
    }
}

/// 设置窗口：自动锁定、字体大小、主题、语言
fn show_settings(app: &mut PwmApp, ctx: &egui::Context) {
    if !app.settings_open {
        return;
    }
    let mut open = true;
    let mut auto_lock = app.config.auto_lock_minutes;
    let mut font_size = app.config.font_size;
    let mut theme = app.config.theme.clone();
    let mut language = app.config.language.clone();
    let mut changed = false;

    egui::Window::new(t("settings.title"))
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .default_width(380.0)
        .show(ctx, |ui| {
            egui::Grid::new("settings_grid")
                .num_columns(2)
                .spacing([20.0, 12.0])
                .show(ui, |ui| {
                    ui.label(t("settings.auto_lock"));
                    if ui
                        .add(egui::DragValue::new(&mut auto_lock).range(0..=120))
                        .changed()
                    {
                        changed = true;
                    }
                    ui.end_row();

                    ui.label(t("settings.font_size"));
                    if ui
                        .add(egui::Slider::new(&mut font_size, 10.0..=24.0).step_by(1.0))
                        .changed()
                    {
                        changed = true;
                    }
                    ui.end_row();

                    ui.label(t("settings.theme"));
                    egui::ComboBox::from_id_source("theme_combo")
                        .selected_text(theme_label(&theme))
                        .show_ui(ui, |ui| {
                            for (val, key) in [
                                ("dark", "theme.dark"),
                                ("light", "theme.light"),
                                ("system", "theme.system"),
                            ] {
                                if ui
                                    .selectable_value(&mut theme, val.into(), t(key))
                                    .clicked()
                                {
                                    changed = true;
                                }
                            }
                        });
                    ui.end_row();

                    ui.label(t("settings.language"));
                    egui::ComboBox::from_id_source("lang_combo")
                        .selected_text(if language == "en" {
                            "English"
                        } else {
                            "中文"
                        })
                        .show_ui(ui, |ui| {
                            if ui
                                .selectable_value(&mut language, "zh".into(), "中文")
                                .clicked()
                            {
                                changed = true;
                            }
                            if ui
                                .selectable_value(&mut language, "en".into(), "English")
                                .clicked()
                            {
                                changed = true;
                            }
                        });
                    ui.end_row();
                });
            if !app.settings_error.is_empty() {
                ui.colored_label(egui::Color32::RED, &app.settings_error);
            }
        });

    if changed {
        match crate::validation::validate_settings(auto_lock, font_size, &theme, &language) {
            Ok(()) => {
                app.settings_error.clear();
                app.config.auto_lock_minutes = auto_lock;
                app.config.font_size = font_size;
                app.config.theme = theme;
                if app.config.language != language {
                    app.config.language = language;
                    i18n::set_language(&app.config.language);
                }
                apply_theme_and_font(ctx, &app.config);
                app.config.save();
            }
            Err(k) => app.settings_error = t(k).to_string(),
        }
    }
    app.settings_open = open;
}

/// 主题标签
fn theme_label(theme: &str) -> &'static str {
    match theme {
        "light" => t("theme.light"),
        "system" => t("theme.system"),
        _ => t("theme.dark"),
    }
}

/// 修改主密码窗口
fn show_change_pw(app: &mut PwmApp, ctx: &egui::Context) {
    if !app.change_pw_open {
        return;
    }
    let mut open = true;
    let mut new_pw = app.change_pw.new_pw.clone();
    let mut confirm = app.change_pw.confirm.clone();
    let error = app.change_pw.error.clone();
    let mut submit = false;
    egui::Window::new(t("change_pw.title"))
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .default_width(360.0)
        .show(ctx, |ui| {
            egui::Grid::new("change_pw_grid")
                .num_columns(2)
                .spacing([12.0, 12.0])
                .show(ui, |ui| {
                    ui.label(t("change_pw.new"));
                    ui.add(egui::TextEdit::singleline(&mut new_pw).password(true));
                    ui.end_row();
                    ui.label(t("change_pw.confirm"));
                    ui.add(egui::TextEdit::singleline(&mut confirm).password(true));
                    ui.end_row();
                });
            if !error.is_empty() {
                ui.colored_label(egui::Color32::RED, &error);
            }
            ui.add_space(8.0);
            if icon_button(ui, ICON_KEY, t("common.ok")).clicked() {
                submit = true;
            }
        });
    app.change_pw.new_pw = new_pw;
    app.change_pw.confirm = confirm;
    app.change_pw.error = error;
    if submit {
        app.submit_change_pw();
    }
    if !open {
        app.change_pw_open = false;
    }
}

/// 导入窗口
fn show_import(app: &mut PwmApp, ctx: &egui::Context) {
    let Some(mut dlg) = app.import_dialog.take() else {
        return;
    };
    let mut open = true;
    let mut submit = false;
    egui::Window::new(t("import.title"))
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .default_width(420.0)
        .show(ctx, |ui| {
            egui::Grid::new("import_grid")
                .num_columns(2)
                .spacing([12.0, 12.0])
                .show(ui, |ui| {
                    ui.label(t("import.path"));
                    ui.text_edit_singleline(&mut dlg.path);
                    ui.end_row();
                    ui.label(t("import.format"));
                    egui::ComboBox::from_id_source("import_format")
                        .selected_text(format_label(dlg.format))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut dlg.format, ImportFormat::Auto, "Auto");
                            ui.selectable_value(&mut dlg.format, ImportFormat::Csv, "CSV");
                            ui.selectable_value(&mut dlg.format, ImportFormat::Json, "JSON");
                        });
                    ui.end_row();
                });
            if !dlg.error.is_empty() {
                ui.colored_label(egui::Color32::RED, &dlg.error);
            }
            ui.add_space(8.0);
            if icon_button(ui, ICON_OK, t("common.ok")).clicked() {
                submit = true;
            }
        });
    if submit {
        app.apply_import(dlg);
        return;
    }
    if open {
        app.import_dialog = Some(dlg);
    }
}

/// 删除确认窗口
fn show_delete_confirm(app: &mut PwmApp, ctx: &egui::Context) {
    let Some(id) = app.pending_delete.clone() else {
        return;
    };
    let mut window_open = true;
    let mut no_clicked = false;
    let mut confirm = false;
    egui::Window::new(t("delete.confirm"))
        .open(&mut window_open)
        .collapsible(false)
        .resizable(false)
        .show(ctx, |ui| {
            ui.label(t("delete.confirm.message"));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if icon_button(ui, ICON_DELETE, t("common.yes")).clicked() {
                    confirm = true;
                }
                if icon_button(ui, ICON_QUIT, t("common.no")).clicked() {
                    no_clicked = true;
                }
            });
        });
    if confirm {
        if let Some(v) = app.vault.as_mut() {
            v.entries.retain(|e| e.id != id);
            let _ = v.save();
        }
        if app.selected_entry.as_deref() == Some(id.as_str()) {
            app.selected_entry = None;
        }
        app.pending_delete = None;
        return;
    }
    if no_clicked || !window_open {
        app.pending_delete = None;
    }
}

/// 导入格式显示名
fn format_label(f: ImportFormat) -> &'static str {
    match f {
        ImportFormat::Auto => "Auto",
        ImportFormat::Csv => "CSV",
        ImportFormat::Json => "JSON",
    }
}
