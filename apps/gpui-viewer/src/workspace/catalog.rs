use super::*;
use std::path::{Path, PathBuf};

impl Workspace {
    pub fn register_created(
        &mut self,
        dir: &str,
        name: &str,
        ext: &str,
        bytes: &[u8],
    ) -> Result<usize, String> {
        self.require_main()?;
        if name.trim() != name
            || name.is_empty()
            || name.len() > 120
            || name.starts_with('.')
            || name.ends_with('.')
            || name
                .chars()
                .any(|c| c.is_control() || "/\\:*?\"<>|".contains(c))
            || !matches!(ext, "jta" | "fnt")
        {
            return Err("请输入有效的不带扩展名的资源名".into());
        }
        let filename = format!("{name}.{ext}");
        let tmp = tempfile::tempdir().map_err(|e| e.to_string())?;
        let file = tmp.path().join(&filename);
        std::fs::write(&file, bytes).map_err(|e| e.to_string())?;
        let id = self.import_with_id(dir, file)?;
        self.entries
            .iter()
            .position(|e| self.project.packages[e.package].info.dir == dir && e.id == id)
            .ok_or("新资源已写入，请刷新资源库".into())
    }
    pub fn create_image_font(&mut self, dir: &str, input: &str) -> Result<usize, String> {
        self.require_main()?;
        let (name, mapping) = input
            .split_once(';')
            .ok_or("请输入 字体名;字符=图片名;字符=图片名")?;
        let project = self.checked_project()?;
        let package = project.package(dir).map_err(|e| e.to_string())?;
        let mut chars = std::collections::BTreeSet::new();
        let mut glyphs = String::new();
        let mut height = 0;
        for spec in mapping.split(';') {
            let (key, image) = spec.split_once('=').ok_or("每项应为 字符=图片名")?;
            let mut key = key.trim().chars();
            let ch = key.next().ok_or("缺少字符")?;
            if key.next().is_some() || ch as u32 > 65535 || !chars.insert(ch) {
                return Err("字符重复或不是单个 BMP 字符".into());
            }
            let mut matches = package
                .info
                .resources
                .iter()
                .filter(|r| r.kind == "image" && r.name == image.trim());
            let res = matches
                .next()
                .ok_or_else(|| format!("包内缺少图片：{image}"))?;
            if matches.next().is_some() {
                return Err("图片重名，请使用包内唯一的图片名".into());
            }
            let file = package.resource_file(res);
            if !file
                .canonicalize()
                .map_err(|e| e.to_string())?
                .starts_with(package.dir().canonicalize().map_err(|e| e.to_string())?)
            {
                return Err("图片不在目标包内".into());
            }
            let (w, h) = image::image_dimensions(&file).map_err(|e| e.to_string())?;
            if w == 0 || h == 0 || w.max(h) > 8192 {
                return Err("字形图片尺寸无效".into());
            }
            height = height.max(h);
            glyphs.push_str(&format!(
                "char id={} img={} x=0 y=0 page=0 chnl=15 xoffset=0 yoffset=0 xadvance={w} width={w} height={h}\n",
                ch as u32, res.id
            ));
        }
        let font=format!("info creator=UIBuilder size={height} colored=true\ncommon lineHeight={height}\n{glyphs}");
        self.register_created(dir, name.trim(), "fnt", font.as_bytes())
    }
}
impl Workspace {
    pub(crate) fn checked_project(&self) -> Result<Project, String> {
        let reload = || -> Result<Project, String> {
            let mut project =
                Project::open_branch(&self.project.root, self.project.branch.as_deref())
                    .map_err(|e| e.to_string())?;
            project.journal_dir = self.project.journal_dir.clone();
            Ok(project)
        };
        // Do not write against a stale package database. The editor uses both
        // package and resource indices, so check the identities, not just counts.
        let same_catalog = |other: &Project| {
            self.project.packages.len() == other.packages.len()
                && self
                    .project
                    .packages
                    .iter()
                    .zip(&other.packages)
                    .all(|(a, b)| {
                        a.info.id == b.info.id
                            && a.info.dir == b.info.dir
                            && a.info.resources.len() == b.info.resources.len()
                            && a.info
                                .resources
                                .iter()
                                .zip(&b.info.resources)
                                .all(|(a, b)| {
                                    a.id == b.id
                                        && a.name == b.name
                                        && a.path == b.path
                                        && a.kind == b.kind
                                        && a.exported == b.exported
                                        && a.scale == b.scale
                                        && a.scale9 == b.scale9
                                        && a.branch_owned == b.branch_owned
                                })
                    })
        };
        let current = reload()?;
        if current.branch != self.project.branch {
            return Err("工程分支发生变化，请重新打开".into());
        }
        if !same_catalog(&current) {
            return Err("资源目录已被外部修改，请重新打开工程".into());
        }

        Ok(current)
    }
    /// Only the addressed entry may change its path; identity and open tab
    /// indices are preserved across registry reloads.
    pub fn edit_resource(&mut self, index: usize, op: &str, value: &str) -> Result<(), String> {
        use std::path::Path;
        self.require_main()?;
        let current = self.checked_project()?;
        let e = self.entries.get(index).ok_or("请先在资源库选择资源")?;
        let pkg = &current.packages[e.package];
        let r = &pkg.info.resources[e.resource];
        let dir = &pkg.info.dir;
        let source = pkg.resource_file(r);
        if !source.is_file() {
            return Err("资源文件不存在".into());
        }
        let value = value.trim();
        let mut moved = None;
        match op {
            "导出标记" => {
                let exported = match value {
                    "导出" => true,
                    "取消" => false,
                    _ => return Err("请输入“导出”或“取消”".into()),
                };
                if exported != r.exported {
                    current
                        .set_resource_exported(dir, &r.id, exported)
                        .map_err(|e| e.to_string())?;
                }
            }
            "重命名资源" | "移动资源" => {
                if self.any_dirty() {
                    return Err("移动资源前请先保存所有文档".into());
                }
                if self.tabs.iter().any(|t| t.entry == index) {
                    return Err("请先关闭该组件的文档标签".into());
                }
                let open = self
                    .tabs
                    .iter()
                    .map(|doc| {
                        let entry = &self.entries[doc.entry];
                        (
                            self.project.packages[entry.package].info.id.clone(),
                            entry.id.clone(),
                        )
                    })
                    .collect::<Vec<_>>();
                if value.is_empty()
                    || value.contains(['\\', ':', '*', '?', '"', '<', '>', '|'])
                    || value.chars().any(char::is_control)
                    || value
                        .split('/')
                        .any(|s| s.ends_with('.') || s.ends_with(' '))
                {
                    return Err("请输入合法的文件名或包内路径".into());
                }
                let report = if op == "重命名资源" {
                    if value.contains('/')
                        || Path::new(value).extension() != Path::new(&r.name).extension()
                    {
                        return Err("请保留扩展名，名称中不能包含目录".into());
                    }
                    current.relocate_with_refs(dir, &r.id, value, &r.path, &open)
                } else {
                    if !value.starts_with('/') || value.contains("//") {
                        return Err("包内目录须以 / 开头，例如 /images/".into());
                    }
                    current.relocate_with_refs(dir, &r.id, &r.name, value, &open)
                }
                .map_err(|e| e.to_string())?;
                moved = Some(format!("{dir}{}{}", report.path, report.name));
            }
            "跨包移动" | "移动所在目录" => {
                if self.any_dirty() {
                    return Err("请先保存全部文档".into());
                }
                let folder = op == "移动所在目录";
                let (target, path) = if folder {
                    (dir.as_str(), value.to_owned())
                } else {
                    let (name, tail) = value.split_once('/').unwrap_or((value, ""));
                    (name, format!("/{tail}"))
                };
                if !current.packages.iter().any(|p| p.info.dir == target) {
                    return Err("目标包不存在".into());
                }
                let open = self
                    .tabs
                    .iter()
                    .map(|d| {
                        let entry = &self.entries[d.entry];
                        (
                            self.project.packages[entry.package].info.id.clone(),
                            entry.id.clone(),
                        )
                    })
                    .collect::<Vec<_>>();
                current
                    .transfer_resource(dir, &r.id, target, &path, folder, &open)
                    .map_err(|e| e.to_string())?;
                let mut map = BTreeMap::new();
                let prefix = format!("{dir}{}", r.path);
                let dest = format!("{target}/{}/", path.trim_matches('/')).replace("//", "/");
                for (i, v) in self.entries.iter().enumerate() {
                    if i == index || folder && v.path.starts_with(&prefix) {
                        map.insert(
                            i,
                            (
                                target.to_owned(),
                                format!(
                                    "{dest}{}",
                                    v.path.strip_prefix(&prefix).unwrap_or(&v.name)
                                ),
                            ),
                        );
                    }
                }
                self.refresh_mapped(map)?;
                self.fold_library(Some(index));
                return Ok(());
            }
            "复制资源" => {
                if value.is_empty()
                    || value.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|'])
                    || value.chars().any(char::is_control)
                    || Path::new(value).extension() != Path::new(&r.name).extension()
                    || self.tabs.iter().any(|d| d.entry == index && d.dirty)
                {
                    return Err("请保存源文档，并输入保留扩展名的新文件名".into());
                }
                current
                    .copy_resource(dir, &r.id, Some(value))
                    .map_err(|e| e.to_string())?;
            }
            "移入回收站" => {
                if value != format!("删除 {}", r.name) {
                    return Err(format!("请输入 删除 {} 确认", r.name));
                }
                if !self.tabs.is_empty() {
                    return Err("请先关闭所有文档以保护撤销历史".into());
                }
                current
                    .trash_resource(dir, &r.id)
                    .map_err(|e| e.to_string())?;
                let mut fresh = Project::open(&self.project.root).map_err(|e| e.to_string())?;
                fresh.journal_dir = self.project.journal_dir.clone();
                let buffered = self.buffered;
                *self = Self::new(fresh);
                self.buffered = buffered;
                return Ok(());
            }
            "图片缩放" => {
                let (mode, grid) = match value {
                    "tile" | "平铺" => ("tile", None),
                    "normal" | "普通" => ("normal", None),
                    _ => {
                        let parts = value
                            .split(',')
                            .map(|n| n.trim().parse::<i32>())
                            .collect::<Result<Vec<_>, _>>()
                            .map_err(|_| "九宫格需要 x,y,宽,高 四个整数")?;
                        let [x, y, w, h]: [i32; 4] =
                            parts.try_into().map_err(|_| "九宫格需要四个值")?;
                        let (iw, ih) = image::image_dimensions(&source)
                            .ok()
                            .or_else(|| {
                                Some((r.width?.try_into().ok()?, r.height?.try_into().ok()?))
                            })
                            .ok_or("无法确认图片尺寸")?;
                        if x < 0
                            || y < 0
                            || w <= 0
                            || h <= 0
                            || x.checked_add(w).is_none_or(|v| v as u32 > iw)
                            || y.checked_add(h).is_none_or(|v| v as u32 > ih)
                        {
                            return Err(format!("九宫格中心区超出图片 {iw}×{ih}"));
                        }
                        ("9grid", Some([x, y, w, h]))
                    }
                };
                current
                    .set_image_scale(dir, &r.id, mode, grid)
                    .map_err(|e| e.to_string())?;
            }
            _ => return Err("未知资源操作".into()),
        }
        self.refresh_catalog(moved.as_deref().map(|path| (index, path)))
            .map_err(|e| format!("资源已写入，刷新失败：{e}"))?;
        self.fold_library(Some(index));
        Ok(())
    }
    pub(crate) fn save_grids(&mut self, changes: &[(usize, [i32; 4])]) -> Result<(), String> {
        self.require_main()?;
        let current = self.checked_project()?;
        let first = changes
            .first()
            .and_then(|(i, _)| self.entries.get(*i))
            .ok_or("没有勾选图片")?;
        let package = first.package;
        let mut grids = Vec::new();
        for &(index, grid) in changes {
            let e = self
                .entries
                .get(index)
                .filter(|e| e.package == package)
                .ok_or("请只选择同一包内的图片")?;
            let pkg = &current.packages[package];
            let path = pkg.resource_file(&pkg.info.resources[e.resource]);
            let (width, height) = image::image_dimensions(path)
                .map_err(|_| format!("无法确认图片尺寸：{}", e.path))?;
            grids.push((e.id.as_str(), grid, [width as i32, height as i32]));
        }
        current
            .set_image_grids(&current.packages[package].info.dir, &grids)
            .map_err(|e| e.to_string())?;
        self.refresh_library()
            .map_err(|e| format!("已写入资源清单，刷新失败：{e}"))
    }
    pub fn export_selection(&mut self, exported: bool) -> Result<usize, String> {
        self.require_main()?;
        let split = self.split_library.as_ref().ok_or("请切换双栏资源库")?;
        let current = self.checked_project()?;
        let mut ids = Vec::new();
        let mut package = None;
        for &i in &split.files {
            if !split.marked.contains(&i) {
                continue;
            }
            let entry = self.entries.get(i).ok_or("资源选择已过期")?;
            if package
                .replace(entry.package)
                .is_some_and(|p| p != entry.package)
            {
                return Err("请只选择同一包内的资源".into());
            }
            ids.push(entry.id.as_str());
        }
        let pkg = &current.packages[package.ok_or("请先 Ctrl 点击文件多选")?];
        if ids.len() != split.marked.len() {
            return Err("目录已变化，请重新选择".into());
        }
        let count = ids.len();
        current
            .set_export_flags(&pkg.info.dir, &ids, exported)
            .map_err(|e| e.to_string())?;
        self.refresh_library()
            .map_err(|e| format!("已写入资源清单，刷新失败：{e}"))?;
        if let Some(split) = &mut self.split_library {
            split.marked.clear();
        }
        Ok(count)
    }
    pub fn refresh_library(&mut self) -> Result<(), String> {
        // Keep open documents and their undo records tied to the original paths.
        let query = self.query.clone();
        self.refresh_catalog(None)?;
        self.filter(&query);
        Ok(())
    }
    pub(super) fn refresh_added(&mut self) -> Result<(), String> {
        self.refresh_catalog(None)
    }
    fn refresh_catalog(&mut self, moved: Option<(usize, &str)>) -> Result<(), String> {
        let mut map = BTreeMap::new();
        if let Some((i, path)) = moved {
            map.insert(
                i,
                (
                    self.project.packages[self.entries[i].package]
                        .info
                        .dir
                        .clone(),
                    path.to_owned(),
                ),
            );
        }
        self.refresh_mapped(map)
    }
    fn refresh_mapped(&mut self, map: BTreeMap<usize, (String, String)>) -> Result<(), String> {
        let mut updated = Project::open_branch(&self.project.root, self.project.branch.as_deref())
            .map_err(|e| e.to_string())?;
        if updated.branch != self.project.branch {
            return Err("分支已变化，请重新打开".into());
        }
        updated.journal_dir = self.project.journal_dir.clone();
        let mut next = Self::new(updated);
        // Rebuild package/resource offsets from persistent package ID + item ID.
        let count = next.entries.len();
        let mut by_id = next
            .entries
            .drain(..)
            .map(|e| {
                (
                    (
                        next.project.packages[e.package].info.id.clone(),
                        e.id.clone(),
                    ),
                    e,
                )
            })
            .collect::<BTreeMap<_, _>>();
        let missing = || String::from("资源目录发生变化，请重新打开工程");
        if by_id.len() != count {
            return Err(missing());
        }
        for (index, e) in self.entries.iter().enumerate() {
            let (pid, path) = if let Some((dir, path)) = map.get(&index) {
                (
                    next.project
                        .package(dir)
                        .map_err(|e| e.to_string())?
                        .info
                        .id
                        .clone(),
                    path.as_str(),
                )
            } else {
                (
                    self.project.packages[e.package].info.id.clone(),
                    e.path.as_str(),
                )
            };
            let remapped = by_id.remove(&(pid, e.id.clone())).ok_or_else(missing)?;
            if remapped.path != path
                || remapped.component != e.component
                || (!map.contains_key(&index) && remapped.name != e.name)
            {
                return Err(missing());
            }
            next.entries.push(remapped);
        }

        next.entries.extend(by_id.into_values());
        next.project.inherit_drafts(&self.project);
        self.project = next.project;
        self.entries = next.entries;
        self.folders = next.folders;
        self.filter("");
        Ok(())
    }
    pub fn create_directory(&mut self, dir: &str, input: &str) -> Result<(), String> {
        self.require_main()?;
        let path = input.trim().trim_matches('/');
        if path.is_empty()
            || path.split('/').any(|part| {
                part.is_empty()
                    || part.ends_with('.')
                    || part.ends_with(' ')
                    || part.contains(['\\', ':', '*', '?', '"', '<', '>', '|'])
                    || part.chars().any(char::is_control)
            })
        {
            return Err("请输入合法目录".into());
        }
        let current = self.checked_project()?;
        let package = current.package(dir).map_err(|e| e.to_string())?;
        let mut dest = package.dir().to_owned();
        for part in path.split('/') {
            dest.push(part);
            if dest.exists()
                && std::fs::symlink_metadata(&dest)
                    .map_err(|e| e.to_string())?
                    .file_type()
                    .is_symlink()
            {
                return Err("不支持符号链接".into());
            }
        }
        let (parent, name) = path.rsplit_once('/').unwrap_or(("", path));
        current
            .create_folder(dir, &format!("/{parent}"), name)
            .map_err(|e| e.to_string())?;
        self.refresh_added()?;
        self.closed.remove(dir);
        self.rebuild();
        Ok(())
    }
    pub fn trash_entries(&self) -> Vec<(String, String)> {
        let mut rows = Vec::new();
        if let Ok(entries) = std::fs::read_dir(self.project.root.join(".rea-trash")) {
            for entry in entries.flatten() {
                if !entry.file_type().is_ok_and(|t| t.is_dir()) {
                    continue;
                }
                let key = entry.file_name().to_string_lossy().to_string();
                if let Ok(name) = std::fs::read_to_string(entry.path().join("source.txt")) {
                    if !self.entries.iter().any(|e| e.path == name) {
                        rows.push((key, name));
                    }
                }
            }
        }
        rows.sort();
        rows
    }
    pub fn recover_resource(&mut self, token: &str) -> Result<usize, String> {
        self.require_main()?;
        let source = self
            .checked_project()?
            .recover_resource(token)
            .map_err(|e| e.to_string())?;
        self.refresh_added()?;
        let i = self
            .entries
            .iter()
            .position(|e| e.path == source)
            .ok_or("登记已恢复，请重新打开工程")?;
        self.fold_library(Some(i));
        Ok(i)
    }
    pub fn add_package(&mut self, name: &str) -> Result<(), String> {
        self.require_main()?;
        self.checked_project()?
            .create_package(name)
            .map_err(|e| e.to_string())?;
        self.refresh_added()
            .map_err(|e| format!("已新建包，刷新失败：{e}"))
    }
    pub fn require_main(&self) -> Result<(), String> {
        if self.project.branch.is_some() {
            return Err("该操作仅支持主干".into());
        }
        Ok(())
    }
    pub fn current_package(&self) -> Option<&str> {
        let e = &self.entries[self.doc()?.entry];
        Some(&self.project.packages[e.package].info.dir)
    }
    pub fn create_in(
        &mut self,
        dir: &str,
        folder: &str,
        name: &str,
        extension: Option<&str>,
        size: [i32; 2],
    ) -> Result<(), String> {
        if self.project.branch.is_some()
            && (!self.writable() || self.current_package() != Some(dir))
        {
            return Err("当前分支没有可写目标".into());
        }
        let current = self.checked_project()?;
        let package = current
            .packages
            .iter()
            .find(|p| p.info.dir == dir)
            .ok_or("请选择目标包")?;
        let report = current
            .create_component(dir, name, folder, size[0], size[1], extension)
            .map_err(|e| e.to_string())?;
        self.refresh_added()
            .map_err(|e| format!("已创建 {}，刷新失败：{e}", report.file))?;
        let index = self
            .entries
            .iter()
            .position(|e| {
                self.project.packages[e.package].info.id == package.info.id && e.id == report.id
            })
            .ok_or("已创建，请重新打开工程")?;
        self.open(index)?;
        self.fold_library(Some(index));
        Ok(())
    }
    pub fn import_asset(&mut self, dir: &str, source: PathBuf) -> Result<(), String> {
        self.import_with_id(dir, source).map(|_| ())
    }
    fn import_with_id(&mut self, dir: &str, source: PathBuf) -> Result<String, String> {
        use fgui_import::AssetKind::*;
        self.require_main()?;
        let project = self.checked_project()?;
        if !project.packages.iter().any(|p| p.info.dir == dir) {
            return Err("请选择目标包".into());
        }
        let ext = source
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        let kind = [Image, Font, Sound, Movieclip]
            .into_iter()
            .find(|k| k.allowed_ext().contains(&ext.as_str()))
            .ok_or("仅支持图片、字体、音频和 JTA 文件")?;
        let imported = fgui_import::import_checked(&fgui_import::ImportRequest {
            project: project.root.clone(),
            package: dir.into(),
            kind,
            source,
            path: "/".into(),
            name: None,
            exported: true,
            attrs: Default::default(),
        })
        .map_err(|e| e.to_string())?;
        self.refresh_added()
            .map_err(|e| format!("已导入 {}，刷新失败：{e}", imported.name))?;
        self.closed.remove(dir);
        self.rebuild();
        Ok(imported.id)
    }
    pub(super) fn branch_files(
        &self,
        package: &str,
        id: &str,
    ) -> Result<(String, Vec<u8>, Vec<u8>), String> {
        let current = self.checked_project()?;
        let pkg = current.package(package).map_err(|e| e.to_string())?;
        let res = pkg.resource_by_id(id).ok_or("资源已变化")?;
        if !res.branch_owned {
            return Err("该资源继承自主干".into());
        }
        let main = Project::open(&current.root).map_err(|e| e.to_string())?;
        let base = main.package(package).map_err(|e| e.to_string())?;
        let origin = base
            .resource_by_id(id)
            .filter(|v| v.kind == res.kind && v.path == res.path && v.name == res.name)
            .ok_or("此资源仅在分支存在")?;
        let read = |file: PathBuf, folder: &Path| -> Result<Vec<u8>, String> {
            let path = file.canonicalize().map_err(|e| e.to_string())?;
            if !path.starts_with(folder.canonicalize().map_err(|e| e.to_string())?)
                || !path
                    .metadata()
                    .is_ok_and(|v| v.is_file() && v.len() <= 16 * 1024 * 1024)
            {
                return Err("文件不在包内或超过 16 MiB".into());
            }
            std::fs::read(path).map_err(|e| e.to_string())
        };
        let a = read(base.resource_file(origin), base.dir())?;
        let b = read(
            pkg.resource_file(res),
            pkg.branch_dir().ok_or("分支目录无效")?,
        )?;
        Ok((res.name.clone(), a, b))
    }
    pub fn branch_lines(
        &self,
        package: &str,
        id: &str,
    ) -> Result<Vec<(usize, String, String)>, String> {
        let (name, a, b) = self.branch_files(package, id)?;
        if !name.ends_with(".xml") {
            return Err("仅 XML 支持逐行对照".into());
        }
        let a = std::str::from_utf8(&a).map_err(|e| e.to_string())?;
        let b = std::str::from_utf8(&b).map_err(|e| e.to_string())?;
        let mut left = a.split_inclusive('\n');
        let mut right = b.split_inclusive('\n');
        let mut result = Vec::new();
        let mut line = 0;
        loop {
            let x = left.next();
            let y = right.next();
            if x.is_none() && y.is_none() {
                break;
            }
            line += 1;
            if x == y {
                continue;
            }
            let index = x
                .unwrap_or_default()
                .chars()
                .zip(y.unwrap_or_default().chars())
                .take_while(|(a, b)| a == b)
                .count()
                .saturating_sub(22);
            let excerpt = |s: Option<&str>| match s {
                None => "（无此行）".to_owned(),
                Some(v) => {
                    let mut content = v
                        .chars()
                        .skip(index)
                        .take(130)
                        .collect::<String>()
                        .replace('\r', "␍")
                        .replace('\n', "↵");
                    if index > 0 {
                        content.insert(0, '…');
                    }
                    if v.chars().skip(index + 130).next().is_some() {
                        content.push('…');
                    }
                    content
                }
            };
            result.push((line, excerpt(x), excerpt(y)));
            if result.len() >= 100 {
                break;
            }
        }
        Ok(result)
    }
    pub fn branch_comparison(&self, package: &str, id: &str) -> Result<String, String> {
        let (name, a, b) = self.branch_files(package, id)?;
        if a == b {
            return Ok(format!("{} 与主干内容相同", name));
        }
        let offset = a
            .iter()
            .zip(&b)
            .position(|(x, y)| x != y)
            .unwrap_or(a.len().min(b.len()));
        let where_ = if name.ends_with(".xml") {
            format!(
                "第 {} 行",
                1 + a[..offset].iter().filter(|&&v| v == b'\n').count()
            )
        } else {
            format!("第 {} 字节", offset + 1)
        };
        Ok(format!(
            "{} · 主干 {} B，分支 {} B，首处差异：{where_}",
            name,
            a.len(),
            b.len()
        ))
    }
    /// A branch copy changes the on-disk identity of an inherited resource.
    /// Require a clean workspace with no open history before replacing its catalog.
    pub fn copy_to_branch(&mut self, package: &str, id: &str) -> Result<(), String> {
        if !self.tabs.is_empty() || self.any_dirty() {
            return Err("请先关闭分支窗口中的所有文档以保护撤销历史".into());
        }
        let project = self.checked_project()?;
        let branch = project.branch.as_deref().ok_or("请先打开目标分支")?;
        let pkg = project.package(package).map_err(|e| e.to_string())?;
        let res = pkg.resource_by_id(id).ok_or("资源已变化")?;
        if res.branch_owned || res.file.is_none() {
            return Err("资源已有分支副本或没有源文件".into());
        }
        let source = pkg.resource_file(res);
        let root = project.root.join(format!("assets_{branch}"));
        if !root.symlink_metadata().is_ok_and(|m| m.is_dir())
            || !source
                .canonicalize()
                .map_err(|e| e.to_string())?
                .starts_with(pkg.dir().canonicalize().map_err(|e| e.to_string())?)
        {
            return Err("资源路径异常".into());
        }
        let mut dest = root;
        for part in std::iter::once(pkg.info.dir.as_str())
            .chain(res.path.split('/').filter(|s| !s.is_empty()))
            .chain(std::iter::once(res.name.as_str()))
        {
            if part.is_empty() || matches!(part, "." | "..") || part.contains(['/', '\\', ':']) {
                return Err("分支资源路径无效".into());
            }
            dest.push(part);
            match dest.symlink_metadata() {
                Ok(m) if m.is_dir() => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                _ => return Err("分支目标已存在或路径异常".into()),
            }
        }
        project
            .copy_resource_to_branch(branch, package, id, false)
            .map_err(|e| e.to_string())?;
        self.refresh_library()
            .map_err(|e| format!("副本已创建，请重新打开分支：{e}"))?;
        Ok(())
    }
    pub fn publish_plan(&self, dir: &str) -> Result<(PathBuf, String), String> {
        let current = self.checked_project()?;
        if !current.packages.iter().any(|p| p.info.dir == dir) {
            return Err("请选择发布包".into());
        }
        Ok((current.root, dir.into()))
    }
}
// Publish definitions and atlases as a unit. Always reserve a new directory,
// never overwrite an existing build or leave partial files in its place.
pub fn publish_definition(root: &Path, dir: &str, parent: &Path) -> Result<PathBuf, String> {
    if dir.is_empty() || dir.starts_with('.') || dir.contains(['/', '\\', ':']) {
        return Err("无效包名".into());
    }
    let out = tempfile::Builder::new()
        .prefix("Definition-")
        .tempdir_in(parent)
        .map_err(|e| e.to_string())?;
    publish_into(root, dir, out.path(), false, None)?;
    Ok(out.keep())
}
pub fn publish_package(root: &Path, dir: &str, parent: &Path) -> Result<PathBuf, String> {
    if dir.is_empty() || dir.starts_with('.') || dir.contains(['/', '\\', ':']) {
        return Err("无效包名".into());
    }
    let temp = tempfile::Builder::new()
        .prefix(&format!("{dir}-"))
        .tempdir_in(parent)
        .map_err(|e| e.to_string())?;
    publish_into(root, dir, temp.path(), true, None)?;
    Ok(temp.keep())
}
pub fn publish_all(root: &Path, parent: &Path, atlas: bool) -> Result<PathBuf, String> {
    let project = Project::open(root).map_err(|e| e.to_string())?;
    if project.branch.is_some() || project.packages.is_empty() {
        return Err("需要主干工程和至少一个包".into());
    }
    let temp = tempfile::Builder::new()
        .prefix("FGUI-")
        .tempdir_in(parent)
        .map_err(|e| e.to_string())?;
    for pkg in &project.packages {
        let dir = &pkg.info.dir;
        if dir.is_empty() || dir.starts_with('.') || dir.contains(['/', '\\', ':']) {
            return Err("包名无效".into());
        }
        publish_into(root, dir, temp.path(), atlas, None).map_err(|e| format!("{dir}：{e}"))?;
    }
    Ok(temp.keep())
}
enum BranchOutput<'a> {
    Merged(&'a Project),
    Separate(&'a fgui_publish::branch::BranchPlan),
}

pub fn publish_separate(
    root: &Path,
    only: Option<&str>,
    parent: &Path,
    atlas: bool,
) -> Result<PathBuf, String> {
    let branches = fgui_model::branchedit::list_branches(root).map_err(|e| e.to_string())?;
    if branches.is_empty() {
        return Err("工程中没有可独立发布的分支".into());
    }
    let main = Project::open(root).map_err(|e| e.to_string())?;
    let temp = tempfile::Builder::new()
        .prefix("FGUI-separate-")
        .tempdir_in(parent)
        .map_err(|e| e.to_string())?;
    let mut count = 0;
    for pkg in &main.packages {
        let dir = &pkg.info.dir;
        if only.is_some_and(|name| name != dir) {
            continue;
        }
        if dir.is_empty() || dir.starts_with('.') || dir.contains(['/', '\\', ':']) {
            return Err("无效包名".into());
        }
        for branch in &branches {
            let base = root.join(format!("assets_{branch}"));
            let folder = base.join(dir);
            if !base.symlink_metadata().is_ok_and(|m| m.is_dir())
                || (folder.exists() && !folder.symlink_metadata().is_ok_and(|m| m.is_dir()))
                || folder
                    .join("package_branch.xml")
                    .symlink_metadata()
                    .is_ok_and(|m| !m.is_file())
            {
                return Err(format!("分支包目录异常：{branch}/{dir}"));
            }
        }
        let plan = fgui_publish::branch::discover(root, dir).map_err(|e| e.to_string())?;
        for item in &plan.items {
            let folder = root.join(format!("assets_{}", item.branch)).join(dir);
            if !item.file.is_file()
                || !item
                    .file
                    .canonicalize()
                    .map_err(|e| e.to_string())?
                    .starts_with(folder.canonicalize().map_err(|e| e.to_string())?)
            {
                return Err(format!(
                    "分支资源缺失或越界：{}/{dir}/{}",
                    item.branch, item.name
                ));
            }
        }
        publish_into(
            root,
            dir,
            temp.path(),
            atlas,
            Some(BranchOutput::Separate(&plan)),
        )
        .map_err(|e| format!("{dir}：{e}"))?;
        count += 1;
    }
    if count == 0 {
        return Err("没有可发布的包".into());
    }
    Ok(temp.keep())
}
pub fn publish_branch(
    root: &Path,
    branch: &str,
    only: Option<&str>,
    parent: &Path,
    atlas: bool,
) -> Result<PathBuf, String> {
    if !fgui_model::branchedit::list_branches(root)
        .map_err(|e| e.to_string())?
        .iter()
        .any(|name| name == branch)
    {
        return Err("发布分支已不存在".into());
    }
    let base = root.join(format!("assets_{branch}"));
    if !base.symlink_metadata().is_ok_and(|m| m.is_dir()) {
        return Err("分支目录异常".into());
    }
    let project = Project::open_branch(root, Some(branch)).map_err(|e| e.to_string())?;
    if project.branch.as_deref() != Some(branch) {
        return Err("分支读取失败".into());
    }
    let temp = tempfile::Builder::new()
        .prefix("FGUI-branch-")
        .tempdir_in(parent)
        .map_err(|e| e.to_string())?;
    let mut count = 0;
    for pkg in &project.packages {
        let dir = &pkg.info.dir;
        if only.is_some_and(|name| name != dir) {
            continue;
        }
        if dir.is_empty() || dir.starts_with('.') || dir.contains(['/', '\\', ':']) {
            return Err("无效包名".into());
        }
        let folder = base.join(dir);
        if folder.exists() && !folder.symlink_metadata().is_ok_and(|m| m.is_dir()) {
            return Err("分支包目录异常".into());
        }
        for res in pkg
            .info
            .resources
            .iter()
            .filter(|res| res.branch_owned && res.file.is_some())
        {
            let file = pkg.resource_file(res);
            if !file.is_file()
                || !file
                    .canonicalize()
                    .map_err(|e| e.to_string())?
                    .starts_with(folder.canonicalize().map_err(|e| e.to_string())?)
            {
                return Err(format!("分支资源缺失或越界：{dir}/{}", res.name));
            }
        }
        publish_into(
            root,
            dir,
            temp.path(),
            atlas,
            Some(BranchOutput::Merged(&project)),
        )
        .map_err(|e| format!("{branch}/{dir}：{e}"))?;
        count += 1;
    }
    if count == 0 {
        return Err("所选分支没有可发布的包".into());
    }
    Ok(temp.keep())
}
fn publish_into(
    root: &Path,
    dir: &str,
    destination: &Path,
    atlas_output: bool,
    overlay: Option<BranchOutput<'_>>,
) -> Result<(), String> {
    let meta = fgui_model::createproject::read_project_meta(root).ok();
    let cocos = meta
        .as_ref()
        .is_some_and(|m| m.project_type.eq_ignore_ascii_case("CocosCreator"));
    let out = destination.join(if cocos {
        format!("{dir}.bytes")
    } else {
        format!("{dir}_fui.bytes")
    });
    let scratch = if atlas_output {
        None
    } else {
        Some(tempfile::tempdir().map_err(|e| e.to_string())?)
    };
    let atlas = scratch
        .as_ref()
        .map_or(destination, |temp| temp.path())
        .join(format!("{dir}_atlas0.png"));
    fgui_publish::publish::from_xml(&fgui_publish::publish::Request {
        project: root,
        package: dir,
        baseline: None,
        from_scratch: true,
        out: &out,
        atlas_png: Some(&atlas),
        branches: None,
        branch_mode: overlay.as_ref().map(|o| match o {
            BranchOutput::Merged(_) => fgui_publish::branch::BranchMode::Merged,
            BranchOutput::Separate(_) => fgui_publish::branch::BranchMode::Separate,
        }),
        branch: match &overlay {
            Some(BranchOutput::Merged(p)) => p.branch.as_deref(),
            _ => None,
        },
        id_map: None,
        // Unity stores the unrotated dimensions, CocosCreator uses packed dimensions.
        rotated_wh: !meta
            .as_ref()
            .is_some_and(|m| m.project_type.eq_ignore_ascii_case("Unity")),
    })
    .map_err(|e| e.to_string())?;
    let bytes = std::fs::read(&out).map_err(|e| e.to_string())?;
    let decoded = fgui_publish::decode::decode(&bytes).map_err(|e| e.to_string())?;
    if overlay.is_none() && meta.is_some_and(|m| m.project_type.eq_ignore_ascii_case("Unity")) {
        fgui_publish::csharp::generate(root, dir, destination, &decoded)?;
    }
    if atlas_output {
        let main;
        let project = if let Some(BranchOutput::Merged(p)) = &overlay {
            *p
        } else {
            main = Project::open(root).map_err(|e| e.to_string())?;
            &main
        };
        let pkg = project.package(dir).map_err(|e| e.to_string())?;
        for item in decoded
            .items
            .iter()
            .filter(|item| matches!(item.type_id, 2 | 7))
        {
            let file = item.file.as_deref().ok_or("发布定义缺少外置文件名")?;
            if file.is_empty() || file.contains(['/', '\\', ':']) || file.starts_with('.') {
                return Err("外置文件名无效".into());
            }
            let id = item.id.as_deref().ok_or("外置资源缺少 ID")?;
            let (source, allowed) = if let (Some(BranchOutput::Separate(plan)), Some(branch)) =
                (&overlay, item.branch.as_deref())
            {
                let res = plan
                    .items
                    .iter()
                    .find(|i| i.branch == branch && i.id == id)
                    .ok_or_else(|| format!("找不到分支文件 {file}"))?;
                (
                    res.file.clone(),
                    root.join(format!("assets_{branch}")).join(dir),
                )
            } else {
                let resource = pkg
                    .resource_by_id(id)
                    .ok_or_else(|| format!("找不到外置文件 {file}"))?;
                let allowed = if resource.branch_owned {
                    pkg.branch_dir().ok_or("缺少分支包目录")?.to_path_buf()
                } else {
                    pkg.dir().to_path_buf()
                };
                (pkg.resource_file(resource), allowed)
            };
            if !source
                .canonicalize()
                .map_err(|e| e.to_string())?
                .starts_with(allowed.canonicalize().map_err(|e| e.to_string())?)
            {
                return Err("外置文件不在包内".into());
            }
            let target = destination.join(format!("{dir}_{file}"));
            let mut out = std::fs::OpenOptions::new()
                .create_new(true)
                .write(true)
                .open(&target)
                .map_err(|e| e.to_string())?;
            let mut input = std::fs::File::open(&source).map_err(|e| e.to_string())?;
            std::io::copy(&mut input, &mut out).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}
