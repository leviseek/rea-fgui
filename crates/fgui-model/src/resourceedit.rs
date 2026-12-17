//! 资源管理：重命名 / 移动 / 删除 / 复制（文件 + package.xml）。
//!
//! 资源 id 不变时，组件里的 `src` 引用仍然有效；`fileName` 只是显示缓存。
//! 所有写入走工程锁、原子写；文件失败时尽量回滚已改的文件名。

mod transfer;
use crate::{Error, Package, Project, ProjectLock, ResourceInfo, Result};
use fgui_xml::{escape, parse, write_raw, write_raw_element, Attr, Document, Element, Node};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::Path;

#[derive(Debug, Clone, Serialize)]
pub struct ResourceEditReport {
    pub id: String,
    pub name: String,
    pub path: String,
    pub file: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct FolderReport {
    pub package: String,
    pub name: String,
    pub path: String,
    pub file: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PackageSettingsReport {
    pub package: String,
    pub id: String,
    pub dir: String,
    pub resources: usize,
    pub exported: usize,
    pub jpeg_quality: Option<i32>,
    pub compress_png: Option<bool>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RemovePackageReport {
    pub package: String,
    pub dir: String,
    pub removed: bool,
    /// 其它包中引用该包的组件数（删除前为空）。
    pub references: Vec<String>,
    /// 仍存在的分支副本目录（只提示，不随主干删除）。
    pub branch_dirs: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct FolderDeleteReport {
    pub package: String,
    pub path: String,
    pub name: String,
    /// 该文件夹下将被删除的资源（dry_run 时也会列出）。
    pub resources: Vec<ResourceEditReport>,
    /// 仍引用这些资源的组件（`包/组件.xml`）。
    pub references: Vec<String>,
    pub dry_run: bool,
    pub removed: bool,
}

/// Paste All 的一项：来源包 + 资源 id。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PasteItem {
    pub package: String,
    pub id: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PasteReport {
    pub package: String,
    pub path: String,
    pub items: Vec<ResourceEditReport>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ImageScaleReport {
    pub id: String,
    pub name: String,
    pub path: String,
    pub file: Option<String>,
    /// 写入后的缩放方式：`normal` / `9grid` / `tile`
    pub mode: String,
    /// 九宫格切片（`mode == "9grid"` 时才有）
    pub scale9: Option<[i32; 4]>,
    /// 图片像素尺寸（PNG 读 IHDR，其它格式取 package.xml 记录值）
    pub width: Option<i32>,
    pub height: Option<i32>,
}

fn normalize_path(path: &str) -> Result<String> {
    let p = path.trim();
    if p.is_empty() || p == "/" {
        return Ok("/".into());
    }
    if !p.starts_with('/') {
        return Err(Error::Invalid(format!("包内路径必须以 / 开头：{p}")));
    }
    if p.split('/').any(|s| s == "..") {
        return Err(Error::Invalid(format!("包内路径不能包含 ..：{p}")));
    }
    let mut p = p.to_string();
    if !p.ends_with('/') {
        p.push('/');
    }
    Ok(p)
}

fn validate_name(name: &str) -> Result<()> {
    let name = name.trim();
    if name.is_empty() || name.contains(['/', '\\']) || name == "." || name == ".." {
        return Err(Error::Invalid(format!("非法资源名：{name}")));
    }
    if !name.is_ascii() {
        return Err(Error::Invalid(format!(
            "FGUI 资源名必须是 ASCII：{name}（中文名请先重命名）"
        )));
    }
    Ok(())
}

mod movie;
pub use movie::MovieSettings;

fn resources_mut(doc: &mut Document) -> Option<&mut Element> {
    doc.root
        .children
        .iter_mut()
        .filter_map(|n| match n {
            Node::Elem(e) => Some(e),
            _ => None,
        })
        .find(|e| e.name == "resources")
}

fn refresh_filenames(
    node: &mut fgui_xml::Element,
    owner: &str,
    target: &str,
    id: &str,
    filename: &str,
) -> bool {
    let mut changed = false;
    if node.attr("src") == Some(id)
        && node.attr("pkg").filter(|s| !s.is_empty()).unwrap_or(owner) == target
        && node.attr("fileName").is_some_and(|s| s != filename)
    {
        node.set_attr("fileName", filename);
        changed = true;
    }
    for child in node.children_mut() {
        changed |= refresh_filenames(child, owner, target, id, filename);
    }
    changed
}

fn resource_elem<'a>(doc: &'a mut Document, key: &str) -> Option<&'a mut Element> {
    let res = resources_mut(doc)?;
    res.children.iter_mut().find_map(|n| match n {
        Node::Elem(e) if e.attr("id") == Some(key) || e.attr("name") == Some(key) => Some(e),
        _ => None,
    })
}

/// 分支资源的元数据写在 `package_branch.xml`（用分支自己的 id），主干资源仍写
/// `package.xml`。返回（登记文件, 资源在该文件里的 id）。
fn resource_registry(pkg: &Package, res: &ResourceInfo) -> (std::path::PathBuf, String) {
    if res.branch_owned {
        let file = pkg
            .branch_package_file()
            .unwrap_or_else(|| pkg.dir().join("package.xml"));
        let key = res.branch_id.clone().unwrap_or_else(|| res.id.clone());
        (file, key)
    } else {
        (pkg.dir().join("package.xml"), res.id.clone())
    }
}

fn reject_branch_view(project: &Project, action: &str) -> Result<()> {
    if project.branch.is_some() {
        return Err(Error::Invalid(format!(
            "分支视图下暂不支持{action}；请先切回主干（分支资源编辑走 Copy to Branch / 组件编辑）"
        )));
    }
    Ok(())
}

fn reject_branch_resource(res: &ResourceInfo, action: &str) -> Result<()> {
    if res.branch_owned {
        return Err(Error::Invalid(format!(
            "{} 是分支资源，暂不支持{}；请先回主干操作（分支删除/改名后续补）",
            res.name, action
        )));
    }
    Ok(())
}

fn set_attr(e: &mut Element, key: &str, value: &str) {
    if let Some(a) = e.attrs.iter_mut().find(|a| a.name == key) {
        a.value = value.to_string();
        a.raw = escape(value);
    } else {
        e.attrs.push(Attr {
            name: key.to_string(),
            raw: escape(value),
            value: value.to_string(),
        });
    }
}

fn remove_attr(e: &mut Element, key: &str) {
    e.attrs.retain(|a| a.name != key);
}

/// PNG 宽高（只读文件头的 IHDR，不解码像素）。不是 PNG 时返回 None。
fn png_pixel_size(path: &Path) -> Option<(i32, i32)> {
    let data = std::fs::read(path).ok()?;
    if data.len() < 24 || data[..8] != *b"\x89PNG\r\n\x1a\n" || &data[12..16] != b"IHDR" {
        return None;
    }
    let w = u32::from_be_bytes([data[16], data[17], data[18], data[19]]);
    let h = u32::from_be_bytes([data[20], data[21], data[22], data[23]]);
    if w == 0 || h == 0 || w > i32::MAX as u32 || h > i32::MAX as u32 {
        return None;
    }
    Some((w as i32, h as i32))
}

fn root_elem(doc: &mut Document) -> &mut Element {
    &mut doc.root
}

fn base36(mut n: u64) -> String {
    const A: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let mut s = vec![b'0'; 5];
    for slot in s.iter_mut().rev() {
        *slot = A[(n % 36) as usize];
        n /= 36;
    }
    String::from_utf8(s).unwrap_or_else(|_| "00000".into())
}

fn fnv(s: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

fn next_id(existing: &HashSet<String>, seed: &str) -> String {
    let mut n = fnv(seed);
    loop {
        let id = base36(n);
        if !existing.contains(&id) {
            return id;
        }
        n = n.wrapping_add(1);
    }
}

fn rel_file(root: &Path, path: &Path) -> Option<String> {
    path.strip_prefix(root)
        .ok()
        .map(|p| p.to_string_lossy().replace('\\', "/"))
}

fn write_pkg(doc: &Document, pkg_file: &Path) -> Result<()> {
    let text = write_raw(doc);
    parse(&text).map_err(|e| Error::Invalid(format!("写入后 package.xml 非法：{e}")))?;
    crate::write_atomic(pkg_file, text.as_bytes())
}

fn insert_resource_line(pkg_file: &Path, line: &str) -> Result<()> {
    let text = std::fs::read_to_string(pkg_file)?;
    let close = "</resources>";
    let pos = text
        .rfind(close)
        .ok_or_else(|| Error::Invalid("package.xml 缺少 </resources>".into()))?;
    let line_start = text[..pos].rfind('\n').map(|i| i + 1).unwrap_or(pos);
    let close_indent = &text[line_start..pos];
    let indent = if close_indent.trim().is_empty() {
        format!("{close_indent}  ")
    } else {
        "    ".to_string()
    };
    let nl = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut out = String::with_capacity(text.len() + line.len() + 32);
    out.push_str(&text[..line_start]);
    out.push_str(&indent);
    out.push_str(line);
    out.push_str(nl);
    out.push_str(&text[line_start..]);
    parse(&out).map_err(|e| Error::Invalid(format!("写入后 package.xml 非法：{e}")))?;
    crate::write_atomic(pkg_file, out.as_bytes())
}

/// Keep IDs of recoverable resources out of the allocation pool even after reopening.
fn reserved_ids(root: &std::path::Path, package_id: &str) -> std::collections::HashSet<String> {
    let mut reserved = std::collections::HashSet::new();
    let trash = root.join(".rea-trash");
    let Ok(entries) = std::fs::read_dir(&trash) else {
        return reserved;
    };
    if !std::fs::symlink_metadata(&trash).is_ok_and(|m| m.is_dir()) {
        return reserved;
    }
    for entry in entries.flatten() {
        if !entry.file_type().is_ok_and(|t| t.is_dir()) {
            continue;
        }
        let record = entry.path();
        let path = record.join("package.xml.before");
        let location = record.join("source.txt");
        if ![&path, &location]
            .iter()
            .all(|p| std::fs::symlink_metadata(p).is_ok_and(|m| m.is_file()))
        {
            continue;
        }
        let (Ok(before), Ok(source)) = (
            std::fs::read_to_string(path),
            std::fs::read_to_string(location),
        ) else {
            continue;
        };
        let Ok(mut old) = parse(&before) else {
            continue;
        };
        if old.root.attr("id") != Some(package_id) {
            continue;
        }
        let Some((_, relative)) = source.split_once('/') else {
            continue;
        };
        if let Some(items) = resources_mut(&mut old) {
            for el in items.elems() {
                let name = el.attr("name").unwrap_or("");
                let path = el.attr("path").unwrap_or("/").trim_start_matches('/');
                if format!("{path}{name}") == relative {
                    if let Some(id) = el.attr("id") {
                        reserved.insert(id.to_owned());
                    }
                }
            }
        }
    }
    reserved
}

impl Project {
    /// Update path hints without changing persistent IDs or URL references.
    /// Open components are excluded so their undo snapshots stay valid.
    pub fn relocate_with_refs(
        &self,
        package: &str,
        key: &str,
        new_name: &str,
        new_dir: &str,
        open: &[(String, String)],
    ) -> Result<ResourceEditReport> {
        use crate::atomic::BatchWrite;
        validate_name(new_name)?;
        let path = normalize_path(new_dir)?;
        if self.branch.is_some() || new_dir.contains(['\\', ':']) || new_dir.starts_with("//") {
            return Err(Error::Invalid("仅支持主干包内路径".into()));
        }
        let pkg = self.package(package)?;
        let res = pkg
            .resource_by_id(key)
            .ok_or_else(|| Error::NotFound(key.into()))?;
        let _lock = ProjectLock::acquire(&self.root)?;
        let old = pkg.resource_file(res);
        let folder = pkg.dir().join(path.trim_start_matches('/'));
        let dest = folder.join(new_name);
        if old == dest {
            return Err(Error::Invalid("路径未变化".into()));
        }
        if !old.is_file()
            || dest.try_exists()?
            || pkg
                .info
                .resources
                .iter()
                .any(|r| r.path == path && r.name == new_name)
        {
            return Err(Error::Invalid("源文件不存在或目标已存在".into()));
        }
        let base = pkg.dir().canonicalize()?;
        if !base.starts_with(self.root.join("assets").canonicalize()?)
            || Path::new(new_name).extension() != Path::new(&res.name).extension()
            || open.iter().any(|(p, c)| p == &pkg.info.id && c == key)
        {
            return Err(Error::Invalid(
                "请核对包路径、资源扩展名并关闭目标文档".into(),
            ));
        }
        if !old.canonicalize()?.starts_with(&base)
            || !folder
                .ancestors()
                .find(|p| p.exists())
                .ok_or_else(|| Error::Invalid("目录不存在".into()))?
                .canonicalize()?
                .starts_with(&base)
        {
            return Err(Error::Invalid("目录越出资源包".into()));
        }
        let registry = pkg.dir().join("package.xml");
        let text = std::fs::read_to_string(&registry)?;
        let mut xml = parse(&text)?;
        let el = resource_elem(&mut xml, key).ok_or_else(|| Error::NotFound(key.into()))?;
        if el.attr("id") != Some(key)
            || el.attr("name") != Some(&res.name)
            || el.attr("path").unwrap_or("/") != res.path
        {
            return Err(Error::Invalid("登记信息已变化，请刷新".into()));
        }
        if new_name != res.name {
            el.set_attr("name", new_name);
        }
        if path != res.path {
            el.set_attr("path", &path);
        }
        let mut files = vec![(
            registry,
            text.into_bytes(),
            fgui_xml::write_raw(&xml).into_bytes(),
        )];
        let filename = format!("{}{new_name}", path.trim_start_matches('/'));
        for owner in &self.packages {
            for comp in owner
                .info
                .resources
                .iter()
                .filter(|r| r.kind == "component")
            {
                let file = owner.resource_file(comp);
                if !file
                    .canonicalize()?
                    .starts_with(owner.dir().canonicalize()?)
                    || std::fs::symlink_metadata(&file)?.file_type().is_symlink()
                {
                    return Err(Error::Invalid("引用文档路径不在包内或是符号链接".into()));
                }
                let original = std::fs::read_to_string(&file)?;
                let mut xml = parse(&original)?;
                if !refresh_filenames(&mut xml.root, &owner.info.id, &pkg.info.id, key, &filename) {
                    continue;
                }
                if file == old
                    || open
                        .iter()
                        .any(|(p, c)| p == &owner.info.id && c == &comp.id)
                {
                    return Err(Error::Invalid(format!("请先关闭引用文档 {}", comp.name)));
                }
                files.push((
                    file,
                    original.into_bytes(),
                    fgui_xml::write_raw(&xml).into_bytes(),
                ));
            }
        }
        for (file, before, _) in &files {
            if std::fs::read(file)? != *before {
                return Err(Error::Invalid(format!("{} 已被外部修改", file.display())));
            }
        }
        let batch = BatchWrite::new(files);
        std::fs::create_dir_all(&folder)?;
        // Reserve the destination without ever replacing a file created during the scan.
        if std::fs::symlink_metadata(&old)?.file_type().is_symlink() {
            return Err(Error::Invalid("不支持移动符号链接".into()));
        }
        std::fs::hard_link(&old, &dest)?;
        if let Err(e) = batch.commit() {
            std::fs::remove_file(&dest)?;
            return Err(e);
        }
        if let Err(e) = std::fs::remove_file(&old) {
            batch.rollback()?;
            std::fs::remove_file(&dest)?;
            return Err(e.into());
        }
        Ok(ResourceEditReport {
            id: key.into(),
            name: new_name.into(),
            path,
            file: rel_file(&self.root, &dest),
        })
    }
    pub fn rename_resource(
        &self,
        package: &str,
        key: &str,
        new_name: &str,
    ) -> Result<ResourceEditReport> {
        validate_name(new_name)?;
        let pkg = self.package(package)?;
        let res = pkg
            .resource_by_id(key)
            .or_else(|| pkg.resource_by_name(key))
            .ok_or_else(|| Error::NotFound(format!("资源 {key}")))?;
        reject_branch_resource(res, "重命名")?;
        if pkg
            .info
            .resources
            .iter()
            .any(|r| r.id != res.id && r.path == res.path && r.name == new_name)
        {
            return Err(Error::Invalid(format!(
                "资源已存在：{}{new_name}",
                res.path
            )));
        }
        let _lock = ProjectLock::acquire(&self.root)?;
        let pkg_dir = pkg.dir().to_path_buf();
        let pkg_file = pkg_dir.join("package.xml");
        let old_path = pkg.resource_file(res);
        let new_path = old_path.with_file_name(new_name);
        if new_path.exists() && new_path != old_path {
            return Err(Error::Invalid(format!(
                "目标文件已存在：{}",
                new_path.display()
            )));
        }
        let mut moved = false;
        if old_path.is_file() && old_path != new_path {
            std::fs::rename(&old_path, &new_path)?;
            moved = true;
        }
        let text = std::fs::read_to_string(&pkg_file)?;
        let mut doc = parse(&text)?;
        if let Some(el) = resource_elem(&mut doc, &res.id) {
            set_attr(el, "name", new_name);
        }
        if let Err(e) = write_pkg(&doc, &pkg_file) {
            if moved {
                let _ = std::fs::rename(&new_path, &old_path);
            }
            return Err(e);
        }
        Ok(ResourceEditReport {
            id: res.id.clone(),
            name: new_name.to_string(),
            path: res.path.clone(),
            file: rel_file(&self.root, &new_path),
        })
    }

    pub fn move_resource(
        &self,
        package: &str,
        key: &str,
        new_path: &str,
    ) -> Result<ResourceEditReport> {
        let path = normalize_path(new_path)?;
        let pkg = self.package(package)?;
        let res = pkg
            .resource_by_id(key)
            .or_else(|| pkg.resource_by_name(key))
            .ok_or_else(|| Error::NotFound(format!("资源 {key}")))?;
        reject_branch_resource(res, "移动")?;
        if pkg
            .info
            .resources
            .iter()
            .any(|r| r.id != res.id && r.path == path && r.name == res.name)
        {
            return Err(Error::Invalid(format!("资源已存在：{path}{}", res.name)));
        }
        let _lock = ProjectLock::acquire(&self.root)?;
        let pkg_dir = pkg.dir().to_path_buf();
        let pkg_file = pkg_dir.join("package.xml");
        let old_path = pkg.resource_file(res);
        let new_path = pkg_dir.join(path.trim_start_matches('/')).join(&res.name);
        let text = std::fs::read_to_string(&pkg_file)?;
        let mut doc = parse(&text)?;
        let el = resource_elem(&mut doc, &res.id)
            .ok_or_else(|| Error::Invalid("资源登记已改变，请刷新工程".into()))?;
        set_attr(el, "path", &path);
        let moved = old_path.is_file() && old_path != new_path;
        if moved {
            if new_path.try_exists()? {
                return Err(Error::Invalid(format!(
                    "目标文件已存在：{}",
                    new_path.display()
                )));
            }
            if let Some(parent) = new_path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::rename(&old_path, &new_path)?;
        }
        if let Err(e) = write_pkg(&doc, &pkg_file) {
            if moved {
                std::fs::rename(&new_path, &old_path)?;
            }
            return Err(e);
        }
        Ok(ResourceEditReport {
            id: res.id.clone(),
            name: res.name.clone(),
            path,
            file: rel_file(&self.root, &new_path),
        })
    }

    pub fn delete_resource(&self, package: &str, key: &str) -> Result<ResourceEditReport> {
        let pkg = self.package(package)?;
        let res = pkg
            .resource_by_id(key)
            .or_else(|| pkg.resource_by_name(key))
            .ok_or_else(|| Error::NotFound(format!("资源 {key}")))?;
        reject_branch_resource(res, "删除")?;
        let _lock = ProjectLock::acquire(&self.root)?;
        let pkg_dir = pkg.dir().to_path_buf();
        let pkg_file = pkg_dir.join("package.xml");
        let text = std::fs::read_to_string(&pkg_file)?;
        let mut doc = parse(&text)?;
        if let Some(resources) = resources_mut(&mut doc) {
            let mut remove_at = None;
            for (i, n) in resources.children.iter().enumerate() {
                if let Node::Elem(e) = n {
                    if e.attr("id") == Some(&res.id) {
                        remove_at = Some(i);
                        break;
                    }
                }
            }
            if let Some(i) = remove_at {
                if matches!(resources.children.get(i.wrapping_sub(1)), Some(Node::Text(t)) if t.trim().is_empty())
                {
                    resources.children.remove(i - 1);
                    resources.children.remove(i - 1);
                } else {
                    resources.children.remove(i);
                }
            }
        }
        write_pkg(&doc, &pkg_file)?;
        let path = pkg.resource_file(res);
        if path.is_file() {
            std::fs::remove_file(&path)?;
        }
        Ok(ResourceEditReport {
            id: res.id.clone(),
            name: res.name.clone(),
            path: res.path.clone(),
            file: res.file.clone(),
        })
    }

    /// 新建一个包内文件夹。FGUI 的文件夹由磁盘目录表达（package.xml 不登记空目录），
    /// 因此这里只建目录；资源树刷新后即可看到空文件夹。
    pub fn create_folder(&self, package: &str, path: &str, name: &str) -> Result<FolderReport> {
        reject_branch_view(self, "新建文件夹")?;
        validate_name(name)?;
        let path = normalize_path(path)?;
        let pkg = self.package(package)?;
        let _lock = ProjectLock::acquire(&self.root)?;
        let pkg_dir = pkg.dir().to_path_buf();
        let target = pkg_dir.join(path.trim_start_matches('/')).join(name);
        if target.exists() {
            return Err(Error::Invalid(format!("文件夹已存在：{path}{name}")));
        }
        std::fs::create_dir_all(&target)?;
        Ok(FolderReport {
            package: pkg.info.dir.clone(),
            name: name.to_string(),
            path,
            file: rel_file(&self.root, &target).unwrap_or_default(),
        })
    }

    /// Validate the full selection under one project lock, then replace one manifest.
    pub fn set_export_flags(&self, package: &str, ids: &[&str], exported: bool) -> Result<()> {
        reject_branch_view(self, "批量设置导出标记")?;
        let pkg = self.package(package)?;
        let _lock = ProjectLock::acquire(&self.root)?;
        let file = pkg.dir().join("package.xml");
        let text = std::fs::read_to_string(&file)?;
        let mut doc = parse(&text)?;
        let mut seen = HashSet::new();
        let mut changed = false;
        for &id in ids {
            if !seen.insert(id) {
                continue;
            }
            let res = pkg
                .resource_by_id(id)
                .ok_or_else(|| Error::NotFound(format!("资源 {id}")))?;
            if res.branch_owned || !pkg.resource_file(res).is_file() {
                return Err(Error::Invalid(format!("资源不可用：{}", res.name)));
            }
            let el = resource_elem(&mut doc, id)
                .ok_or_else(|| Error::Invalid("资源登记已变更".into()))?;
            if el.attr("name") != Some(res.name.as_str())
                || (el.attr("exported") == Some("true")) != res.exported
            {
                return Err(Error::Invalid("资源登记已变更，请刷新".into()));
            }
            if res.exported == exported {
                continue;
            }
            if exported {
                set_attr(el, "exported", "true");
            } else {
                remove_attr(el, "exported");
            }
            changed = true;
        }
        if changed {
            write_pkg(&doc, &file)?;
        }
        Ok(())
    }
    /// Validate the entire selection against one main-package registry before publishing once.
    pub fn set_image_grids(
        &self,
        package: &str,
        changes: &[(&str, [i32; 4], [i32; 2])],
    ) -> Result<()> {
        if self.branch.is_some() || changes.is_empty() {
            return Err(Error::Invalid("请选择主干同一包内的图片".into()));
        }
        let pkg = self.package(package)?;
        let _lock = ProjectLock::acquire(&self.root)?;
        let file = pkg.dir().join("package.xml");
        let text = std::fs::read_to_string(&file)?;
        let mut doc = parse(&text)?;
        let mut seen = std::collections::BTreeSet::new();
        for &(id, [x, y, w, h], [iw, ih]) in changes {
            let res = pkg
                .resource_by_id(id)
                .ok_or_else(|| Error::NotFound(id.into()))?;
            let (registry, key) = resource_registry(pkg, res);
            if res.kind != "image"
                || res.branch_owned
                || registry != file
                || key != id
                || !seen.insert(id)
            {
                return Err(Error::Invalid(format!("无效或重复的图片 {id}")));
            }
            let el = resource_elem(&mut doc, id).ok_or_else(|| Error::NotFound(id.into()))?;
            let old = el.attr("scale9grid").and_then(|v| {
                v.split(',')
                    .map(|s| s.trim().parse::<i32>().ok())
                    .collect::<Option<Vec<_>>>()
            });
            if el.attr("id") != Some(id)
                || el.attr("name") != Some(res.name.as_str())
                || el.attr("path").unwrap_or("/") != res.path
                || el.attr("scale") != res.scale.as_deref()
                || old.as_deref() != res.scale9.as_ref().map(|g| g.as_slice())
            {
                return Err(Error::Invalid(format!("图片配置已变化：{}", res.name)));
            }
            let path = pkg.resource_file(res);
            if !path.is_file() || png_pixel_size(&path).is_some_and(|size| size != (iw, ih)) {
                return Err(Error::Invalid(format!("图片尺寸已变化：{}", res.name)));
            }
            if x < 0
                || y < 0
                || w <= 0
                || h <= 0
                || x.checked_add(w).is_none_or(|v| v > iw)
                || y.checked_add(h).is_none_or(|v| v > ih)
            {
                return Err(Error::Invalid(format!("九宫格越界：{}", res.name)));
            }
            set_attr(el, "scale", "9grid");
            set_attr(el, "scale9grid", &format!("{x},{y},{w},{h}"));
        }
        write_pkg(&doc, &file)
    }
    /// 设置/清除资源的 exported 属性（package.xml 其余字节保持不变）。
    pub fn set_resource_exported(
        &self,
        package: &str,
        key: &str,
        exported: bool,
    ) -> Result<ResourceEditReport> {
        let pkg = self.package(package)?;
        let res = pkg
            .resource_by_id(key)
            .or_else(|| pkg.resource_by_name(key))
            .ok_or_else(|| Error::NotFound(format!("资源 {key}")))?;
        let _lock = ProjectLock::acquire(&self.root)?;
        let (pkg_file, registry_id) = resource_registry(pkg, res);
        let text = std::fs::read_to_string(&pkg_file)?;
        let mut doc = parse(&text)?;
        if let Some(el) = resource_elem(&mut doc, &registry_id) {
            if exported {
                set_attr(el, "exported", "true");
            } else {
                remove_attr(el, "exported");
            }
        }
        write_pkg(&doc, &pkg_file)?;
        Ok(ResourceEditReport {
            id: res.id.clone(),
            name: res.name.clone(),
            path: res.path.clone(),
            file: res.file.clone(),
        })
    }

    /// 图片资源的缩放设置（官方「图片编辑」对话框写的就是这两个属性）：
    /// `normal` 删掉 `scale`/`scale9grid`；`tile` 写 `scale="tile"`；
    /// `9grid` 写 `scale="9grid"` + `scale9grid="x,y,w,h"`。
    ///
    /// 九宫格必须落在图片像素范围内；PNG 读 IHDR 得到真实尺寸，其它格式退回
    /// `package.xml` 记录的 `width`/`height`，两者都没有时不做范围校验。
    pub fn set_image_scale(
        &self,
        package: &str,
        key: &str,
        mode: &str,
        grid: Option<[i32; 4]>,
    ) -> Result<ImageScaleReport> {
        let pkg = self.package(package)?;
        let res = pkg
            .resource_by_id(key)
            .or_else(|| pkg.resource_by_name(key))
            .ok_or_else(|| Error::NotFound(format!("资源 {key}")))?;
        if res.kind != "image" {
            return Err(Error::Invalid(format!(
                "{} 不是图片资源（{}），没有九宫格设置",
                res.name, res.kind
            )));
        }
        let mode = mode.trim().to_ascii_lowercase();
        let mode = match mode.as_str() {
            "" | "normal" => "normal",
            "9grid" | "grid" => "9grid",
            "tile" => "tile",
            other => {
                return Err(Error::Invalid(format!(
                    "未知的缩放方式：{other}（可用 normal / 9grid / tile）"
                )))
            }
        };
        let file = pkg.resource_file(res);
        let size = png_pixel_size(&file).or(match (res.width, res.height) {
            (Some(w), Some(h)) if w > 0 && h > 0 => Some((w, h)),
            _ => None,
        });
        if mode == "9grid" {
            let Some([x, y, w, h]) = grid else {
                return Err(Error::Invalid(
                    "九宫格需要 4 个值 x,y,w,h（中心区左上角 + 宽高）".into(),
                ));
            };
            if w <= 0 || h <= 0 {
                return Err(Error::Invalid(format!("九宫格宽高必须为正：{w},{h}")));
            }
            if x < 0 || y < 0 {
                return Err(Error::Invalid(format!("九宫格坐标不能为负：{x},{y}")));
            }
            if let Some((iw, ih)) = size {
                if x + w > iw || y + h > ih {
                    return Err(Error::Invalid(format!(
                        "九宫格 {x},{y},{w},{h} 超出图片 {iw}x{ih}"
                    )));
                }
            }
        }
        let _lock = ProjectLock::acquire(&self.root)?;
        let (pkg_file, registry_id) = resource_registry(pkg, res);
        let text = std::fs::read_to_string(&pkg_file)?;
        let mut doc = parse(&text)?;
        if let Some(el) = resource_elem(&mut doc, &registry_id) {
            match mode {
                "9grid" => {
                    let [x, y, w, h] = grid.unwrap_or([0; 4]);
                    set_attr(el, "scale", "9grid");
                    set_attr(el, "scale9grid", &format!("{x},{y},{w},{h}"));
                }
                "tile" => {
                    set_attr(el, "scale", "tile");
                    remove_attr(el, "scale9grid");
                }
                _ => {
                    remove_attr(el, "scale");
                    remove_attr(el, "scale9grid");
                }
            }
        }
        write_pkg(&doc, &pkg_file)?;
        Ok(ImageScaleReport {
            id: res.id.clone(),
            name: res.name.clone(),
            path: res.path.clone(),
            file: res.file.clone(),
            mode: mode.to_string(),
            scale9: if mode == "9grid" { grid } else { None },
            width: size.map(|s| s.0),
            height: size.map(|s| s.1),
        })
    }

    /// 用外部文件替换资源的实体文件，保留 id/name/path 与 package.xml 条目。
    /// 组件会先解析新 XML，解析失败时恢复旧文件；扩展名必须与资源名一致。
    pub fn replace_resource(
        &self,
        package: &str,
        key: &str,
        source: &Path,
    ) -> Result<ResourceEditReport> {
        let pkg = self.package(package)?;
        let res = pkg
            .resource_by_id(key)
            .or_else(|| pkg.resource_by_name(key))
            .ok_or_else(|| Error::NotFound(format!("资源 {key}")))?;
        if !source.is_file() {
            return Err(Error::Invalid(format!(
                "替换源文件不存在：{}",
                source.display()
            )));
        }
        let ext = |p: &Path| {
            p.extension()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_ascii_lowercase()
        };
        let src_ext = ext(source);
        let res_ext = ext(Path::new(&res.name));
        if !res_ext.is_empty() && src_ext != res_ext {
            return Err(Error::Invalid(format!(
                "替换文件扩展名不一致：{} 需要 .{res_ext}，实际 .{src_ext}",
                res.name
            )));
        }
        let _lock = ProjectLock::acquire(&self.root)?;
        let target = pkg.resource_file(res);
        if target == source {
            return Err(Error::Invalid("替换源与目标文件相同".into()));
        }
        let old = if target.is_file() {
            Some(std::fs::read(&target)?)
        } else {
            None
        };
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::copy(source, &target)?;
        if res.kind == "component" {
            let check = std::fs::read_to_string(&target)?;
            let parsed = parse(&check);
            let ok = parsed.map(|d| d.root.name == "component").unwrap_or(false);
            if !ok {
                match old {
                    Some(bytes) => crate::write_atomic(&target, &bytes)?,
                    None => {
                        let _ = std::fs::remove_file(&target);
                    }
                }
                return Err(Error::Invalid(format!(
                    "替换后的 {} 不是合法 FGUI 组件 XML；已恢复原文件",
                    res.name
                )));
            }
        }
        Ok(ResourceEditReport {
            id: res.id.clone(),
            name: res.name.clone(),
            path: res.path.clone(),
            file: rel_file(&self.root, &target),
        })
    }

    /// 读取包级设置（package.xml 根节点属性）。
    pub fn package_settings(&self, package: &str) -> Result<PackageSettingsReport> {
        let pkg = self.package(package)?;
        let text = std::fs::read_to_string(pkg.dir().join("package.xml"))?;
        let doc = parse(&text)?;
        let jpeg_quality = doc
            .root
            .attr("jpegQuality")
            .and_then(|v| v.trim().parse::<i32>().ok());
        let compress_png = doc
            .root
            .attr("compressPNG")
            .map(|v| v.eq_ignore_ascii_case("true"));
        Ok(PackageSettingsReport {
            package: pkg.info.dir.clone(),
            id: pkg.info.id.clone(),
            dir: pkg.dir().display().to_string(),
            resources: pkg.info.resources.len(),
            exported: pkg.info.resources.iter().filter(|r| r.exported).count(),
            jpeg_quality,
            compress_png,
        })
    }

    /// 写回包级设置。`jpegQuality` 为 None 时删除；`compressPNG` 为 None 时删除。
    pub fn set_package_settings(
        &self,
        package: &str,
        jpeg_quality: Option<i32>,
        compress_png: Option<bool>,
    ) -> Result<PackageSettingsReport> {
        if let Some(v) = jpeg_quality {
            if !(0..=100).contains(&v) {
                return Err(Error::Invalid(format!("JPEG 质量必须在 0..100：{v}")));
            }
        }
        let pkg = self.package(package)?;
        let _lock = ProjectLock::acquire(&self.root)?;
        let pkg_file = pkg.dir().join("package.xml");
        let text = std::fs::read_to_string(&pkg_file)?;
        let mut doc = parse(&text)?;
        match jpeg_quality {
            Some(v) => set_attr(root_elem(&mut doc), "jpegQuality", &v.to_string()),
            None => remove_attr(root_elem(&mut doc), "jpegQuality"),
        }
        match compress_png {
            Some(v) => set_attr(
                root_elem(&mut doc),
                "compressPNG",
                if v { "true" } else { "false" },
            ),
            None => remove_attr(root_elem(&mut doc), "compressPNG"),
        }
        write_pkg(&doc, &pkg_file)?;
        self.package_settings(package)
    }

    /// 删除一个包（目录整体移除）。默认先检查跨包引用；有引用时拒绝删除。
    /// `dry_run` 只返回引用/分支副本信息，不落盘。
    pub fn remove_package(&self, package: &str, dry_run: bool) -> Result<RemovePackageReport> {
        reject_branch_view(self, "删除包")?;
        let pkg = self.package(package)?;
        let id = pkg.info.id.clone();
        let dir = pkg.info.dir.clone();
        let mut references = Vec::new();
        let mentions = [
            format!("ui://{id}"),
            format!("ui://{dir}/"),
            format!("pkg=\"{id}\""),
        ];
        for (owner, component, path) in self.component_files() {
            if owner.info.dir == dir {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            if mentions.iter().any(|needle| text.contains(needle)) {
                references.push(format!("{}/{}", owner.info.dir, component));
            }
        }
        references.sort();
        references.dedup();
        let mut branches = Vec::new();
        for entry in std::fs::read_dir(&self.root)?.flatten() {
            let name = entry.file_name();
            let Some(name) = name.to_str() else { continue };
            if !name.starts_with("assets_") || !entry.file_type()?.is_dir() {
                continue;
            }
            let branch_dir = entry.path().join(&dir);
            if branch_dir.is_dir() {
                if let Some(rel) = rel_file(&self.root, &branch_dir) {
                    branches.push(rel);
                }
            }
        }
        branches.sort();
        if !references.is_empty() {
            return Err(Error::Invalid(format!(
                "包 {dir} 仍被 {} 个组件引用，先解除引用再删除：{}",
                references.len(),
                references
                    .iter()
                    .take(5)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(", ")
            )));
        }
        if !dry_run {
            let _lock = ProjectLock::acquire(&self.root)?;
            std::fs::remove_dir_all(pkg.dir())?;
        }
        Ok(RemovePackageReport {
            package: dir,
            dir: pkg.dir().display().to_string(),
            removed: !dry_run,
            references,
            branch_dirs: branches,
        })
    }

    pub fn copy_resource(
        &self,
        package: &str,
        key: &str,
        new_name: Option<&str>,
    ) -> Result<ResourceEditReport> {
        let pkg = self.package(package)?;
        let res = pkg
            .resource_by_id(key)
            .or_else(|| pkg.resource_by_name(key))
            .ok_or_else(|| Error::NotFound(format!("资源 {key}")))?;
        reject_branch_resource(res, "复制")?;
        let name = if let Some(n) = new_name.filter(|s| !s.trim().is_empty()) {
            n.trim().to_string()
        } else {
            let (stem, ext) = res
                .name
                .rsplit_once('.')
                .map(|(s, e)| (s.to_string(), format!(".{e}")))
                .unwrap_or((res.name.clone(), String::new()));
            format!("{stem}_copy{ext}")
        };
        validate_name(&name)?;
        if pkg
            .info
            .resources
            .iter()
            .any(|r| r.path == res.path && r.name == name)
        {
            return Err(Error::Invalid(format!("资源已存在：{}{name}", res.path)));
        }
        let _lock = ProjectLock::acquire(&self.root)?;
        let pkg_dir = pkg.dir().to_path_buf();
        let pkg_file = pkg_dir.join("package.xml");
        let src = pkg.resource_file(res);
        let dst = pkg_dir.join(res.path.trim_start_matches('/')).join(&name);
        let mut existing = reserved_ids(&self.root, &pkg.info.id);
        existing.extend(pkg.info.resources.iter().map(|r| r.id.clone()));
        let id = next_id(&existing, &format!("{package}:copy:{}", res.id));
        if dst.try_exists()?
            || !src.is_file()
            || !src.canonicalize()?.starts_with(pkg_dir.canonicalize()?)
            || !dst
                .parent()
                .ok_or_else(|| Error::Invalid("无效路径".into()))?
                .canonicalize()?
                .starts_with(pkg_dir.canonicalize()?)
        {
            return Err(Error::Invalid("复制源或目标无效，禁止覆盖已有文件".into()));
        }
        let text = std::fs::read_to_string(&pkg_file)?;
        let mut doc = parse(&text)?;
        let mut line = None;
        if let Some(el) = resource_elem(&mut doc, &res.id) {
            let mut clone = el.clone();
            set_attr(&mut clone, "id", &id);
            set_attr(&mut clone, "name", &name);
            line = Some(write_raw_element(&clone));
        }
        let Some(line) = line else {
            return Err(Error::NotFound(format!("资源 {} 的 XML 节点", res.id)));
        };
        let mut input = std::fs::File::open(&src)?;
        let mut output = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&dst)?;
        if let Err(e) = std::io::copy(&mut input, &mut output).and_then(|_| output.sync_all()) {
            drop(output);
            std::fs::remove_file(&dst)?;
            return Err(e.into());
        }
        drop(output);
        if let Err(e) = insert_resource_line(&pkg_file, &line) {
            if dst.is_file() {
                let _ = std::fs::remove_file(&dst);
            }
            return Err(e);
        }
        Ok(ResourceEditReport {
            id,
            name,
            path: res.path.clone(),
            file: rel_file(&self.root, &dst),
        })
    }

    /// 文件夹重命名：移动磁盘目录，并把 package.xml 里该目录下所有资源的 `path`
    /// 前缀一起改写。资源 id 不变，所以组件里的 `src` 引用不受影响。
    pub fn rename_folder(&self, package: &str, path: &str, new_name: &str) -> Result<FolderReport> {
        reject_branch_view(self, "重命名文件夹")?;
        validate_name(new_name)?;
        let path = normalize_path(path)?;
        let new_prefix = folder_rename_prefix(&path, new_name)?;
        let pkg = self.package(package)?;
        let pkg_dir = pkg.dir().to_path_buf();
        let old_dir = pkg_dir.join(path.trim_start_matches('/'));
        if !old_dir.is_dir() {
            return Err(Error::NotFound(format!("文件夹 {path}")));
        }
        let new_dir = pkg_dir.join(new_prefix.trim_start_matches('/'));
        if new_dir == old_dir {
            return Ok(FolderReport {
                package: pkg.info.dir.clone(),
                name: new_name.to_string(),
                path: new_prefix,
                file: rel_file(&self.root, &old_dir).unwrap_or_default(),
            });
        }
        if new_dir.exists() {
            return Err(Error::Invalid(format!("文件夹已存在：{new_prefix}")));
        }
        let _lock = ProjectLock::acquire(&self.root)?;
        let pkg_file = pkg_dir.join("package.xml");
        let text = std::fs::read_to_string(&pkg_file)?;
        let mut doc = parse(&text)?;
        if let Some(resources) = resources_mut(&mut doc) {
            for node in resources.children.iter_mut() {
                let Node::Elem(el) = node else { continue };
                let Some(cur) = el.attr("path").map(str::to_string) else {
                    continue;
                };
                if cur.starts_with(&path) {
                    let rest = cur[path.len()..].to_string();
                    set_attr(el, "path", &format!("{new_prefix}{rest}"));
                }
            }
        }
        let out = write_raw(&doc);
        parse(&out).map_err(|e| Error::Invalid(format!("写入后 package.xml 非法：{e}")))?;
        if let Some(parent) = new_dir.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::rename(&old_dir, &new_dir)?;
        if let Err(e) = crate::write_atomic(&pkg_file, out.as_bytes()) {
            let _ = std::fs::rename(&new_dir, &old_dir);
            return Err(e);
        }
        Ok(FolderReport {
            package: pkg.info.dir.clone(),
            name: new_name.to_string(),
            path: new_prefix.clone(),
            file: rel_file(&self.root, &new_dir).unwrap_or_default(),
        })
    }

    /// 删除文件夹（连同其下所有资源）。有组件引用这些资源时拒绝删除，除非 `force`。
    /// `dry_run` 只列出将被删除的资源与引用它的组件，不落盘。
    pub fn delete_folder(
        &self,
        package: &str,
        path: &str,
        dry_run: bool,
        force: bool,
    ) -> Result<FolderDeleteReport> {
        let path = normalize_path(path)?;
        if path == "/" {
            return Err(Error::Invalid("不能删除包根目录".into()));
        }
        let folder_name = path
            .split('/')
            .rfind(|s| !s.is_empty())
            .unwrap_or("")
            .to_string();
        let pkg = self.package(package)?;
        let pkg_dir = pkg.dir().to_path_buf();
        let target = pkg_dir.join(path.trim_start_matches('/'));
        let under: Vec<ResourceInfo> = pkg
            .info
            .resources
            .iter()
            .filter(|r| r.path.starts_with(&path))
            .cloned()
            .collect();
        if !target.is_dir() && under.is_empty() {
            return Err(Error::NotFound(format!("文件夹 {path}")));
        }
        let references = self.resource_references(pkg, &under);
        let listed: Vec<ResourceEditReport> = under
            .iter()
            .map(|r| ResourceEditReport {
                id: r.id.clone(),
                name: r.name.clone(),
                path: r.path.clone(),
                file: r.file.clone(),
            })
            .collect();
        if !references.is_empty() && !dry_run && !force {
            return Err(Error::Invalid(format!(
                "文件夹 {} 下 {} 个资源仍被 {} 个组件引用，先解除引用再删除：{}",
                path,
                under.len(),
                references.len(),
                references
                    .iter()
                    .take(5)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(", ")
            )));
        }
        if dry_run {
            return Ok(FolderDeleteReport {
                package: pkg.info.dir.clone(),
                path,
                name: folder_name,
                resources: listed,
                references,
                dry_run: true,
                removed: false,
            });
        }
        let _lock = ProjectLock::acquire(&self.root)?;
        let pkg_file = pkg_dir.join("package.xml");
        let text = std::fs::read_to_string(&pkg_file)?;
        let mut doc = parse(&text)?;
        let ids: HashSet<String> = under.iter().map(|r| r.id.clone()).collect();
        if let Some(resources) = resources_mut(&mut doc) {
            let mut kept: Vec<Node> = Vec::with_capacity(resources.children.len());
            for node in resources.children.drain(..) {
                let drop = matches!(&node, Node::Elem(e) if e.attr("id").map(|v| ids.contains(v)).unwrap_or(false));
                if drop {
                    if matches!(kept.last(), Some(Node::Text(t)) if t.trim().is_empty()) {
                        kept.pop();
                    }
                } else {
                    kept.push(node);
                }
            }
            resources.children = kept;
        }
        let out = write_raw(&doc);
        parse(&out).map_err(|e| Error::Invalid(format!("写入后 package.xml 非法：{e}")))?;
        crate::write_atomic(&pkg_file, out.as_bytes())?;
        for r in &under {
            let file = pkg.resource_file(r);
            if file.is_file() {
                std::fs::remove_file(&file)?;
            }
        }
        if target.is_dir() {
            std::fs::remove_dir_all(&target)?;
        }
        Ok(FolderDeleteReport {
            package: pkg.info.dir.clone(),
            path,
            name: folder_name,
            resources: listed,
            references,
            dry_run: false,
            removed: true,
        })
    }

    /// “Paste All”：把剪贴板里的资源复制到 `path` 目录。同名自动加 `_copy` 后缀，
    /// 新资源分配新 id；任何一步失败都会把 package.xml 恢复原字节并删掉已复制的文件。
    pub fn paste_resources(
        &self,
        package: &str,
        path: &str,
        items: &[PasteItem],
    ) -> Result<PasteReport> {
        reject_branch_view(self, "Paste All")?;
        if items.is_empty() {
            return Err(Error::Invalid("剪贴板里没有资源".into()));
        }
        let path = normalize_path(path)?;
        let pkg = self.package(package)?;
        let pkg_dir = pkg.dir().to_path_buf();
        let pkg_file = pkg_dir.join("package.xml");
        let snapshot = std::fs::read_to_string(&pkg_file)?;
        let mut existing: HashSet<String> =
            pkg.info.resources.iter().map(|r| r.id.clone()).collect();
        let mut taken: HashSet<String> = pkg
            .info
            .resources
            .iter()
            .filter(|r| r.path == path)
            .map(|r| r.name.clone())
            .collect();
        let _lock = ProjectLock::acquire(&self.root)?;
        let mut created: Vec<std::path::PathBuf> = Vec::new();
        let mut reports: Vec<ResourceEditReport> = Vec::new();
        let result = (|| -> Result<()> {
            for item in items {
                let src_pkg = self.package(&item.package)?;
                let res = src_pkg
                    .resource_by_id(&item.id)
                    .or_else(|| src_pkg.resource_by_name(&item.id))
                    .ok_or_else(|| Error::NotFound(format!("资源 {}", item.id)))?;
                let name = unique_resource_name(&res.name, &taken);
                taken.insert(name.clone());
                let src_file = src_pkg.resource_file(res);
                let dst = pkg_dir.join(path.trim_start_matches('/')).join(&name);
                if src_file.is_file() {
                    if let Some(parent) = dst.parent() {
                        std::fs::create_dir_all(parent)?;
                    }
                    std::fs::copy(&src_file, &dst)?;
                    created.push(dst.clone());
                }
                let id = next_id(&existing, &format!("{package}:paste:{}:{name}", res.id));
                existing.insert(id.clone());
                let src_text = std::fs::read_to_string(src_pkg.dir().join("package.xml"))?;
                let mut src_doc = parse(&src_text)?;
                let line = resource_elem(&mut src_doc, &res.id)
                    .map(|el| {
                        let mut clone = el.clone();
                        set_attr(&mut clone, "id", &id);
                        set_attr(&mut clone, "name", &name);
                        if path == "/" {
                            remove_attr(&mut clone, "path");
                        } else {
                            set_attr(&mut clone, "path", &path);
                        }
                        write_raw_element(&clone)
                    })
                    .ok_or_else(|| Error::NotFound(format!("资源 {} 的 XML 节点", res.id)))?;
                insert_resource_line(&pkg_file, &line)?;
                reports.push(ResourceEditReport {
                    id,
                    name,
                    path: path.clone(),
                    file: rel_file(&self.root, &dst),
                });
            }
            Ok(())
        })();
        if let Err(e) = result {
            let _ = crate::write_atomic(&pkg_file, snapshot.as_bytes());
            for file in created {
                let _ = std::fs::remove_file(file);
            }
            return Err(e);
        }
        Ok(PasteReport {
            package: pkg.info.dir.clone(),
            path,
            items: reports,
        })
    }

    /// 复制整个文件夹（官方 Library 的 Duplicate）：递归复制磁盘目录到 `<名>_copy`，
    /// 并为每个资源分配新 id、把 `path` 前缀改到新目录。失败按快照回滚。
    pub fn duplicate_folder(&self, package: &str, path: &str) -> Result<FolderDuplicateReport> {
        reject_branch_view(self, "复制文件夹")?;
        let path = normalize_path(path)?;
        let segs: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
        let Some(name) = segs.last() else {
            return Err(Error::Invalid(
                "不能复制包根目录，请复制其中的文件夹".into(),
            ));
        };
        let pkg = self.package(package)?;
        let pkg_dir = pkg.dir().to_path_buf();
        let src_dir = pkg_dir.join(path.trim_start_matches('/'));
        if !src_dir.is_dir() {
            return Err(Error::NotFound(format!("文件夹 {path}")));
        }
        let existing: HashSet<String> = pkg.info.resources.iter().map(|r| r.id.clone()).collect();
        let taken: HashSet<String> = pkg.info.resources.iter().map(|r| r.name.clone()).collect();
        let mut used_folders: HashSet<String> =
            pkg.info.resources.iter().map(|r| r.path.clone()).collect();
        if let Ok(folders) = pkg.folders() {
            used_folders.extend(folders);
        }
        let mut n = 1;
        let new_name = loop {
            let candidate = if n == 1 {
                format!("{name}_copy")
            } else {
                format!("{name}_copy{n}")
            };
            let candidate_path = folder_prefix(&path, &candidate)?;
            if !used_folders.contains(&candidate_path)
                && !pkg_dir
                    .join(candidate_path.trim_start_matches('/'))
                    .exists()
            {
                break candidate;
            }
            n += 1;
        };
        let new_path = folder_prefix(&path, &new_name)?;
        let dst_dir = pkg_dir.join(new_path.trim_start_matches('/'));

        let under: Vec<ResourceInfo> = pkg
            .info
            .resources
            .iter()
            .filter(|r| r.path.starts_with(&path))
            .cloned()
            .collect();

        let _lock = ProjectLock::acquire(&self.root)?;
        let pkg_file = pkg_dir.join("package.xml");
        let snapshot = std::fs::read_to_string(&pkg_file)?;
        let src_text = snapshot.clone();
        let mut src_doc = parse(&src_text)?;
        let mut next_ids = existing.clone();
        let mut lines: Vec<String> = Vec::new();
        let mut reports: Vec<ResourceEditReport> = Vec::new();
        let result = (|| -> Result<()> {
            copy_dir_all(&src_dir, &dst_dir)?;
            for res in &under {
                let id = next_id(&next_ids, &format!("{package}:dup:{}:{new_path}", res.id));
                next_ids.insert(id.clone());
                let rest = res.path[path.len()..].to_string();
                let target_path = format!("{new_path}{rest}");
                let mut node = resource_elem(&mut src_doc, &res.id)
                    .cloned()
                    .ok_or_else(|| Error::NotFound(format!("资源 {} 的 XML 节点", res.id)))?;
                set_attr(&mut node, "id", &id);
                if target_path != "/" {
                    set_attr(&mut node, "path", &target_path);
                } else {
                    remove_attr(&mut node, "path");
                }
                lines.push(fgui_xml::write_raw_element(&node));
                reports.push(ResourceEditReport {
                    id,
                    name: res.name.clone(),
                    path: target_path,
                    file: rel_file(&self.root, &dst_dir.join(&res.name)),
                });
            }
            for line in &lines {
                insert_resource_line(&pkg_file, line)?;
            }
            Ok(())
        })();
        if let Err(e) = result {
            let _ = crate::write_atomic(&pkg_file, snapshot.as_bytes());
            let _ = std::fs::remove_dir_all(&dst_dir);
            return Err(e);
        }
        let _ = taken;
        Ok(FolderDuplicateReport {
            package: pkg.info.dir.clone(),
            path,
            name: new_name,
            new_path: new_path.clone(),
            file: rel_file(&self.root, &dst_dir).unwrap_or_default(),
            resources: reports,
        })
    }

    /// 扫全工程组件，统计引用了这些资源的组件（`src="<id>"` 或 `ui://<包 id><id>`）。
    fn resource_references(&self, pkg: &Package, resources: &[ResourceInfo]) -> Vec<String> {
        let mut hits = Vec::new();
        if resources.is_empty() {
            return hits;
        }
        let needles: Vec<String> = resources
            .iter()
            .flat_map(|r| {
                [
                    format!("src=\"{}\"", r.id),
                    format!("ui://{}{}", pkg.info.id, r.id),
                ]
            })
            .collect();
        for (owner, component, path) in self.component_files() {
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            if needles.iter().any(|needle| text.contains(needle.as_str())) {
                hits.push(format!("{}/{}", owner.info.dir, component));
            }
        }
        hits.sort();
        hits.dedup();
        hits
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct FolderDuplicateReport {
    pub package: String,
    /// 被复制的源目录（带尾斜杠）。
    pub path: String,
    /// 新目录名（不含路径）。
    pub name: String,
    pub new_path: String,
    pub file: String,
    pub resources: Vec<ResourceEditReport>,
}

/// `path` 所在父目录 + `name` → 新前缀（带尾斜杠）。
fn folder_prefix(path: &str, name: &str) -> Result<String> {
    let segs: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    if segs.is_empty() {
        return Err(Error::Invalid("包根目录没有父目录".into()));
    }
    let parent = if segs.len() <= 1 {
        "/".to_string()
    } else {
        format!("/{}/", segs[..segs.len() - 1].join("/"))
    };
    Ok(format!("{parent}{name}/"))
}

/// 递归复制目录（含空目录与子目录）。
fn copy_dir_all(src: &Path, dst: &Path) -> Result<()> {
    std::fs::create_dir_all(dst)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let from = entry.path();
        let to = dst.join(entry.file_name());
        if from.is_dir() {
            copy_dir_all(&from, &to)?;
        } else if from.is_file() {
            std::fs::copy(&from, &to)?;
        }
    }
    Ok(())
}

/// 文件夹改名后的新前缀：`/a/b/` + `c` → `/a/c/`；包根目录不可改名。
fn folder_rename_prefix(path: &str, new_name: &str) -> Result<String> {
    let segs: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    if segs.is_empty() {
        return Err(Error::Invalid("不能重命名包根目录".into()));
    }
    let parent = if segs.len() <= 1 {
        "/".to_string()
    } else {
        format!("/{}/", segs[..segs.len() - 1].join("/"))
    };
    Ok(format!("{parent}{new_name}/"))
}

/// 目标目录里的重名资源：`a.png` → `a_copy.png` → `a_copy2.png`。
fn unique_resource_name(name: &str, taken: &HashSet<String>) -> String {
    if !taken.contains(name) {
        return name.to_string();
    }
    let (stem, ext) = match name.rsplit_once('.') {
        Some((s, e)) => (s.to_string(), format!(".{e}")),
        None => (name.to_string(), String::new()),
    };
    let mut n = 1;
    loop {
        let candidate = if n == 1 {
            format!("{stem}_copy{ext}")
        } else {
            format!("{stem}_copy{n}{ext}")
        };
        if !taken.contains(&candidate) {
            return candidate;
        }
        n += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn temp_project(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!(
            "fgui-resourceedit-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let pkg = root.join("assets/Test");
        std::fs::create_dir_all(pkg.join("img")).unwrap();
        std::fs::write(pkg.join("img/a.png"), b"png").unwrap();
        std::fs::write(
            pkg.join("package.xml"),
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<packageDescription id=\"testpkg\">\n  <resources>\n    <image id=\"img01\" name=\"a.png\" path=\"/img/\"/>\n  </resources>\n</packageDescription>\n",
        )
        .unwrap();
        root
    }

    #[test]
    fn rename_move_delete_copy_resource() {
        let root = temp_project("ops");
        let p = Project::open(&root).unwrap();
        p.rename_resource("Test", "img01", "b.png").unwrap();
        assert!(root.join("assets/Test/img/b.png").is_file());
        assert!(!root.join("assets/Test/img/a.png").exists());
        let p = Project::open(&root).unwrap();
        p.move_resource("Test", "img01", "/icons/").unwrap();
        assert!(root.join("assets/Test/icons/b.png").is_file());
        let p = Project::open(&root).unwrap();
        let copy = p.copy_resource("Test", "img01", None).unwrap();
        assert_eq!(copy.name, "b_copy.png");
        assert!(root.join("assets/Test/icons/b_copy.png").is_file());
        let p = Project::open(&root).unwrap();
        p.delete_resource("Test", &copy.id).unwrap();
        assert!(!root.join("assets/Test/icons/b_copy.png").exists());
        let text = std::fs::read_to_string(root.join("assets/Test/package.xml")).unwrap();
        assert!(text.contains("name=\"b.png\""));
        assert!(text.contains("path=\"/icons/\""));
        parse(&text).unwrap();
    }

    #[test]
    fn folder_exported_replace_and_package_settings() {
        let root = temp_project("menu");
        let p = Project::open(&root).unwrap();
        p.create_folder("Test", "/img/", "empty").unwrap();
        assert!(root.join("assets/Test/img/empty").is_dir());
        assert!(p
            .package("Test")
            .unwrap()
            .folders()
            .unwrap()
            .contains(&"/img/empty/".to_string()));

        p.set_resource_exported("Test", "img01", true).unwrap();
        let p = Project::open(&root).unwrap();
        assert!(
            p.package("Test")
                .unwrap()
                .resource_by_id("img01")
                .unwrap()
                .exported
        );
        p.set_resource_exported("Test", "img01", false).unwrap();
        let text = std::fs::read_to_string(root.join("assets/Test/package.xml")).unwrap();
        assert!(!text.contains("exported=\"true\""));

        let replacement = root.join("replacement.png");
        std::fs::write(&replacement, b"new-png").unwrap();
        let p = Project::open(&root).unwrap();
        p.replace_resource("Test", "img01", &replacement).unwrap();
        assert_eq!(
            std::fs::read(root.join("assets/Test/img/a.png")).unwrap(),
            b"new-png"
        );

        p.set_package_settings("Test", Some(88), Some(true))
            .unwrap();
        let text = std::fs::read_to_string(root.join("assets/Test/package.xml")).unwrap();
        assert!(text.contains("jpegQuality=\"88\""));
        assert!(text.contains("compressPNG=\"true\""));
        let p = Project::open(&root).unwrap();
        let meta = p.package_settings("Test").unwrap();
        assert_eq!(meta.jpeg_quality, Some(88));
        assert_eq!(meta.compress_png, Some(true));
        p.set_package_settings("Test", None, None).unwrap();
        let text = std::fs::read_to_string(root.join("assets/Test/package.xml")).unwrap();
        assert!(!text.contains("jpegQuality"));
        assert!(!text.contains("compressPNG"));
    }

    #[test]
    fn remove_package_checks_cross_package_refs() {
        let root = temp_project("remove");
        let other = root.join("assets/Other");
        std::fs::create_dir_all(&other).unwrap();
        std::fs::write(
            other.join("package.xml"),
            "<packageDescription id=\"otherpkg\"><resources><component id=\"com01\" name=\"Ref.xml\" path=\"/\"/></resources></packageDescription>\n",
        )
        .unwrap();
        std::fs::write(
            other.join("Ref.xml"),
            "<component size=\"10,10\"><displayList><loader url=\"ui://testpkgimg01\"/></displayList></component>\n",
        )
        .unwrap();
        let p = Project::open(&root).unwrap();
        let err = p.remove_package("Test", false).unwrap_err().to_string();
        assert!(err.contains("Other/Ref.xml"), "{err}");
        assert!(root.join("assets/Test").is_dir());
        std::fs::write(
            other.join("Ref.xml"),
            "<component size=\"10,10\"><displayList/></component>\n",
        )
        .unwrap();
        let p = Project::open(&root).unwrap();
        p.remove_package("Test", false).unwrap();
        assert!(!root.join("assets/Test").exists());
    }

    #[test]
    fn duplicate_folder_copies_tree_with_new_ids() {
        let root = temp_project("dupfolder");
        let sub = root.join("assets/Test/img/sub");
        std::fs::create_dir_all(root.join("assets/Test/img/empty")).unwrap();
        std::fs::create_dir_all(&sub).unwrap();
        std::fs::write(root.join("assets/Test/img/a.png"), b"png-a").unwrap();
        std::fs::write(sub.join("b.png"), b"png-b").unwrap();
        std::fs::write(
            root.join("assets/Test/package.xml"),
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<packageDescription id=\"testpkg\">\n  <resources>\n    <image id=\"img01\" name=\"a.png\" path=\"/img/\"/>\n    <image id=\"img02\" name=\"b.png\" path=\"/img/sub/\"/>\n  </resources>\n</packageDescription>\n",
        )
        .unwrap();
        let p = Project::open(&root).unwrap();
        let rep = p.duplicate_folder("Test", "/img/").unwrap();
        assert_eq!(rep.name, "img_copy");
        assert_eq!(rep.new_path, "/img_copy/");
        assert_eq!(rep.resources.len(), 2);
        assert!(root.join("assets/Test/img_copy/a.png").is_file());
        assert!(root.join("assets/Test/img_copy/sub/b.png").is_file());
        assert!(
            root.join("assets/Test/img_copy/empty").is_dir(),
            "空目录也要复制"
        );
        // 原件保留
        assert!(root.join("assets/Test/img/a.png").is_file());
        let text = std::fs::read_to_string(root.join("assets/Test/package.xml")).unwrap();
        parse(&text).unwrap();
        assert_eq!(text.matches("name=\"a.png\"").count(), 2);
        assert!(text.contains("path=\"/img_copy/\""));
        assert!(text.contains("path=\"/img_copy/sub/\""));
        // 新 id 不与旧 id 冲突
        let p = Project::open(&root).unwrap();
        let pkg = p.package("Test").unwrap();
        let ids: std::collections::HashSet<&str> =
            pkg.info.resources.iter().map(|r| r.id.as_str()).collect();
        assert_eq!(ids.len(), 4);
        assert_eq!(pkg.info.resources.len(), 4);
        // 再复制一次 → img_copy2，且新目录名不撞已有的
        let p = Project::open(&root).unwrap();
        let rep2 = p.duplicate_folder("Test", "/img/").unwrap();
        assert_eq!(rep2.name, "img_copy2");
        assert!(root.join("assets/Test/img_copy2/a.png").is_file());
        // 包根目录不能复制
        assert!(p.duplicate_folder("Test", "/").is_err());
    }

    #[test]
    fn rename_folder_rewrites_resource_paths() {
        let root = temp_project("renamefolder");
        let sub = root.join("assets/Test/img/sub");
        std::fs::create_dir_all(&sub).unwrap();
        std::fs::write(sub.join("b.png"), b"png-b").unwrap();
        std::fs::write(
            root.join("assets/Test/package.xml"),
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<packageDescription id=\"testpkg\">\n  <resources>\n    <image id=\"img01\" name=\"a.png\" path=\"/img/\"/>\n    <image id=\"img02\" name=\"b.png\" path=\"/img/sub/\"/>\n  </resources>\n</packageDescription>\n",
        )
        .unwrap();
        let p = Project::open(&root).unwrap();
        let rep = p.rename_folder("Test", "/img/", "pics").unwrap();
        assert_eq!(rep.path, "/pics/");
        assert!(root.join("assets/Test/pics/a.png").is_file());
        assert!(root.join("assets/Test/pics/sub/b.png").is_file());
        assert!(!root.join("assets/Test/img").exists());
        let text = std::fs::read_to_string(root.join("assets/Test/package.xml")).unwrap();
        assert!(text.contains("id=\"img01\" name=\"a.png\" path=\"/pics/\""));
        assert!(text.contains("id=\"img02\" name=\"b.png\" path=\"/pics/sub/\""));
        parse(&text).unwrap();
        let p = Project::open(&root).unwrap();
        assert_eq!(
            p.package("Test").unwrap().folders().unwrap(),
            vec!["/pics/".to_string(), "/pics/sub/".to_string()]
        );
        // 根目录不能改名；重名文件夹拒绝
        assert!(p.rename_folder("Test", "/", "x").is_err());
        assert!(p.rename_folder("Test", "/pics/", "pics").is_ok());
        std::fs::create_dir_all(root.join("assets/Test/img")).unwrap();
        let p = Project::open(&root).unwrap();
        assert!(p.rename_folder("Test", "/pics/", "img").is_err());
    }

    #[test]
    fn delete_folder_checks_references_then_removes_entries() {
        let root = temp_project("deletefolder");
        let sub = root.join("assets/Test/img/sub");
        std::fs::create_dir_all(&sub).unwrap();
        std::fs::write(sub.join("b.png"), b"png-b").unwrap();
        std::fs::write(
            root.join("assets/Test/package.xml"),
            "<packageDescription id=\"testpkg\">\n  <resources>\n    <image id=\"img01\" name=\"a.png\" path=\"/img/\"/>\n    <image id=\"img02\" name=\"b.png\" path=\"/img/sub/\"/>\n  </resources>\n</packageDescription>\n",
        )
        .unwrap();
        std::fs::write(
            root.join("assets/Test/Use.png.xml"),
            "<component size=\"10,10\"><displayList><image src=\"img02\" fileName=\"sub/b.png\"/></displayList></component>\n",
        )
        .unwrap();
        std::fs::write(
            root.join("assets/Test/package.xml"),
            "<packageDescription id=\"testpkg\">\n  <resources>\n    <image id=\"img01\" name=\"a.png\" path=\"/img/\"/>\n    <image id=\"img02\" name=\"b.png\" path=\"/img/sub/\"/>\n    <component id=\"com01\" name=\"Use.png.xml\" path=\"/\"/>\n  </resources>\n</packageDescription>\n",
        )
        .unwrap();

        let p = Project::open(&root).unwrap();
        let dry = p.delete_folder("Test", "/img/", true, false).unwrap();
        assert!(dry.dry_run);
        assert!(!dry.removed);
        assert_eq!(dry.resources.len(), 2);
        assert!(dry.references.iter().any(|r| r.ends_with("Use.png.xml")));
        assert!(root.join("assets/Test/img/sub/b.png").is_file());
        // 有引用时拒绝真删
        let err = p.delete_folder("Test", "/img/", false, false).unwrap_err();
        assert!(err.to_string().contains("Use.png.xml"), "{err}");
        assert!(root.join("assets/Test/img").is_dir());

        // force 越过引用检查
        let p = Project::open(&root).unwrap();
        let done = p.delete_folder("Test", "/img/", false, true).unwrap();
        assert!(done.removed);
        assert_eq!(done.name, "img");
        assert!(!root.join("assets/Test/img").exists());
        let text = std::fs::read_to_string(root.join("assets/Test/package.xml")).unwrap();
        assert!(!text.contains("img01"));
        assert!(!text.contains("img02"));
        assert!(text.contains("com01"));
        parse(&text).unwrap();
    }

    #[test]
    fn paste_resources_dedupes_and_rolls_back() {
        let root = temp_project("paste");
        let p = Project::open(&root).unwrap();
        p.create_folder("Test", "/", "new").unwrap();
        let item = PasteItem {
            package: "Test".to_string(),
            id: "img01".to_string(),
        };
        let rep = p
            .paste_resources("Test", "/", std::slice::from_ref(&item))
            .unwrap();
        assert_eq!(rep.items.len(), 1);
        assert_eq!(rep.items[0].name, "a.png");
        assert_ne!(rep.items[0].id, "img01");
        assert!(root.join("assets/Test/a.png").is_file());
        let text = std::fs::read_to_string(root.join("assets/Test/package.xml")).unwrap();
        assert!(text.contains("name=\"a.png\""));
        assert!(!text.contains("path=\"/\""));
        // 再来一次 → 自动 _copy
        let p = Project::open(&root).unwrap();
        let rep = p
            .paste_resources("Test", "/", std::slice::from_ref(&item))
            .unwrap();
        assert_eq!(rep.items[0].name, "a_copy.png");
        assert!(root.join("assets/Test/a_copy.png").is_file());
        // 粘贴到子文件夹
        let p = Project::open(&root).unwrap();
        let rep = p
            .paste_resources("Test", "/new/", std::slice::from_ref(&item))
            .unwrap();
        assert_eq!(rep.path, "/new/");
        assert!(root.join("assets/Test/new/a.png").is_file());
        let text = std::fs::read_to_string(root.join("assets/Test/package.xml")).unwrap();
        assert!(text.contains("path=\"/new/\""));
        parse(&text).unwrap();

        // 中途失败 → package.xml 原样恢复、复制出的文件不留
        let before = std::fs::read_to_string(root.join("assets/Test/package.xml")).unwrap();
        let bad = PasteItem {
            package: "Test".to_string(),
            id: "nosuch".to_string(),
        };
        let p = Project::open(&root).unwrap();
        let err = p
            .paste_resources("Test", "/new/", &[item.clone(), bad])
            .unwrap_err();
        assert!(err.to_string().contains("nosuch"), "{err}");
        let after = std::fs::read_to_string(root.join("assets/Test/package.xml")).unwrap();
        assert_eq!(before, after);
        assert!(!root.join("assets/Test/new/a_copy.png").exists());
    }

    /// 造一个只有合法 PNG 头的 8x8 假图：只给 IHDR 里的宽高，发布/渲染不会用到它。
    fn fake_png_8x8() -> Vec<u8> {
        let mut data = Vec::new();
        data.extend_from_slice(b"\x89PNG\r\n\x1a\n");
        data.extend_from_slice(&13u32.to_be_bytes());
        data.extend_from_slice(b"IHDR");
        data.extend_from_slice(&8u32.to_be_bytes());
        data.extend_from_slice(&8u32.to_be_bytes());
        data.extend_from_slice(&[8, 6, 0, 0, 0]);
        data
    }

    #[test]
    fn image_scale9_writes_attrs_and_validates() {
        let root = temp_project("scale9");
        std::fs::write(root.join("assets/Test/img/a.png"), fake_png_8x8()).unwrap();
        let p = Project::open(&root).unwrap();

        // 9grid：写 scale + scale9grid，报告里带回图片尺寸
        let rep = p
            .set_image_scale("Test", "img01", "9grid", Some([2, 2, 4, 4]))
            .unwrap();
        assert_eq!(rep.mode, "9grid");
        assert_eq!(rep.scale9, Some([2, 2, 4, 4]));
        assert_eq!((rep.width, rep.height), (Some(8), Some(8)));
        let pkg_file = root.join("assets/Test/package.xml");
        let text = std::fs::read_to_string(&pkg_file).unwrap();
        assert!(text.contains("scale=\"9grid\""), "{text}");
        assert!(text.contains("scale9grid=\"2,2,4,4\""), "{text}");
        // 其它字节（id/name/path/缩进）不动
        assert!(text.contains("<image id=\"img01\" name=\"a.png\" path=\"/img/\""));
        parse(&text).unwrap();

        // 资源列表 JSON 也带上了这两个值（前端对话框要用）
        let p = Project::open(&root).unwrap();
        let json = p.resources_json(Some("Test"), None);
        let row = &json["resources"][0];
        assert_eq!(row["scale"], "9grid");
        assert_eq!(row["scale9"], serde_json::json!([2, 2, 4, 4]));

        // 越界 / 非法值都拒绝，且不落盘
        let before = std::fs::read_to_string(&pkg_file).unwrap();
        let p = Project::open(&root).unwrap();
        let err = p
            .set_image_scale("Test", "img01", "9grid", Some([2, 2, 7, 4]))
            .unwrap_err();
        assert!(err.to_string().contains("超出图片"), "{err}");
        assert!(p
            .set_image_scale("Test", "img01", "9grid", Some([0, 0, 0, 4]))
            .is_err());
        assert!(p.set_image_scale("Test", "img01", "9grid", None).is_err());
        assert_eq!(std::fs::read_to_string(&pkg_file).unwrap(), before);

        // tile：写 scale="tile"，清掉 scale9grid
        p.set_image_scale("Test", "img01", "tile", None).unwrap();
        let text = std::fs::read_to_string(&pkg_file).unwrap();
        assert!(text.contains("scale=\"tile\""), "{text}");
        assert!(!text.contains("scale9grid"), "{text}");

        // normal：两个属性都删掉
        let p = Project::open(&root).unwrap();
        let rep = p.set_image_scale("Test", "img01", "normal", None).unwrap();
        assert_eq!(rep.mode, "normal");
        assert_eq!(rep.scale9, None);
        let text = std::fs::read_to_string(&pkg_file).unwrap();
        assert!(!text.contains("scale="), "{text}");
        assert!(
            text.contains("<image id=\"img01\" name=\"a.png\" path=\"/img/\"/>"),
            "{text}"
        );

        // 非图片资源直接拒绝
        std::fs::write(
            root.join("assets/Test/package.xml"),
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<packageDescription id=\"testpkg\">\n  <resources>\n    <image id=\"img01\" name=\"a.png\" path=\"/img/\"/>\n    <font id=\"fnt01\" name=\"f.ttf\" path=\"/\"/>\n  </resources>\n</packageDescription>\n",
        )
        .unwrap();
        let p = Project::open(&root).unwrap();
        let err = p
            .set_image_scale("Test", "fnt01", "9grid", Some([0, 0, 1, 1]))
            .unwrap_err();
        assert!(err.to_string().contains("不是图片资源"), "{err}");
    }
}
