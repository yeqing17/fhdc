//! hdc 命令贴士:内置常用命令,支持本地增删改、导入导出,
//! 并可钉成一个独立的小窗口浮在屏幕最前。

use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;

use eframe::egui;
use eframe::egui::Ui;
use serde::Deserialize;
use serde::Serialize;

/// 一条贴士。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheatItem {
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub title: String,
    pub command: String,
}

impl CheatItem {
    fn new(category: &str, title: &str, command: &str) -> Self {
        Self {
            category: category.to_owned(),
            title: title.to_owned(),
            command: command.to_owned(),
        }
    }
}

/// 内置默认命令。用户改过之后以本地存储为准。
fn defaults() -> Vec<CheatItem> {
    vec![
        CheatItem::new("设备", "查看设备", "hdc list targets"),
        CheatItem::new("设备", "设备版本", "hdc -v"),
        CheatItem::new("设备", "连接网络设备", "hdc tconn 192.168.1.100:8710"),
        CheatItem::new(
            "设备",
            "断开网络设备",
            "hdc tconn 192.168.1.100:8710 -remove",
        ),
        CheatItem::new("设备", "设备监听端口", "hdc tmode port 8710"),
        CheatItem::new("设备", "关闭监听", "hdc tmode port close"),
        CheatItem::new("设备", "重启 hdc 服务", "hdc kill"),
        CheatItem::new("设备", "指定设备执行", "hdc -t <connect-key> shell"),
        CheatItem::new("Shell", "进入交互终端", "hdc shell"),
        CheatItem::new(
            "Shell",
            "执行单条命令",
            "hdc shell \"ls -l /data/local/tmp\"",
        ),
        CheatItem::new(
            "Shell",
            "系统参数",
            "hdc shell param get const.product.model",
        ),
        CheatItem::new(
            "Shell",
            "系统版本",
            "hdc shell param get const.product.software.version",
        ),
        CheatItem::new("Shell", "内存占用", "hdc shell \"cat /proc/meminfo\""),
        CheatItem::new("Shell", "磁盘空间", "hdc shell \"df -h /data\""),
        CheatItem::new("Shell", "进程列表", "hdc shell \"ps -ef\""),
        CheatItem::new("Shell", "内核日志", "hdc shell dmesg"),
        CheatItem::new(
            "Shell",
            "截屏到文件",
            "hdc shell snapshot_display -f /data/local/tmp/screen.jpeg",
        ),
        CheatItem::new("应用", "列出应用", "hdc shell bm dump -a"),
        CheatItem::new("应用", "应用详情", "hdc shell bm dump -n <bundle>"),
        CheatItem::new(
            "应用",
            "启动应用",
            "hdc shell aa start -a EntryAbility -b <bundle>",
        ),
        CheatItem::new("应用", "强制停止", "hdc shell aa force-stop <bundle>"),
        CheatItem::new("应用", "清除数据", "hdc shell bm clean -n <bundle> -d"),
        CheatItem::new("应用", "安装 HAP", "hdc install app.hap"),
        CheatItem::new("应用", "卸载应用", "hdc uninstall <bundle>"),
        CheatItem::new(
            "文件",
            "上传文件",
            "hdc file send D:\\app.hap /data/local/tmp/app.hap",
        ),
        CheatItem::new(
            "文件",
            "下载文件",
            "hdc file recv /data/local/tmp/app.hap D:\\app.hap",
        ),
        CheatItem::new("文件", "列出目录", "hdc shell \"ls -l /data/local/tmp\""),
        CheatItem::new("日志", "实时日志", "hdc shell hilog"),
        CheatItem::new(
            "日志",
            "按 PID 抓日志",
            "hdc shell \"hilog -P $(pidof <bundle>)\"",
        ),
        CheatItem::new("日志", "清空日志", "hdc shell hilog -r"),
    ]
}

#[derive(Serialize, Deserialize)]
struct CheatFile {
    version: u32,
    items: Vec<CheatItem>,
}

pub struct CheatSheet {
    pub items: Vec<CheatItem>,
    pub query: String,
    pub editing: bool,
    /// 是否钉在屏幕最前(独立置顶窗口)。
    pub pinned: bool,
    pub status: Option<String>,
    /// 置顶窗口请求关闭时由子视口置位。
    close_requested: Arc<AtomicBool>,
}

impl CheatSheet {
    pub fn load(storage: Option<&dyn eframe::Storage>) -> Self {
        let items = storage
            .and_then(|storage| storage.get_string("fhdc.cheatsheet"))
            .and_then(|value| serde_json::from_str::<Vec<CheatItem>>(&value).ok())
            .unwrap_or_else(defaults);
        let pinned = storage
            .and_then(|storage| storage.get_string("fhdc.cheatsheet_pinned"))
            .is_some_and(|value| value == "1");
        Self {
            items,
            query: String::new(),
            editing: false,
            pinned,
            status: None,
            close_requested: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn save(&self, storage: &mut dyn eframe::Storage) {
        if let Ok(value) = serde_json::to_string(&self.items) {
            storage.set_string("fhdc.cheatsheet", value);
        }
        storage.set_string(
            "fhdc.cheatsheet_pinned",
            if self.pinned { "1" } else { "0" }.to_owned(),
        );
    }

    pub fn show(&mut self, ui: &mut Ui) {
        ui.heading("hdc 命令贴士");
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            if ui
                .selectable_label(self.editing, if self.editing { "完成" } else { "编辑" })
                .clicked()
            {
                self.editing = !self.editing;
            }
            if ui
                .selectable_label(self.pinned, "📌 钉在屏幕")
                .on_hover_text("打开一个置顶小窗,切到别的程序时仍显示在最前")
                .clicked()
            {
                self.pinned = !self.pinned;
            }
            if self.editing && ui.button("新增").clicked() {
                self.items.push(CheatItem::new("自定义", "新命令", "hdc "));
                self.editing = true;
            }
            if ui.button("导入…").clicked()
                && let Some(path) = rfd::FileDialog::new()
                    .add_filter("JSON", &["json"])
                    .pick_file()
            {
                match import(&path) {
                    Ok(items) => {
                        let added = merge(&mut self.items, items);
                        self.status = Some(format!("已导入 {added} 条"));
                    }
                    Err(error) => self.status = Some(format!("导入失败: {error}")),
                }
            }
            if ui.button("导出…").clicked()
                && let Some(path) = rfd::FileDialog::new()
                    .set_file_name("fhdc-hdc-cheatsheet.json")
                    .add_filter("JSON", &["json"])
                    .save_file()
            {
                match export(&self.items, &path) {
                    Ok(()) => self.status = Some("已导出".to_owned()),
                    Err(error) => self.status = Some(format!("导出失败: {error}")),
                }
            }
            ui.separator();
            ui.add(
                egui::TextEdit::singleline(&mut self.query)
                    .hint_text("搜索命令…")
                    .desired_width(200.0),
            );
        });
        if let Some(status) = &self.status {
            ui.label(egui::RichText::new(status).small().weak());
        }
        ui.add_space(4.0);

        let mut remove: Option<usize> = None;
        let mut swap: Option<(usize, usize)> = None;
        let mut copy: Option<String> = None;

        egui::ScrollArea::vertical()
            .auto_shrink([false, true])
            .show(ui, |ui| {
                let mut last_category: Option<String> = None;
                let mut visible = 0usize;
                for index in 0..self.items.len() {
                    let matches = {
                        let query = self.query.to_lowercase();
                        let item = &self.items[index];
                        query.is_empty()
                            || item.title.to_lowercase().contains(&query)
                            || item.command.to_lowercase().contains(&query)
                            || item.category.to_lowercase().contains(&query)
                    };
                    if !matches {
                        continue;
                    }
                    visible += 1;
                    if !self.editing
                        && last_category.as_deref() != Some(self.items[index].category.as_str())
                    {
                        if last_category.is_some() {
                            ui.add_space(6.0);
                        }
                        ui.label(
                            egui::RichText::new(&self.items[index].category)
                                .strong()
                                .small()
                                .color(crate::theme::ACCENT),
                        );
                        last_category = Some(self.items[index].category.clone());
                    }
                    egui::Frame::new()
                        .fill(ui.visuals().faint_bg_color)
                        .corner_radius(6.0)
                        .inner_margin(egui::Margin::symmetric(10, 6))
                        .show(ui, |ui| {
                            if self.editing {
                                ui.horizontal(|ui| {
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.items[index].category)
                                            .desired_width(88.0)
                                            .hint_text("分类"),
                                    );
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.items[index].title)
                                            .desired_width(200.0)
                                            .hint_text("说明"),
                                    );
                                    if ui.small_button("↑").clicked() && index > 0 {
                                        swap = Some((index - 1, index));
                                    }
                                    if ui.small_button("↓").clicked()
                                        && index + 1 < self.items.len()
                                    {
                                        swap = Some((index, index + 1));
                                    }
                                    if ui.small_button("×").clicked() {
                                        remove = Some(index);
                                    }
                                });
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.items[index].command)
                                        .desired_width(f32::INFINITY)
                                        .font(egui::TextStyle::Monospace),
                                );
                            } else {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new(&self.items[index].title).strong(),
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if ui
                                                .small_button("复制")
                                                .on_hover_text("复制命令到剪贴板")
                                                .clicked()
                                            {
                                                copy = Some(self.items[index].command.clone());
                                            }
                                            ui.add(
                                                egui::Label::new(
                                                    egui::RichText::new(&self.items[index].command)
                                                        .monospace()
                                                        .small(),
                                                )
                                                .wrap_mode(egui::TextWrapMode::Truncate),
                                            );
                                        },
                                    );
                                });
                            }
                        });
                    ui.add_space(4.0);
                }
                if visible == 0 {
                    ui.label(egui::RichText::new("没有匹配的命令。").weak());
                }
            });

        if let Some(text) = copy {
            ui.ctx().copy_text(text);
            self.status = Some("已复制".to_owned());
        }
        if let Some((a, b)) = swap {
            self.items.swap(a, b);
        }
        if let Some(index) = remove {
            self.items.remove(index);
        }
    }

    /// 置顶小窗:独立 OS 窗口,始终浮在其他程序之上。
    pub fn show_pinned(&mut self, context: &egui::Context) {
        if !self.pinned {
            return;
        }
        let items = self.items.clone();
        let query = self.query.to_lowercase();
        let close_requested = Arc::clone(&self.close_requested);
        context.show_viewport_immediate(
            egui::ViewportId::from_hash_of("fhdc-cheatsheet-window"),
            egui::ViewportBuilder::default()
                .with_title("Fhdc · hdc 命令贴士")
                .with_inner_size([440.0, 620.0])
                .with_min_inner_size([320.0, 300.0])
                .with_resizable(true)
                .with_decorations(true)
                .with_window_level(egui::WindowLevel::AlwaysOnTop),
            |ctx, _class| {
                egui::TopBottomPanel::top("cheatsheet-pinned-header").show(ctx, |ui| {
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.heading("hdc 命令贴士");
                        ui.label(egui::RichText::new("📌 置顶").small().weak());
                    });
                    ui.label(
                        egui::RichText::new("点击命令即可复制;编辑请回主窗口的「贴士」页。")
                            .small()
                            .weak(),
                    );
                    ui.add_space(4.0);
                });
                egui::CentralPanel::default().show(ctx, |ui| {
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            let mut last_category: Option<&str> = None;
                            for item in &items {
                                if !query.is_empty()
                                    && !item.title.to_lowercase().contains(&query)
                                    && !item.command.to_lowercase().contains(&query)
                                    && !item.category.to_lowercase().contains(&query)
                                {
                                    continue;
                                }
                                if last_category != Some(item.category.as_str()) {
                                    ui.add_space(4.0);
                                    ui.label(
                                        egui::RichText::new(&item.category)
                                            .strong()
                                            .small()
                                            .color(crate::theme::ACCENT),
                                    );
                                    last_category = Some(item.category.as_str());
                                }
                                ui.horizontal(|ui| {
                                    ui.label(egui::RichText::new(&item.title).small());
                                    if ui
                                        .add(
                                            egui::Button::new(
                                                egui::RichText::new(&item.command)
                                                    .monospace()
                                                    .small(),
                                            )
                                            .frame(false),
                                        )
                                        .on_hover_text("点击复制")
                                        .clicked()
                                        && let Ok(mut clipboard) = arboard::Clipboard::new()
                                    {
                                        let _ = clipboard.set_text(&item.command);
                                    }
                                });
                            }
                        });
                });
                if ctx.input(|input| input.viewport().close_requested()) {
                    close_requested.store(true, Ordering::Relaxed);
                }
            },
        );
        if self.close_requested.swap(false, Ordering::Relaxed) {
            self.pinned = false;
        }
    }
}

fn import(path: &std::path::Path) -> Result<Vec<CheatItem>, String> {
    let text = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
    let value: serde_json::Value =
        serde_json::from_str(&text).map_err(|error| error.to_string())?;
    match value {
        serde_json::Value::Array(_) => {
            serde_json::from_value(value).map_err(|error| error.to_string())
        }
        value => {
            let file: CheatFile =
                serde_json::from_value(value).map_err(|error| error.to_string())?;
            Ok(file.items)
        }
    }
}

fn export(items: &[CheatItem], path: &std::path::Path) -> Result<(), String> {
    let file = CheatFile {
        version: 1,
        items: items.to_vec(),
    };
    let text = serde_json::to_string_pretty(&file).map_err(|error| error.to_string())?;
    std::fs::write(path, text).map_err(|error| error.to_string())
}

/// 导入时跳过完全相同的条目,返回新增数量。
fn merge(existing: &mut Vec<CheatItem>, incoming: Vec<CheatItem>) -> usize {
    let mut added = 0;
    for item in incoming {
        if item.command.trim().is_empty() {
            continue;
        }
        let duplicate = existing
            .iter()
            .any(|current| current.title == item.title && current.command == item.command);
        if !duplicate {
            existing.push(item);
            added += 1;
        }
    }
    added
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_cover_core_commands() {
        let items = defaults();
        assert!(items.len() >= 20);
        assert!(items.iter().any(|item| item.command == "hdc list targets"));
        assert!(
            items
                .iter()
                .any(|item| item.command.contains("tmode port 8710"))
        );
    }

    #[test]
    fn merge_skips_duplicates_and_blanks() {
        let mut existing = vec![CheatItem::new("设备", "查看设备", "hdc list targets")];
        let added = merge(
            &mut existing,
            vec![
                CheatItem::new("设备", "查看设备", "hdc list targets"),
                CheatItem::new("自定义", "空命令", "  "),
                CheatItem::new("自定义", "安装", "hdc install a.hap"),
            ],
        );
        assert_eq!(added, 1);
        assert_eq!(existing.len(), 2);
    }

    #[test]
    fn json_roundtrip() {
        let items = defaults();
        let file = CheatFile {
            version: 1,
            items: items.clone(),
        };
        let text = serde_json::to_string(&file).expect("serialize");
        let back: CheatFile = serde_json::from_str(&text).expect("deserialize");
        assert_eq!(back.items.len(), items.len());
        assert_eq!(back.items[0].command, items[0].command);
    }
}
