use super::resource_info::Entry;
use super::*;
use plugin_host::{Item, Plugin};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

#[derive(Default)]
pub(super) struct Plugins {
    pub entries: Option<Result<Vec<Entry>, String>>,
    active: BTreeMap<PathBuf, Plugin>,
    pub log: std::collections::VecDeque<String>,
}
impl Plugins {
    #[cfg(test)]
    fn action(&mut self, root: &Path, dir: &Path, action: Action) -> Result<String, String> {
        self.run(root, dir, action, None)
    }
    fn run(
        &mut self,
        root: &Path,
        dir: &Path,
        action: Action,
        ws: Option<&mut crate::workspace::Workspace>,
    ) -> Result<String, String> {
        let name = dir.file_name().unwrap_or_default().to_string_lossy();
        let result = match action {
            Action::Load => {
                let selected = self
                    .entries
                    .as_ref()
                    .and_then(|r| r.as_ref().ok())
                    .and_then(|v| v.iter().find(|e| e.dir == dir))
                    .ok_or("请刷新插件列表")?;
                let current = super::resource_info::plugins_at(root)?
                    .into_iter()
                    .find(|e| e.dir == dir)
                    .ok_or("插件目录已变化，请刷新")?;
                if current.main != selected.main || current.label != selected.label {
                    return Err("插件清单已变化，请刷新".into());
                }
                let path = current.main.ok_or("插件入口不可用")?;
                if self.active.contains_key(dir) {
                    return Err("插件已加载".into());
                }
                if self.active.len() >= 8 {
                    return Err("最多同时启用 8 个插件".into());
                }
                if !path.starts_with(root.canonicalize().map_err(|e| e.to_string())?)
                    || path.metadata().map_err(|e| e.to_string())?.len()
                        > plugin_host::SOURCE_LIMIT as u64
                {
                    return Err("入口路径异常或脚本大于 1 MiB".into());
                }
                let source = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
                let mut session = ws.map(|ws| ws.plugin_session());
                let plugin = Plugin::load_with(
                    &source,
                    session
                        .as_mut()
                        .map(|s| s as &mut dyn plugin_host::EditorApi),
                )
                .map_err(|e| e.to_string())?;
                if let Some(s) = session {
                    s.commit()?;
                }
                self.active.insert(dir.to_owned(), plugin);
                Ok("已加载")
            }
            Action::Unload => {
                let mut p = self.active.remove(dir).ok_or("插件已卸载")?;
                let result = p.unload().map(|_| "已卸载");
                self.record(&name, p.take_log());
                result
            }
            Action::Click(item) => {
                let mut session = ws.map(|ws| ws.plugin_session());
                let result = self.active.get_mut(dir).ok_or("插件已卸载")?.click_with(
                    &item.menu,
                    &item.id,
                    session
                        .as_mut()
                        .map(|s| s as &mut dyn plugin_host::EditorApi),
                );
                result.and_then(|_| {
                    if let Some(s) = session {
                        s.commit().map_err(plugin_host::mlua::Error::runtime)?;
                    }
                    Ok("执行完成")
                })
            }
        };
        if let Some(p) = self.active.get_mut(dir) {
            let lines = p.take_log();
            self.record(&name, lines);
        }
        result
            .map(|s| format!("{name} · {s}"))
            .map_err(|e| e.to_string())
    }
    fn record(&mut self, name: &str, lines: Vec<String>) {
        for line in lines {
            if self.log.len() >= 64 {
                self.log.pop_front();
            }
            self.log.push_back(format!("[{name}] {line}"));
        }
    }
}

#[cfg(test)]
impl Editor {
    pub(super) fn probe_plugin_window(&mut self, phase: u8, cx: &mut Context<Self>) {
        let dir = self.ws.project.root.join("plugins/WindowMenu");
        match phase {
            0 => {
                std::fs::create_dir_all(&dir).unwrap();
                std::fs::write(
                    dir.join("package.json"),
                    r#"{"name":"WindowMenu","main":"main.lua"}"#,
                )
                .unwrap();
                std::fs::write(
                    dir.join("main.lua"),
                    r#"
                    local m=App.menu:GetSubMenu('tool')
                    m:AddItem('Window command','probe',function()
                        assert(App.project.allPackages.Count>0)
                        local d=App.docView.activeDoc
                        assert(d and d.packageItem:GetURL()==d.docURL and d.content.numChildren>0)
                        fprint('window ok')
                    end)
                    function onDestroy() m:RemoveItem('probe');fprint('unloaded') end
                "#,
                )
                .unwrap();
                self.switch_inspector(docks::Inspect::Plugins, cx);
                assert!(self.plugins.active.is_empty());
                self.plugin_action(&dir, Action::Load, cx);
                assert_eq!(self.plugins.active[&dir].items().len(), 1);
            }
            1 => {
                self.docks.menu = Some("工具");
            }
            2 => {
                let item = self.plugins.active[&dir].items().remove(0);
                assert_eq!(item.menu, "tool");
                self.docks.menu = None;
                self.plugin_action(&dir, Action::Click(item), cx);
                self.switch_inspector(docks::Inspect::Console, cx);
                assert_eq!(self.plugins.log.back().unwrap(), "[WindowMenu] window ok");
            }
            3 => {
                self.switch_inspector(docks::Inspect::Plugins, cx);
                self.plugin_action(&dir, Action::Unload, cx);
                assert_eq!(self.plugins.log.back().unwrap(), "[WindowMenu] unloaded");
                assert!(self.plugins.active.is_empty());
            }
            _ => self.switch_inspector(docks::Inspect::Design, cx),
        }
        cx.notify();
    }
}

enum Action {
    Load,
    Unload,
    Click(Item),
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture(root: &Path, folder: &str) -> PathBuf {
        let dir = root.join("plugins").join(folder);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("package.json"),
            r#"{"name":"test","main":"main.lua"}"#,
        )
        .unwrap();
        std::fs::write(dir.join("main.lua"),"local m=App.menu:GetSubMenu('tool'); m:AddItem('Hello','test',function() fprint('clicked') end); function onDestroy() fprint('destroyed') end").unwrap();
        dir
    }
    #[test]
    fn duplicate_menu_ids_are_local_and_changed_manifest_needs_refresh() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let a = fixture(root, "a");
        let b = fixture(root, "b");
        let mut p = Plugins {
            entries: Some(super::super::resource_info::plugins_at(root)),
            ..Default::default()
        };
        assert!(p.active.is_empty());
        for dir in [&a, &b] {
            p.action(root, dir, Action::Load).unwrap();
        }
        let item = p.active[&a].items().remove(0);
        p.action(root, &a, Action::Click(item.clone())).unwrap();
        p.action(root, &a, Action::Unload).unwrap();
        assert!(p.action(root, &a, Action::Click(item.clone())).is_err());
        p.action(root, &b, Action::Click(item)).unwrap();
        assert_eq!(
            p.log.iter().map(String::as_str).collect::<Vec<_>>(),
            ["[a] clicked", "[a] destroyed", "[b] clicked"]
        );
        std::fs::write(
            a.join("package.json"),
            r#"{"name":"test","main":"../b/main.lua"}"#,
        )
        .unwrap();
        assert!(p.action(root, &a, Action::Load).is_err());
        assert_eq!(p.active.len(), 1);
    }
    #[test]
    #[ignore = "requires the official HelloWorld plugin directory"]
    fn official_hello_world() {
        let src = PathBuf::from(std::env::var_os("REA_HELLO_PLUGIN").unwrap());
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let dir = root.join("plugins/HelloWorld");
        std::fs::create_dir_all(&dir).unwrap();
        for name in ["main.lua", "package.json"] {
            std::fs::copy(src.join(name), dir.join(name)).unwrap();
        }
        let mut p = Plugins {
            entries: Some(super::super::resource_info::plugins_at(root)),
            ..Default::default()
        };
        p.action(root, &dir, Action::Load).unwrap();
        let item = p.active[&dir].items().remove(0);
        assert_eq!(
            (&*item.menu, &*item.text, &*item.id),
            ("tool", "Say hello world", "test")
        );
        p.action(root, &dir, Action::Click(item)).unwrap();
        assert_eq!(p.log.back().unwrap(), "[HelloWorld] Hello world");
        p.action(root, &dir, Action::Unload).unwrap();
        assert!(p.active.is_empty());
    }
}

impl Editor {
    fn plugin_action(&mut self, path: &Path, action: Action, cx: &mut Context<Self>) {
        if !matches!(action, Action::Unload) {
            if !self.drafts.is_empty() {
                self.status = "请先处理暂存属性再运行插件".into();
                cx.notify();
                return;
            }
            if !self.leave(cx) {
                return;
            }
        }
        let previous = self.ws.doc().map(|d| d.entry);
        let root = self.ws.project.root.clone();
        self.status = self
            .plugins
            .run(&root, path, action, Some(&mut self.ws))
            .unwrap_or_else(|e| format!("插件错误：{}", e.chars().take(600).collect::<String>()));
        if previous != self.ws.doc().map(|d| d.entry) {
            self.follow_active_resource(cx);
        }
        cx.notify();
    }
    pub(super) fn plugin_panel(&self, cx: &mut Context<Self>) -> Div {
        let mut panel = div()
            .child(
                button("刷新插件列表").on_click(cx.listener(|this, _, _, cx| {
                    this.refresh_plugins();
                    cx.notify();
                })),
            )
            .child(div().py_1().child("仅手动加载可信 Lua 脚本 · 当前窗口有效"));
        let mut rows = vec![];
        match &self.plugins.entries {
            Some(Ok(entries)) => {
                for entry in entries {
                    rows.push((entry.dir.clone(), entry.label.clone(), entry.main.is_some()));
                }
            }
            Some(Err(e)) => panel = panel.child(e.clone()),
            None => panel = panel.child("点击刷新查看当前工程的插件"),
        }
        for dir in self.plugins.active.keys() {
            if !rows.iter().any(|(d, _, _)| d == dir) {
                rows.push((
                    dir.clone(),
                    format!(
                        "{} · 目录已移除",
                        dir.file_name().unwrap_or_default().to_string_lossy()
                    ),
                    false,
                ));
            }
        }
        if rows.is_empty() {
            panel = panel.child("没有可显示的插件");
        }
        for (index, (path, label, ready)) in rows.into_iter().enumerate() {
            let mut row = div()
                .id(("plugin-row", index))
                .py_2()
                .flex()
                .flex_col()
                .gap_1()
                .child(label);
            let active = self.plugins.active.contains_key(&path);
            if active || ready {
                row = row.child(
                    button(if active {
                        "卸载插件"
                    } else {
                        "加载插件"
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.plugin_action(
                            &path,
                            if active { Action::Unload } else { Action::Load },
                            cx,
                        )
                    })),
                );
            }
            panel = panel.child(row);
        }
        panel.child(self.status.clone()).children(
            self.plugins
                .log
                .iter()
                .rev()
                .take(8)
                .map(|s| div().py_1().child(s.clone())),
        )
    }
    pub(super) fn plugin_menu(
        &self,
        mut popup: Stateful<Div>,
        label: &str,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let menu = match label {
            "工具" => "tool",
            "编辑" => "edit",
            "文件" => "file",
            "帮助" => "help",
            "视图" => "view",
            "资源" => "assets",
            _ => return popup,
        };
        let mut i = 0usize;
        for (dir, p) in &self.plugins.active {
            for item in p
                .items()
                .into_iter()
                .filter(|item| item.menu == menu || (menu == "assets" && item.menu == "resource"))
            {
                let path = dir.clone();
                popup = popup.child(
                    div()
                        .id(("plugin-command", i))
                        .h(px(25.))
                        .px_2()
                        .flex()
                        .items_center()
                        .cursor_pointer()
                        .overflow_hidden()
                        .hover(|s| s.bg(rgb(0x3b4b67)))
                        .child(item.text.clone())
                        .on_click(cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.docks.menu = None;
                            this.plugin_action(&path, Action::Click(item.clone()), cx);
                        })),
                );
                i += 1;
            }
        }
        popup
    }
}
