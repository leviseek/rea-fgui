//! A callback may inspect several tabs, but commits one batch to a single active draft.
use super::*;
use plugin_host::{
    mlua::{Error, FromLuaMulti, IntoLua, Lua, MultiValue, Result as LuaResult, Value},
    EditorApi,
};
use std::path::Path;

struct Checkpoint {
    index: usize,
    original: Document,
    restore: Box<dyn FnOnce(&mut Project)>,
}
pub(crate) struct Session<'a> {
    ws: &'a mut Workspace,
    original: (usize, usize),
    before: Option<Checkpoint>,
    edits: usize,
    changes: BTreeMap<(usize, String), Command>,
    urls: std::collections::HashMap<String, usize>,
    calls: usize,
    bytes: usize,
    committed: bool,
}
impl Workspace {
    pub(crate) fn plugin_session(&mut self) -> Session<'_> {
        let urls = self
            .entries
            .iter()
            .enumerate()
            .map(|(i, e)| (self.resource_url(e), i))
            .collect();
        Session {
            original: (self.active, self.tabs.len()),
            ws: self,
            before: None,
            edits: 0,
            changes: BTreeMap::new(),
            urls,
            calls: 0,
            bytes: 0,
            committed: false,
        }
    }
}
impl Drop for Session<'_> {
    fn drop(&mut self) {
        if !self.committed {
            if let Some(before) = self.before.take() {
                (before.restore)(&mut self.ws.project);
                self.ws.tabs[before.index] = before.original;
            }
            self.ws.tabs.truncate(self.original.1);
            self.ws.active = self.original.0;
        }
    }
}
fn stem(name: &str) -> &str {
    Path::new(name)
        .file_stem()
        .and_then(|n| n.to_str())
        .unwrap_or(name)
}
impl Session<'_> {
    fn checkpoint(&mut self, url: &str) -> LuaResult<()> {
        let index = self.ws.active;
        let doc = self
            .ws
            .tabs
            .get_mut(index)
            .ok_or_else(|| Error::runtime("未打开文档"))?;
        if !self.ws.buffered || self.urls.get(url) != Some(&doc.entry) || !doc.pending.is_empty() {
            return Err(Error::runtime("仅可操作无暂存属性的活动草稿"));
        }
        if self.before.is_none() {
            // Move history out of the working tab before cloning: the original stacks can be large.
            let undo = std::mem::take(&mut doc.undo);
            let redo = std::mem::take(&mut doc.redo);
            let mut original = doc.clone();
            original.undo = undo;
            original.redo = redo;
            self.before = Some(Checkpoint {
                index,
                original,
                restore: Box::new(self.ws.project.draft_checkpoint(&doc.path)),
            });
        }
        self.edits += 1;
        if self.edits > 512 {
            return Err(Error::runtime("单次插件操作超过 512 次"));
        }
        Ok(())
    }
    fn flush(&mut self) -> Result<(), String> {
        if !self.changes.is_empty() {
            self.ws.apply(
                std::mem::take(&mut self.changes).into_values().collect(),
                None,
            )?;
        }
        Ok(())
    }
    pub(crate) fn commit(mut self) -> Result<(), String> {
        self.flush()?;
        if let Some(mut before) = self.before.take() {
            let doc = &mut self.ws.tabs[before.index];
            if doc.undo.is_empty() {
                doc.redo = before.original.redo;
            } else {
                // Each individual inverse is already in undo order. Reverse only the steps.
                let commands = doc
                    .undo
                    .drain(..)
                    .rev()
                    .flat_map(|step| step.commands)
                    .collect();
                before.original.undo.push(super::HistoryStep {
                    commands,
                    selection: None,
                });
            }
            doc.undo = before.original.undo;
        }
        self.committed = true;
        Ok(())
    }
    fn edit(&mut self, lua: &Lua, op: &str, args: MultiValue) -> LuaResult<Value> {
        let (url, args) = <(String, MultiValue)>::from_lua_multi(args, lua)?;
        self.checkpoint(&url)?;
        self.flush().map_err(Error::runtime)?;
        match op {
            "insert" => {
                let (kind, x, y, index) =
                    <(String, i32, i32, Option<usize>)>::from_lua_multi(args, lua)?;
                let count = self
                    .ws
                    .doc()
                    .unwrap()
                    .elements
                    .iter()
                    .filter(|e| e.depth == 1)
                    .count();
                if index.is_some_and(|i| i > count)
                    || x.unsigned_abs() > 65536
                    || y.unsigned_abs() > 65536
                {
                    return Err(Error::runtime("插入位置或索引越界"));
                }
                let item = match kind.as_str() {
                    "text" => Insert::Text,
                    "richtext" => Insert::RichText,
                    "inputtext" => Insert::InputText,
                    "graph" => Insert::Graph,
                    "loader" => Insert::Loader,
                    "loader3D" => Insert::Loader3D,
                    "list" => Insert::List,
                    _ => Insert::Resource(
                        self.resolve(&kind)
                            .ok_or_else(|| Error::runtime("对象类型或资源 URL 无效"))?,
                    ),
                };
                self.ws.insert_at(item, [x, y], index)
            }
            "layer" => {
                let (from, to) = <(usize, usize)>::from_lua_multi(args, lua)?;
                let doc = self.ws.doc().unwrap();
                let row = doc.row(from).ok_or_else(|| Error::runtime("图层不存在"))?;
                if doc.row(to).is_none() {
                    return Err(Error::runtime("目标图层越界"));
                }
                self.ws.select_only(row);
                let mut command = self.ws.structural_op("move").map_err(Error::runtime)?;
                command.element = self
                    .ws
                    .structure_selection()
                    .map_err(Error::runtime)?
                    .remove(0)
                    .1;
                command.index = Some(to);
                self.ws.apply(vec![Command::Struct(command)], None)
            }
            "copy" => self.ws.copy_selection(),
            "paste" => self.ws.paste(),
            "delete" => self.ws.remove_selected(),
            "gear" | "gearValue" => {
                let (kind, value) = <(String, Option<String>)>::from_lua_multi(args, lua)?;
                if op == "gear" {
                    self.ws.bind_gear(&kind, value.as_deref())
                } else {
                    self.ws.save_gear(
                        &kind,
                        value.as_deref().ok_or_else(|| Error::runtime("缺少页值"))?,
                    )
                }
            }
            "control" => {
                let (action, name, arg) =
                    <(String, String, Option<String>)>::from_lua_multi(args, lua)?;
                let value = || arg.clone().ok_or_else(|| Error::runtime("缺少控制器参数"));
                match action.as_str() {
                    "create" => self.ws.change_controller("", ControlEdit::Create(name)),
                    "remove" => self.ws.change_controller(&name, ControlEdit::Remove),
                    "addPage" => self.ws.change_controller(&name, ControlEdit::Add(value()?)),
                    "renamePage" => self
                        .ws
                        .change_controller(&name, ControlEdit::PageName(value()?)),
                    "default" => self.ws.change_controller(&name, ControlEdit::Default),
                    "removePage" => self.ws.change_controller(&name, ControlEdit::RemovePage),
                    "switch" => self.ws.switch_page(&name, &value()?),
                    _ => return Err(Error::runtime("不支持的控制器操作")),
                }
            }
            _ => return Err(Error::runtime("未知结构操作")),
        }
        .map_err(Error::runtime)?;
        Ok(Value::Nil)
    }
    fn resolve(&self, url: &str) -> Option<usize> {
        if let Some(i) = self.urls.get(url) {
            return Some(*i);
        }
        let (pkg, name) = url.strip_prefix("ui://")?.split_once('/')?;
        self.ws.entries.iter().position(|e| {
            self.ws.project.packages[e.package].info.dir == pkg && stem(&e.name) == name
        })
    }
    fn opened(&self, url: &str) -> Option<&Document> {
        let entry = self.urls.get(url)?;
        self.ws.tabs.iter().find(|d| d.entry == *entry)
    }
    // Read the active page without replacing the authored XML text or the selection.
    fn effective_text<'a>(doc: &'a Document, row: usize) -> Option<&'a str> {
        let authored = doc.elements[row].attrs.get("text").map(String::as_str);
        let Some(gear) = doc.elements[row + 1..]
            .iter()
            .take_while(|el| el.depth > 1)
            .find(|el| el.depth == 2 && el.kind == "gearText")
        else {
            return authored;
        };
        Self::active_gear_value(doc, gear).or(authored)
    }
    fn active_gear_value<'a>(doc: &Document, gear: &'a ElementInfo) -> Option<&'a str> {
        let page = doc.pages.get(gear.attrs.get("controller")?)?;
        gear.attrs
            .get("pages")
            .and_then(|v| v.split(',').position(|p| p == page))
            .and_then(|i| gear.attrs.get("values")?.split('|').nth(i))
            .filter(|v| !v.is_empty())
            .or_else(|| gear.attrs.get("default").map(String::as_str))
    }
    fn direct_nodes(doc: &Document, row: usize) -> impl Iterator<Item = &ElementInfo> {
        doc.elements[row + 1..]
            .iter()
            .take_while(|n| n.depth > 1)
            .filter(|n| n.depth == 2)
    }
    fn target_row(doc: &Document, id: &str) -> Option<usize> {
        if id.is_empty() {
            return None;
        }
        let mut rows = doc
            .elements
            .iter()
            .enumerate()
            .filter(|(_, n)| n.depth == 1 && n.id == id);
        let (row, _) = rows.next()?;
        rows.next().is_none().then_some(row)
    }
    fn gear_position(doc: &Document, row: usize) -> Option<[f64; 2]> {
        let mut gears = Self::direct_nodes(doc, row).filter(|n| n.kind == "gearXY");
        let gear = gears.next()?;
        if gears.next().is_some()
            || gear
                .attrs
                .get("positionsInPercent")
                .is_some_and(|v| matches!(v.as_str(), "true" | "1"))
        {
            return None;
        }
        let raw = Self::active_gear_value(doc, gear)?;
        pair(raw).filter(|xy| xy.iter().all(|v| v.is_finite()))
    }
    // Direct sibling relations use the change in the target's right edge. Only
    // apply an unambiguous width delta; don't walk arbitrary relation chains.
    fn width_delta(&self, doc: &Document, row: usize, sides: &[&str]) -> Option<f64> {
        let mut links = Self::direct_nodes(doc, row).filter(|n| n.kind == "relation");
        let link = links.next()?;
        if links.next().is_some() || !sides.contains(&link.attrs.get("sidePair")?.as_str()) {
            return None;
        }
        let target = Self::target_row(doc, link.attrs.get("target")?)?;
        if target == row {
            return None;
        }
        // Initial inline text measurement does not move right-edge followers.
        // Button instance titles resize after the relation has been installed.
        if sides.contains(&"left-right") && doc.elements[target].kind != "component" {
            return None;
        }
        let base = pair(doc.elements[target].attrs.get("size")?)?;
        let actual = self.read_size(doc, target, false)?;
        Some(actual[0] - base[0])
    }
    // A direct bottom extension tracks the active page's group displacement.
    // Keep the authored size intact for editing, save and undo.
    fn root_dimensions(doc: &Document) -> Option<[f64; 2]> {
        let mut size = pair(&doc.root_size)?;
        if let Some(row) = doc
            .bottom_target
            .as_deref()
            .and_then(|id| Self::target_row(doc, id))
        {
            let target = &doc.elements[row];
            if target.kind == "group"
                && !target.attrs.contains_key("group")
                && !Self::direct_nodes(doc, row)
                    .any(|n| matches!(n.kind.as_str(), "gearSize" | "relation"))
            {
                if let (Some(base), Some(current)) = (
                    target.attrs.get("xy").and_then(|v| pair(v)),
                    Self::gear_position(doc, row),
                ) {
                    size[1] = (size[1] + current[1] - base[1]).max(0.);
                }
            }
        }
        Some(size)
    }
    fn read_xy(&self, doc: &Document, row: usize) -> Option<[f64; 2]> {
        let el = &doc.elements[row];
        let authored = pair(el.attrs.get("xy")?)?;
        if Self::direct_nodes(doc, row).any(|n| n.kind == "gearXY") {
            return Some(Self::gear_position(doc, row).unwrap_or(authored));
        }
        let mut xy = authored;
        if let Some(group) = el
            .attrs
            .get("group")
            .and_then(|id| Self::target_row(doc, id))
        {
            let parent = &doc.elements[group];
            if parent.kind == "group" && !parent.attrs.contains_key("group") {
                if let (Some(base), Some(current)) = (
                    parent.attrs.get("xy").and_then(|v| pair(v)),
                    Self::gear_position(doc, group),
                ) {
                    xy[0] += current[0] - base[0];
                    xy[1] += current[1] - base[1];
                }
            }
        }
        xy[0] += self
            .width_delta(doc, row, &["left-right", "right-right"])
            .unwrap_or(0.);
        Some(xy)
    }
    // Resolve only a single, direct width-width edge. Cycles, multiple constraints
    // and percentages require the full layout solver and keep the XML width.
    fn read_size(&self, doc: &Document, row: usize, follow: bool) -> Option<[f64; 2]> {
        let el = &doc.elements[row];
        let Some(raw) = el.attrs.get("size") else {
            return self.inherited_size(doc, el);
        };
        let mut size = pair(raw)?;
        let children = || Self::direct_nodes(doc, row);
        if children().any(|n| matches!(n.kind.as_str(), "gearSize" | "gearFontSize")) {
            return Some(size);
        }
        if matches!(el.kind.as_str(), "text" | "richtext") {
            let mut label = el.clone();
            if let Some(text) = Self::effective_text(doc, row) {
                label.attrs.insert("text".into(), text.to_owned());
            }
            return Some(fgui_render::label_size(&label, size).unwrap_or(size));
        }
        if el.kind == "component" {
            if let Some(button) = children().find(|n| n.kind == "Button") {
                if let Some(title) = button.attrs.get("title").filter(|t| !t.is_empty()) {
                    if !button.attrs.contains_key("titleFontSize")
                        && !children().any(|n| n.kind == "gearText")
                    {
                        if let Some(width) = self.button_width(doc, el, title) {
                            size[0] = width;
                        }
                    }
                    return Some(size);
                }
            }
        }
        if follow && matches!(el.kind.as_str(), "component" | "graph") {
            if let Some(delta) = self.width_delta(doc, row, &["width-width"]) {
                size[0] = (size[0] + delta).max(0.);
            }
        }
        Some(size)
    }
    fn button_width(&self, doc: &Document, el: &ElementInfo, title: &str) -> Option<f64> {
        let project = &self.ws.project;
        let pkg = match el.attrs.get("pkg").filter(|id| !id.is_empty()) {
            Some(id) => project.package_by_id(id)?,
            None => &project.packages[self.ws.entries[doc.entry].package],
        };
        let child = project.load_component(pkg, el.attrs.get("src")?).ok()?;
        fgui_render::button_title_width(&child, title)
    }
    // Only omitted sizes inherit. Keep explicit values (including zero) and XML intact.
    fn inherited_size(&self, doc: &Document, e: &ElementInfo) -> Option<[f64; 2]> {
        let project = &self.ws.project;
        let pkg = match e.attrs.get("pkg").filter(|id| !id.is_empty()) {
            Some(id) => project.package_by_id(id)?,
            None => &project.packages[self.ws.entries[doc.entry].package],
        };
        let res = pkg.resource_by_id(e.attrs.get("src")?)?;
        if res.kind != e.kind {
            return None;
        }
        match res.kind.as_str() {
            "component" => {
                let child = project.load_component(pkg, &res.id).ok()?;
                pair(child.doc.root.attr("size")?)
            }
            "image" => {
                if let (Some(w), Some(h)) = (res.width, res.height) {
                    if w > 0 && h > 0 {
                        return Some([w.into(), h.into()]);
                    }
                }
                let (w, h) = image::image_dimensions(pkg.resource_file(res)).ok()?;
                Some([w.into(), h.into()])
            }
            _ => None,
        }
    }
    fn object(&self, url: &str, index: usize) -> LuaResult<(&Document, usize)> {
        let doc = self
            .opened(url)
            .ok_or_else(|| Error::runtime("文档已关闭"))?;
        let row = doc.row(index).ok_or_else(|| Error::runtime("对象不存在"))?;
        Ok((doc, row))
    }
}
impl EditorApi for Session<'_> {
    fn dispatch(&mut self, lua: &Lua, op: String, args: MultiValue) -> LuaResult<Value> {
        self.calls += 1;
        if self.calls > 16000 {
            return Err(Error::runtime("插件查询次数过多"));
        }
        let ws = &*self.ws;
        let pkgs = &ws.project.packages;
        match op.as_str() {
            "layer" | "insert" | "copy" | "paste" | "delete" | "control" | "gear" | "gearValue" => {
                self.edit(lua, &op, args)
            }
            "count" => pkgs.len().into_lua(lua),
            "project" => match String::from_lua_multi(args, lua)?.as_str() {
                "opened" => true.into_lua(lua),
                "activeBranch" => ws
                    .project
                    .branch
                    .as_deref()
                    .unwrap_or_default()
                    .into_lua(lua),
                "basePath" => ws.project.root.to_string_lossy().as_ref().into_lua(lua),
                "assetsPath" => ws
                    .project
                    .root
                    .join("assets")
                    .to_string_lossy()
                    .as_ref()
                    .into_lua(lua),
                "name" => ws
                    .project
                    .root
                    .file_name()
                    .and_then(|n| n.to_str())
                    .into_lua(lua),
                _ => Ok(Value::Nil),
            },
            "pkgId" | "pkgName" => {
                let key = String::from_lua_multi(args, lua)?;
                pkgs.iter()
                    .position(|p| {
                        if op == "pkgId" {
                            p.info.id == key
                        } else {
                            p.info.dir == key
                        }
                    })
                    .into_lua(lua)
            }
            "package" => {
                let i = usize::from_lua_multi(args, lua)?;
                let info = &pkgs
                    .get(i)
                    .ok_or_else(|| Error::runtime("资源包不存在"))?
                    .info;
                let p = lua.create_table()?;
                p.set("id", info.id.as_str())?;
                p.set("name", info.dir.as_str())?;
                p.set("count", info.resources.len())?;
                p.into_lua(lua)
            }
            "byId" | "byName" | "at" => {
                let (i, key) = <(usize, String)>::from_lua_multi(args, lua)?;
                let Some(p) = pkgs.get(i) else {
                    return Ok(Value::Nil);
                };
                let r = match op.as_str() {
                    "at" => key
                        .parse::<usize>()
                        .ok()
                        .and_then(|j| p.info.resources.get(j)),
                    "byId" => p.resource_by_id(&key),
                    _ => p
                        .info
                        .resources
                        .iter()
                        .find(|r| stem(&r.name) == key || r.name == key),
                };
                r.map(|r| format!("ui://{}{}", p.info.id, r.id))
                    .into_lua(lua)
            }
            "item" | "resolve" | "find" | "open" => {
                let (url, activate) = <(String, Option<bool>)>::from_lua_multi(args, lua)?;
                let Some(index) = self.resolve(&url) else {
                    return Ok(Value::Nil);
                };
                let e = &ws.entries[index];
                let canonical = ws.resource_url(e);
                if op == "item" {
                    let p = &pkgs[e.package];
                    let r = &p.info.resources[e.resource];
                    let t = lua.create_table()?;
                    t.set("id", r.id.as_str())?;
                    t.set("pkg", p.info.id.as_str())?;
                    t.set("name", stem(&r.name))?;
                    t.set("fileName", r.name.as_str())?;
                    t.set("type", r.kind.as_str())?;
                    t.set("path", r.path.as_str())?;
                    t.set("exported", r.exported)?;
                    return t.into_lua(lua);
                }
                if op == "find" && self.opened(&canonical).is_none() {
                    return Ok(Value::Nil);
                }
                if op == "open" {
                    if !e.component {
                        return Ok(Value::Nil);
                    }
                    let previous = ws.doc().map(|_| ws.active);
                    if activate != Some(false)
                        && self.before.is_some()
                        && ws.doc().is_some_and(|d| d.entry != index)
                    {
                        return Err(Error::runtime("选择或编辑后不能切换文档"));
                    }
                    if ws.tabs.len() >= self.original.1 + 16 && self.opened(&canonical).is_none() {
                        return Err(Error::runtime("插件打开文档过多"));
                    }
                    self.ws.open(index).map_err(Error::runtime)?;
                    if let (Some(false), Some(i)) = (activate, previous) {
                        self.ws.active = i;
                    }
                }
                canonical.into_lua(lua)
            }
            "active" => ws
                .doc()
                .map(|d| ws.resource_url(&ws.entries[d.entry]))
                .into_lua(lua),
            "dirty" => (ws.any_dirty() || !self.changes.is_empty()).into_lua(lua),
            "doc" => {
                let url = String::from_lua_multi(args, lua)?;
                let doc = self
                    .opened(&url)
                    .ok_or_else(|| Error::runtime("文档不存在"))?;
                let t = lua.create_table()?;
                t.set("docURL", url)?;
                t.set("displayTitle", stem(&ws.entries[doc.entry].name))?;
                t.set("isModified", doc.dirty)?;
                let root = lua.create_table()?;
                let rows = lua.create_table()?;
                let mut count = 0;
                let mut selected = 0;
                for (row, _) in doc
                    .elements
                    .iter()
                    .enumerate()
                    .filter(|(_, e)| e.depth == 1)
                {
                    if row == doc.node {
                        t.set("primary", count)?;
                    }
                    if doc.selected(row) {
                        rows.set(selected, count)?;
                        selected += 1;
                    }
                    count += 1;
                }
                rows.set("Count", selected)?;
                t.set("rows", rows)?;
                root.set("numChildren", count)?;
                if let Some([w, h]) = Self::root_dimensions(doc) {
                    root.set("width", w)?;
                    root.set("height", h)?;
                }
                let controllers = lua.create_table()?;
                controllers.set("Count", doc.controllers.len())?;
                for (i, controller) in doc.controllers.iter().enumerate() {
                    let c = lua.create_table()?;
                    c.set("name", controller.name.as_str())?;
                    let pages = lua.create_table()?;
                    pages.set("Count", controller.choices.len())?;
                    for (j, (id, name)) in controller.choices.iter().enumerate() {
                        let page = lua.create_table()?;
                        page.set("id", id.as_str())?;
                        page.set("name", name.as_str())?;
                        pages.set(j, page)?;
                        if doc.pages.get(&controller.name) == Some(id) {
                            c.set("selectedIndex", j)?;
                            c.set("selectedPageId", id.as_str())?;
                            c.set("selectedPage", name.as_str())?;
                        }
                    }
                    c.set("pages", pages)?;
                    controllers.set(i, c)?;
                }
                root.set("controllers", controllers)?;
                t.set("content", root)?;
                t.into_lua(lua)
            }
            "childId" => {
                let (url, id) = <(String, String)>::from_lua_multi(args, lua)?;
                self.opened(&url)
                    .and_then(|d| {
                        d.elements
                            .iter()
                            .filter(|e| e.depth == 1)
                            .position(|e| e.id == id)
                    })
                    .into_lua(lua)
            }
            "child" => {
                let (url, index) = <(String, usize)>::from_lua_multi(args, lua)?;
                let (doc, row) = self.object(&url, index)?;
                let e = &doc.elements[row];
                let obj = lua.create_table()?;
                obj.set("id", e.id.as_str())?;
                obj.set("name", e.name.as_str())?;
                let text = if matches!(e.kind.as_str(), "text" | "richtext") {
                    Self::effective_text(doc, row)
                } else {
                    e.attrs.get("text").map(String::as_str)
                };
                if let Some(text) = text {
                    obj.set("text", text)?;
                }
                for k in ["font", "color", "fillColor", "lineColor", "align", "vAlign"] {
                    obj.set(k, e.attrs.get(k).map(String::as_str))?;
                }
                for k in [
                    "fontSize",
                    "alpha",
                    "rotation",
                    "lineSize",
                    "corner",
                    "cornerRadius",
                    "leading",
                    "letterSpacing",
                ] {
                    if let Some(v) = e.attrs.get(k) {
                        if let Ok(n) = v.parse::<f64>() {
                            obj.set(k, n)?;
                        } else {
                            obj.set(k, v.as_str())?;
                        }
                    }
                }
                if !e.attrs.contains_key("alpha") {
                    obj.set("alpha", 1.)?;
                }
                for k in ["bold", "italic", "underline"] {
                    obj.set(
                        k,
                        e.attrs
                            .get(k)
                            .is_some_and(|s| matches!(s.as_str(), "1" | "true")),
                    )?;
                }
                if let Some([x, y]) = self.read_xy(doc, row) {
                    obj.set("x", x)?;
                    obj.set("y", y)?;
                }
                let size = self.read_size(doc, row, true);
                if let Some([w, h]) = size {
                    obj.set("width", w)?;
                    obj.set("height", h)?;
                }
                obj.into_lua(lua)
            }
            "select" | "set" | "xy" | "size" => {
                let (url, index, rest) = <(String, usize, MultiValue)>::from_lua_multi(args, lua)?;
                self.checkpoint(&url)?;
                let (doc, row) = self.object(&url, index)?;
                if op == "select" {
                    self.ws.select_only(row);
                    return Ok(Value::Nil);
                }
                let node = &doc.elements[row];
                let (key, value) = if op == "xy" || op == "size" {
                    let (a, b) = <(f64, f64)>::from_lua_multi(rest, lua)?;
                    let v = format!("{a},{b}");
                    if pair(&v).is_none() || (op == "size" && (a <= 0. || b <= 0.)) {
                        return Err(Error::runtime("无效坐标或尺寸"));
                    }
                    (op.clone(), v)
                } else {
                    let (k, raw) = <(String, Value)>::from_lua_multi(rest, lua)?;
                    let v = match raw {
                        Value::Boolean(b) => b.to_string(),
                        Value::String(s) => s.to_str()?.to_string(),
                        Value::Number(n) if n.is_finite() => n.to_string(),
                        Value::Integer(n) => n.to_string(),
                        _ => return Err(Error::runtime("无效属性值")),
                    };
                    let text = matches!(node.kind.as_str(), "text" | "richtext" | "inputtext");
                    let supported = match k.as_str() {
                        "name" | "alpha" | "rotation" => true,
                        "font" => {
                            text && !v.trim().is_empty()
                                && (!v.starts_with("ui://")
                                    || self.resolve(&v).is_some_and(|i| {
                                        let e = &self.ws.entries[i];
                                        self.ws.project.packages[e.package].info.resources
                                            [e.resource]
                                            .kind
                                            == "font"
                                    }))
                        }
                        "fontSize" => {
                            text && v.parse::<u16>().is_ok_and(|n| (1..=512).contains(&n))
                        }
                        "text" | "align" | "vAlign" | "leading" | "letterSpacing" | "bold"
                        | "italic" | "underline" => text,
                        "color" => text || matches!(node.kind.as_str(), "image" | "loader"),
                        "lineColor" | "fillColor" | "lineSize" | "corner" | "cornerRadius" => {
                            node.kind == "graph"
                        }
                        _ => false,
                    };
                    if !supported {
                        return Err(Error::runtime(format!("不支持的属性或属性值：{k}")));
                    }
                    (k, v)
                };
                // Setting an existing value is common when applying shared styles. It can
                // also cancel an earlier, still queued change in the same callback.
                if node.attrs.get(&key) == Some(&value) {
                    self.changes.remove(&(row, key));
                    return Ok(Value::Nil);
                }
                let gear = match key.as_str() {
                    "xy" => "gearXY",
                    "size" => "gearSize",
                    "alpha" | "rotation" => "gearLook",
                    "color" | "fillColor" | "lineColor" => "gearColor",
                    "fontSize" => "gearFontSize",
                    "text" => "gearText",
                    _ => "",
                };
                if !gear.is_empty()
                    && doc.elements[row + 1..]
                        .iter()
                        .take_while(|e| e.depth > 1)
                        .any(|e| e.depth == 2 && e.kind == gear)
                {
                    return Err(Error::runtime(format!("{key} 由 {gear} 控制，请修改页值")));
                }
                let cmd = self
                    .ws
                    .property_for(row, &key, &value)
                    .map_err(Error::runtime)?;
                self.bytes += value.len();
                if self.bytes > 1024 * 1024 || self.changes.len() >= 512 {
                    return Err(Error::runtime("插件批量修改过大"));
                }
                self.changes.insert((row, key), cmd);
                Ok(Value::Nil)
            }
            _ => Err(Error::runtime("未知插件调用")),
        }
    }
}
