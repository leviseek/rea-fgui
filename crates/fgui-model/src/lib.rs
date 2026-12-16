//! FGUI 工程模型：加载、查询、编辑、校验、引用分析。
//!
//! 设计原则：
//! - **写回保真**：未修改的属性按原始字节输出（依赖 `fgui-xml` 的 raw 保留），
//!   因此一次编辑只会在 diff 里出现被改的那几个属性；
//! - **事务化**：`apply` 先校验再落盘，`dry_run` 只报告不写；
//! - **无 GUI 依赖**：所有能力都可被 CLI / MCP / 未来的 Vue 外壳复用。

use fgui_xml::{normalize, parse, write_raw, Element, Node};
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::path::{Path, PathBuf};

mod atomic;
pub mod branchedit;
pub mod commands;
pub mod controlleredit;
pub mod createproject;
mod drafts;
pub mod fontedit;
mod groups;
pub mod journal;
pub mod listedit;
mod lock;
mod motion;
pub mod motion_path;
pub mod movieclipedit;
pub mod nodeedit;
pub mod packagebundle;
pub mod projectedit;
mod relations;
pub mod resourceedit;
pub mod structedit;
pub mod transitionedit;

pub use atomic::write_atomic;

pub use commands::{Command, CommandReport};
pub use fontedit::{FontEdit, FontFile, FontGlyph, FontSaveReport, FontState};
pub use listedit::{ListItemOp, ListItemReport};
pub use lock::ProjectLock;
pub use movieclipedit::{
    MovieclipEdit, MovieclipFile, MovieclipFrame, MovieclipSaveReport, MovieclipState,
};
pub use packagebundle::{BundleInfo, BundleResource, PackageExportReport, PackageImportReport};
pub use projectedit::{CreateComponentReport, CreatePackageReport};
pub use structedit::{next_element_id, StructOp, StructReport};

/// Official Transition XML stores a positive frameRate. The similarly named
/// fps attribute is not a timing override (verified against PublishHandler).
pub fn transition_frame_rate(raw: Option<&str>) -> i32 {
    raw.and_then(|v| v.trim().parse().ok())
        .filter(|&v| v > 0)
        .unwrap_or(24)
}

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug)]
pub enum Error {
    Io(String),
    Parse(String),
    NotFound(String),
    Invalid(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(m) => write!(f, "io: {m}"),
            Error::Parse(m) => write!(f, "parse: {m}"),
            Error::NotFound(m) => write!(f, "not found: {m}"),
            Error::Invalid(m) => write!(f, "invalid: {m}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e.to_string())
    }
}

impl From<fgui_xml::ParseError> for Error {
    fn from(e: fgui_xml::ParseError) -> Self {
        Error::Parse(e.to_string())
    }
}

// ---------------------------------------------------------------------------
// 资源与包
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub struct ResourceInfo {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub path: String,
    pub exported: bool,
    /// 缩放方式：`9grid` / `tile` / null
    pub scale: Option<String>,
    /// 九宫格切片：x,y,w,h（源图像素坐标）
    pub scale9: Option<[i32; 4]>,
    /// package.xml 里记录的显示宽高（SVG 等无像素尺寸的资源靠它）
    pub width: Option<i32>,
    pub height: Option<i32>,
    /// spine/dragonbones 的依赖资源 id（atlas/texture JSON/PNG）
    pub require: Vec<String>,
    /// spine/dragonbones 的 atlas 名前缀
    pub atlas_names: Option<String>,
    /// spine/dragonbones 的 pivot（`x,y`，Spine 坐标）
    pub anchor: Option<String>,
    /// 相对工程根的磁盘路径（仅 component/image 等有实体文件的类型）
    pub file: Option<String>,
    pub file_exists: bool,
    /// 当前视图是否来自分支副本（`assets_<branch>/<pkg>`）。
    #[serde(skip)]
    pub branch_owned: bool,
    /// 分支包里的资源 id（主干被覆盖时与 `id` 不同）。
    #[serde(skip)]
    pub branch_id: Option<String>,
    /// 分支视图下的实体文件（指向 `assets_<branch>`）；主干资源为 None。
    #[serde(skip)]
    pub file_override: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PackageInfo {
    pub id: String,
    pub dir: String,
    pub resources: Vec<ResourceInfo>,
}

pub struct Package {
    pub info: PackageInfo,
    dir: PathBuf,
    /// 该包在活跃分支下的目录（`assets_<branch>/<pkg>`）；没有分支副本时为 None。
    branch_dir: Option<PathBuf>,
    by_id: HashMap<String, usize>,
    by_name: HashMap<String, usize>,
}

fn has_resource_file(kind: &str) -> bool {
    matches!(
        kind,
        "component" | "image" | "font" | "sound" | "movieclip" | "atlas" | "spine" | "dragonbones"
    )
}

fn parse_resource(
    project_root: &Path,
    base_dir: &Path,
    res: &Element,
    branch: bool,
) -> ResourceInfo {
    let rid = res.attr("id").unwrap_or_default().to_string();
    let name = res.attr("name").unwrap_or_default().to_string();
    let path = res.attr("path").unwrap_or("/").to_string();
    let kind = res.name.clone();
    let rel = format!("{}{}", path.trim_start_matches('/'), name);
    let file_abs = base_dir.join(path.trim_start_matches('/')).join(&name);
    let has_file = has_resource_file(&kind);
    let file = if has_file {
        Some(
            file_abs
                .strip_prefix(project_root)
                .map(|p| p.to_string_lossy().replace('\\', "/"))
                .unwrap_or_else(|_| rel.clone()),
        )
    } else {
        None
    };
    let scale = res.attr("scale").map(|s| s.to_string());
    let scale9 = res.attr("scale9grid").and_then(|v| {
        let nums: Vec<i32> = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
        if nums.len() == 4 {
            Some([nums[0], nums[1], nums[2], nums[3]])
        } else {
            None
        }
    });
    let width = res.attr("width").and_then(|v| v.trim().parse().ok());
    let height = res.attr("height").and_then(|v| v.trim().parse().ok());
    ResourceInfo {
        id: rid,
        name,
        kind,
        path,
        scale,
        scale9,
        width,
        height,
        exported: res.attr("exported") == Some("true"),
        require: res
            .attr("require")
            .map(|v| {
                v.split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default(),
        atlas_names: res.attr("atlasNames").map(str::to_string),
        anchor: res.attr("anchor").map(str::to_string),
        file,
        file_exists: if has_file { file_abs.exists() } else { true },
        branch_owned: false,
        branch_id: None,
        file_override: if branch && has_file {
            Some(file_abs)
        } else {
            None
        },
    }
}

fn load_package_resources(project_root: &Path, dir: &Path) -> Result<(String, Vec<ResourceInfo>)> {
    let pkg_file = dir.join("package.xml");
    let text = std::fs::read_to_string(&pkg_file)?;
    let doc = parse(&text)?;
    let id = doc.root.attr("id").unwrap_or_default().to_string();
    let resources = doc
        .root
        .elems()
        .flat_map(|e| e.elems())
        .map(|res| parse_resource(project_root, dir, res, false))
        .collect();
    Ok((id, resources))
}

fn build_resource_maps(
    resources: &[ResourceInfo],
) -> (HashMap<String, usize>, HashMap<String, usize>) {
    let mut by_id = HashMap::new();
    let mut by_name = HashMap::new();
    for (i, r) in resources.iter().enumerate() {
        by_id.insert(r.id.clone(), i);
        by_name.insert(r.name.clone(), i);
        if let Some(stem) = r.name.rsplit_once('.').map(|(s, _)| s) {
            by_name.entry(stem.to_string()).or_insert(i);
        }
    }
    (by_id, by_name)
}

fn merge_branch_resource(main: &mut ResourceInfo, branch: ResourceInfo, has_exported: bool) {
    if has_exported {
        main.exported = branch.exported;
    }
    if branch.scale.is_some() {
        main.scale = branch.scale;
    }
    if branch.scale9.is_some() {
        main.scale9 = branch.scale9;
    }
    if branch.width.is_some() {
        main.width = branch.width;
    }
    if branch.height.is_some() {
        main.height = branch.height;
    }
    if !branch.require.is_empty() {
        main.require = branch.require;
    }
    if branch.atlas_names.is_some() {
        main.atlas_names = branch.atlas_names;
    }
    if branch.anchor.is_some() {
        main.anchor = branch.anchor;
    }
    main.file = branch.file;
    main.file_exists = branch.file_exists;
    main.file_override = branch.file_override;
    main.branch_owned = true;
    main.branch_id = branch.branch_id.or(Some(branch.id));
}

impl Package {
    fn load(project_root: &Path, dir: &Path) -> Result<Package> {
        let (id, resources) = load_package_resources(project_root, dir)?;
        let (by_id, by_name) = build_resource_maps(&resources);
        let dir_name = dir
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        Ok(Package {
            info: PackageInfo {
                id,
                dir: dir_name,
                resources,
            },
            dir: dir.to_path_buf(),
            branch_dir: None,
            by_id,
            by_name,
        })
    }

    /// 把 `assets_<branch>/<pkg>/package_branch.xml` 叠到主干视图上。
    ///
    /// 官方分支按 **类型 + path + name** 与主干建立弱映射：分支资源覆盖同名主干
    /// 资源的元数据与实体文件，但视图里继续使用主干 id，这样主干组件里的 `src`
    /// 不需要改写；分支自己的 id 作为别名保留（分支组件 XML 可能引用它）。
    fn apply_branch(&mut self, project_root: &Path, branch_dir: &Path) -> Result<()> {
        let file = branch_dir.join("package_branch.xml");
        if !file.is_file() {
            self.branch_dir = None;
            return Ok(());
        }
        let text = std::fs::read_to_string(&file)?;
        let doc = parse(&text)?;
        if doc.root.name != "branchDescription" {
            return Err(Error::Invalid(format!(
                "{} 根节点不是 branchDescription",
                file.display()
            )));
        }
        let mut main_by_key: HashMap<(String, String, String), usize> = HashMap::new();
        for (i, r) in self.info.resources.iter().enumerate() {
            main_by_key.insert((r.kind.clone(), r.path.clone(), r.name.clone()), i);
        }
        let mut aliases: Vec<(String, usize)> = Vec::new();
        for res in doc.root.elems().flat_map(|e| e.elems()) {
            let branch = parse_resource(project_root, branch_dir, res, true);
            let key = (
                branch.kind.clone(),
                branch.path.clone(),
                branch.name.clone(),
            );
            if let Some(&idx) = main_by_key.get(&key) {
                let branch_id = branch.id.clone();
                let has_exported = res.attr("exported").is_some();
                merge_branch_resource(&mut self.info.resources[idx], branch, has_exported);
                aliases.push((branch_id, idx));
            } else {
                let mut branch = branch;
                branch.branch_owned = true;
                branch.branch_id = Some(branch.id.clone());
                let idx = self.info.resources.len();
                aliases.push((branch.id.clone(), idx));
                self.info.resources.push(branch);
            }
        }
        let (mut by_id, by_name) = build_resource_maps(&self.info.resources);
        for (id, idx) in aliases {
            by_id.insert(id, idx);
        }
        self.by_id = by_id;
        self.by_name = by_name;
        self.branch_dir = Some(branch_dir.to_path_buf());
        Ok(())
    }

    /// 活跃分支目录（存在 `package_branch.xml` 时）。
    pub fn branch_dir(&self) -> Option<&Path> {
        self.branch_dir.as_deref()
    }

    /// `package_branch.xml` 的磁盘路径。
    pub fn branch_package_file(&self) -> Option<PathBuf> {
        self.branch_dir
            .as_ref()
            .map(|d| d.join("package_branch.xml"))
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn resource_by_id(&self, id: &str) -> Option<&ResourceInfo> {
        self.by_id.get(id).map(|i| &self.info.resources[*i])
    }

    pub fn resource_by_name(&self, name: &str) -> Option<&ResourceInfo> {
        self.by_name.get(name).map(|i| &self.info.resources[*i])
    }

    /// 资源 → 磁盘路径；`key` 可以是 id 或文件名。
    pub fn resource_path(&self, key: &str) -> Result<PathBuf> {
        let res = self
            .resource_by_id(key)
            .or_else(|| self.resource_by_name(key))
            .ok_or_else(|| Error::NotFound(format!("{} 中的资源 {key}", self.info.dir)))?;
        let path = self.resource_file(res);
        if !path.is_file() {
            return Err(Error::NotFound(format!("资源文件 {}", path.display())));
        }
        Ok(path)
    }

    pub fn resource_file(&self, res: &ResourceInfo) -> PathBuf {
        if let Some(path) = &res.file_override {
            return path.clone();
        }
        self.dir
            .join(res.path.trim_start_matches('/'))
            .join(&res.name)
    }

    /// 包内实际存在的文件夹（含没有任何资源的空目录）。
    /// FGUI 的文件夹就是磁盘目录，package.xml 不登记空目录。
    /// 分支视图把 `assets_<branch>/<pkg>` 的目录也并进来（分支文件夹同样可浏览）。
    pub fn folders(&self) -> Result<Vec<String>> {
        let mut out = Vec::new();
        walk_folders(&self.dir, Path::new(""), &mut out)?;
        if let Some(branch) = &self.branch_dir {
            walk_folders(branch, Path::new(""), &mut out)?;
        }
        out.sort();
        out.dedup();
        Ok(out)
    }
}

fn walk_folders(base: &Path, rel: &Path, out: &mut Vec<String>) -> Result<()> {
    for entry in std::fs::read_dir(base.join(rel))? {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }
        let next = rel.join(entry.file_name());
        let mut folder = String::from("/");
        folder.push_str(&next.to_string_lossy().replace('\\', "/"));
        folder.push('/');
        out.push(folder);
        walk_folders(base, &next, out)?;
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// 工程
// ---------------------------------------------------------------------------

pub struct Project {
    overlays: BTreeMap<PathBuf, std::sync::Arc<str>>,
    pub root: PathBuf,
    pub packages: Vec<Package>,
    /// 当前活跃分支（None = 主干）。分支视图会叠加 `package_branch.xml`。
    pub branch: Option<String>,
    /// 编辑日志目录；None = 默认（`REA_JOURNAL_DIR` / `%USERPROFILE%/.rea/journal`）
    pub journal_dir: Option<PathBuf>,
    by_dir: HashMap<String, usize>,
    by_id: HashMap<String, usize>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RefHit {
    pub package: String,
    pub component: String,
    pub element_id: String,
    pub element_name: String,
    pub attr: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Issue {
    pub level: String,
    pub kind: String,
    pub package: String,
    pub component: String,
    pub element: String,
    pub message: String,
}

impl Project {
    /// 组件渲染用 JSON：补上 src 资源的九宫格信息（元素自身属性优先）。
    pub fn component_json(&self, pkg: &Package, comp: &Component) -> serde_json::Value {
        self.component_json_with_pages(pkg, comp, &comp.controller_pages())
    }

    /// 指定控制器页（name -> page id）的组件 JSON。页 id 是 `pages` 列表里偶数位
    /// （`pages="0,a,1,b"` => id 0/1，名字 a/b）；gearDisplay 按这份页状态算可见性。
    pub fn component_json_with_pages(
        &self,
        pkg: &Package,
        comp: &Component,
        pages: &BTreeMap<String, String>,
    ) -> serde_json::Value {
        let mut json = comp.json_with_pages(pages);
        if let Some(elements) = json.get_mut("elements").and_then(|v| v.as_array_mut()) {
            for e in elements.iter_mut() {
                if e.get("kind").and_then(|k| k.as_str()) != Some("image") {
                    continue;
                }
                let src = e
                    .get("attrs")
                    .and_then(|a| a.get("src"))
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string());
                let Some(src) = src else { continue };
                let owner = e
                    .get("attrs")
                    .and_then(|a| a.get("pkg"))
                    .and_then(|v| v.as_str())
                    .and_then(|id| self.package_by_id(id))
                    .unwrap_or(pkg);
                if let Some(res) = owner.resource_by_id(&src) {
                    e["nine"] = serde_json::json!({
                        "scale": res.scale,
                        "grid": res.scale9,
                        "resW": res.width,
                        "resH": res.height,
                    });
                }
            }
        }
        json
    }

    /// 工程概览（MCP 与 HTTP 共用，避免两套口径）。
    pub fn info_json(&self) -> serde_json::Value {
        let issues = self.validate();
        let errors = issues.iter().filter(|i| i.level == "error").count();
        let mut packages = serde_json::Map::new();
        for pkg in &self.packages {
            let mut kinds = BTreeMap::new();
            for r in &pkg.info.resources {
                *kinds.entry(r.kind.clone()).or_insert(0) += 1;
            }
            packages.insert(
                pkg.info.dir.clone(),
                serde_json::json!({
                    "id": pkg.info.id,
                    "resources": pkg.info.resources.len(),
                    "kinds": kinds,
                }),
            );
        }
        serde_json::json!({
            "root": self.root.display().to_string(),
            "branch": self.branch,
            "branches": crate::branchedit::list_branches(&self.root).unwrap_or_default(),
            "packages": packages,
            "validation": { "errors": errors, "total": issues.len() },
        })
    }

    pub fn resources_json(&self, package: Option<&str>, kind: Option<&str>) -> serde_json::Value {
        let mut out = Vec::new();
        let mut folders = Vec::new();
        for pkg in &self.packages {
            if let Some(filter) = package {
                if pkg.info.dir != filter && pkg.info.id != filter {
                    continue;
                }
            }
            for path in pkg.folders().unwrap_or_default() {
                folders.push(serde_json::json!({
                    "package": pkg.info.dir,
                    "path": path,
                }));
            }
            for r in &pkg.info.resources {
                if let Some(k) = kind {
                    if r.kind != k {
                        continue;
                    }
                }
                out.push(serde_json::json!({
                    "package": pkg.info.dir,
                    "id": r.id,
                    "name": r.name,
                    "kind": r.kind,
                    "path": r.path,
                    "exported": r.exported,
                    "file": r.file,
                    "exists": r.file_exists,
                    "width": r.width,
                    "height": r.height,
                    "scale": r.scale,
                    "scale9": r.scale9,
                    "require": r.require,
                    "atlasNames": r.atlas_names,
                    "anchor": r.anchor,
                    "branchOwned": r.branch_owned,
                    "branchId": r.branch_id,
                }));
            }
        }
        serde_json::json!({ "count": out.len(), "resources": out, "folders": folders })
    }

    pub fn validate_json(&self) -> serde_json::Value {
        let issues = self.validate();
        let errors = issues.iter().filter(|i| i.level == "error").count();
        serde_json::json!({ "errors": errors, "total": issues.len(), "issues": issues })
    }

    pub fn open(path: &Path) -> Result<Project> {
        Self::open_branch(path, None)
    }

    /// 打开工程；`branch` 非空时叠加 `assets_<branch>` 下的分支副本。
    ///
    /// 分支 = 对主干的**部分替换**：分支包 `package_branch.xml` 里出现的资源按
    /// 类型 + path + name 覆盖主干同名资源的元数据与实体文件，未出现的继续用主干。
    pub fn open_branch(path: &Path, branch: Option<&str>) -> Result<Project> {
        let root = if path.is_dir() {
            path.to_path_buf()
        } else {
            path.parent().unwrap_or(path).to_path_buf()
        };
        let assets = root.join("assets");
        if !assets.is_dir() {
            return Err(Error::NotFound(format!(
                "{} 下没有 assets/ 目录（不是 FGUI 工程？）",
                root.display()
            )));
        }
        let mut packages = Vec::new();
        let mut entries: Vec<PathBuf> = std::fs::read_dir(&assets)?
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_dir() && p.join("package.xml").is_file())
            .collect();
        entries.sort();
        for dir in entries {
            packages.push(Package::load(&root, &dir)?);
        }
        let branch = branch
            .map(str::trim)
            .filter(|b| !b.is_empty())
            .filter(|b| root.join(format!("assets_{b}")).is_dir())
            .map(str::to_string);
        if let Some(name) = &branch {
            let branch_root = root.join(format!("assets_{name}"));
            for pkg in &mut packages {
                let dir = branch_root.join(&pkg.info.dir);
                if dir.join("package_branch.xml").is_file() {
                    pkg.apply_branch(&root, &dir)?;
                }
            }
        }
        let by_dir = packages
            .iter()
            .enumerate()
            .map(|(i, p)| (p.info.dir.clone(), i))
            .collect();
        let by_id = packages
            .iter()
            .enumerate()
            .map(|(i, p)| (p.info.id.clone(), i))
            .collect();
        Ok(Project {
            root,
            packages,
            branch,
            journal_dir: None,
            overlays: Default::default(),
            by_dir,
            by_id,
        })
    }

    /// 指定编辑日志目录（测试与多工程隔离用）；不调用则走默认目录。
    pub fn with_journal_dir(mut self, dir: impl Into<PathBuf>) -> Self {
        self.journal_dir = Some(dir.into());
        self
    }

    pub fn package(&self, key: &str) -> Result<&Package> {
        self.by_dir
            .get(key)
            .or_else(|| self.by_id.get(key))
            .map(|i| &self.packages[*i])
            .ok_or_else(|| Error::NotFound(format!("包 {key}")))
    }

    pub fn package_by_id(&self, id: &str) -> Option<&Package> {
        self.by_id.get(id).map(|i| &self.packages[*i])
    }

    pub fn component_path(&self, pkg: &Package, key: &str) -> Result<(String, PathBuf)> {
        let res = pkg
            .resource_by_name(key)
            .or_else(|| pkg.resource_by_id(key))
            // 声明名与磁盘名大小写不一致的工程（Builder 的 HotKeyDefinePanel 声明成
            // `HotkeyDefinePanel.xml`、磁盘是 `HotKeyDefinePanel.xml`）：资源名按
            // ASCII 大小写不敏感回退一次，官方编辑器也认。找不到再报错。
            .or_else(|| {
                pkg.info
                    .resources
                    .iter()
                    .find(|r| r.name.eq_ignore_ascii_case(key))
            })
            .ok_or_else(|| Error::NotFound(format!("{} 中的资源 {key}", pkg.info.dir)))?;
        if res.kind != "component" {
            return Err(Error::Invalid(format!("{key} 不是组件（{}）", res.kind)));
        }
        let mut path = pkg.resource_file(res);
        if !path.is_file() {
            // 资源登记名与磁盘文件名大小写不一致时，按同目录的文件系统实际名回退。
            if let Some(actual) = case_insensitive_file(&path) {
                path = actual;
            }
        }
        if !path.is_file() {
            return Err(Error::NotFound(format!("组件文件 {}", path.display())));
        }
        Ok((res.name.clone(), path))
    }

    /// 从同一份字节生成组件和 apply_commands_checked 的并发校验值。
    pub fn load_component_snapshot(
        &self,
        pkg: &Package,
        key: &str,
    ) -> Result<(Component, BTreeMap<String, String>)> {
        let (name, path) = self.component_path(pkg, key)?;
        let text = self.component_text(&path)?;
        let relative = path
            .strip_prefix(&self.root)
            .map_err(|_| Error::Invalid("组件不在工程内".into()))?;
        let files = BTreeMap::from([(
            relative.to_string_lossy().replace('\\', "/"),
            journal::fnv_hex(text.as_bytes()),
        )]);
        Ok((self.parse_component(pkg, name, path, &text)?, files))
    }

    pub fn load_component(&self, pkg: &Package, key: &str) -> Result<Component> {
        let (name, path) = self.component_path(pkg, key)?;
        let text = self.component_text(&path)?;
        self.parse_component(pkg, name, path, &text)
    }

    fn parse_component(
        &self,
        pkg: &Package,
        name: String,
        path: PathBuf,
        text: &str,
    ) -> Result<Component> {
        let doc = parse(text).map_err(|e| Error::Parse(format!("{}: {e}", path.display())))?;
        Ok(Component {
            package: pkg.info.dir.clone(),
            name,
            path,
            doc,
        })
    }

    /// 组件 XML 迭代器：返回 (包, 组件名, 路径)
    pub fn component_files(&self) -> Vec<(&Package, String, PathBuf)> {
        let mut out = Vec::new();
        for pkg in &self.packages {
            for res in pkg.info.resources.iter().filter(|r| r.kind == "component") {
                out.push((pkg, res.name.clone(), pkg.resource_file(res)));
            }
        }
        out
    }

    pub fn find_refs(&self, package: &str, resource: &str) -> Result<Vec<RefHit>> {
        let pkg = self.package(package)?;
        let res = pkg
            .resource_by_name(resource)
            .or_else(|| pkg.resource_by_id(resource))
            .ok_or_else(|| Error::NotFound(format!("{} 中的资源 {resource}", pkg.info.dir)))?;
        let mut hits = Vec::new();
        for (owner, cname, path) in self.component_files() {
            let Ok(text) = self.component_text(&path) else {
                continue;
            };
            let Ok(doc) = parse(&text) else { continue };
            visit_elements(&doc.root, &mut |e| {
                if e.attr("src") == Some(res.id.as_str())
                    && e.attr("pkg")
                        .filter(|id| !id.is_empty())
                        .unwrap_or(&owner.info.id)
                        == pkg.info.id
                {
                    hits.push(RefHit {
                        package: owner.info.dir.clone(),
                        component: cname.clone(),
                        element_id: e.attr("id").unwrap_or_default().to_string(),
                        element_name: e.attr("name").unwrap_or_default().to_string(),
                        attr: "src".into(),
                        value: res.id.clone(),
                    });
                }
                if let Some(url) = e.attr("url") {
                    if let Some((pid, rid)) = split_ui_url(url) {
                        if rid == res.id && pid == pkg.info.id {
                            hits.push(RefHit {
                                package: owner.info.dir.clone(),
                                component: cname.clone(),
                                element_id: e.attr("id").unwrap_or_default().to_string(),
                                element_name: e.attr("name").unwrap_or_default().to_string(),
                                attr: "url".into(),
                                value: url.to_string(),
                            });
                        }
                    }
                }
            });
        }
        Ok(hits)
    }

    /// 生成 TS/业务代码常见的扁平清单（元素 id + 名称 + 类型）
    pub fn validate(&self) -> Vec<Issue> {
        let mut issues = Vec::new();
        for pkg in &self.packages {
            for res in &pkg.info.resources {
                if res.kind != "component" && !res.file_exists {
                    issues.push(Issue {
                        level: "error".into(),
                        kind: "missing_file".into(),
                        package: pkg.info.dir.clone(),
                        component: String::new(),
                        element: res.name.clone(),
                        message: format!("资源文件缺失：{}", res.file.clone().unwrap_or_default()),
                    });
                }
            }
        }
        for (pkg, cname, path) in self.component_files() {
            let Ok(text) = self.component_text(&path) else {
                continue;
            };
            let Ok(doc) = parse(&text) else {
                issues.push(Issue {
                    level: "error".into(),
                    kind: "parse_error".into(),
                    package: pkg.info.dir.clone(),
                    component: cname,
                    element: String::new(),
                    message: format!("XML 解析失败：{}", path.display()),
                });
                continue;
            };
            if let Some(ext) = doc.root.attr("extention") {
                const KNOWN: [&str; 6] = [
                    "Button",
                    "Label",
                    "ComboBox",
                    "ProgressBar",
                    "Slider",
                    "ScrollBar",
                ];
                if !KNOWN.contains(&ext) {
                    issues.push(Issue {
                        level: "error".into(),
                        kind: "unknown_extension".into(),
                        package: pkg.info.dir.clone(),
                        component: cname.clone(),
                        element: String::new(),
                        message: format!(
                            "未知组件扩展 extention=\"{ext}\"；FGUI 仅支持 Button/Label/ComboBox/ProgressBar/Slider/ScrollBar（自定义扩展用 customExtention）"
                        ),
                    });
                }
            }
            let controllers = controller_page_counts(&doc);
            let component_for_issue = cname.clone();
            let mut child_controllers: HashMap<String, HashMap<String, usize>> = HashMap::new();
            visit_elements(&doc.root, &mut |e| {
                if e.name == "component" {
                    if let (Some(src), Some(spec)) = (e.attr("src"), e.attr("controller")) {
                        let child_pkg = e
                            .attr("pkg")
                            .and_then(|p| self.package_by_id(p))
                            .unwrap_or(pkg);
                        if let Some(res) = child_pkg.resource_by_id(src) {
                            if res.kind == "component" {
                                let key = format!("{}/{}", child_pkg.info.id, res.id);
                                let child = child_controllers.entry(key).or_insert_with(|| {
                                    self.component_text(&child_pkg.resource_file(res))
                                        .ok()
                                        .and_then(|t| parse(&t).ok())
                                        .map(|d| controller_page_counts(&d))
                                        .unwrap_or_default()
                                });
                                let parts: Vec<&str> = spec.split(',').map(str::trim).collect();
                                if parts.len().is_multiple_of(2) {
                                    for pair in parts.as_chunks::<2>().0 {
                                        let (name, page) = (pair[0], pair[1]);
                                        match child.get(name) {
                                            None => issues.push(Issue {
                                                level: "warning".into(),
                                                kind: "unknown_controller".into(),
                                                package: pkg.info.dir.clone(),
                                                component: component_for_issue.clone(),
                                                element: e
                                                    .attr("id")
                                                    .unwrap_or_default()
                                                    .to_string(),
                                                message: format!(
                                                    "组件实例引用了子组件不存在的控制器 \"{name}\""
                                                ),
                                            }),
                                            Some(&page_count) => {
                                                if let Ok(page) = page.parse::<usize>() {
                                                    if page >= page_count {
                                                        issues.push(Issue {
                                                            level: "warning".into(),
                                                            kind: "invalid_controller_page".into(),
                                                            package: pkg.info.dir.clone(),
                                                            component: component_for_issue.clone(),
                                                            element: e.attr("id").unwrap_or_default().to_string(),
                                                            message: format!(
                                                                "组件实例控制器 \"{name}\" 页码 {page} 超出 {page_count} 页"
                                                            ),
                                                        });
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                if e.name.starts_with("gear") {
                    if let Some(controller) = e.attr("controller") {
                        match controllers.get(controller) {
                            None => issues.push(Issue {
                                level: "warning".into(),
                                kind: "unknown_controller".into(),
                                package: pkg.info.dir.clone(),
                                component: component_for_issue.clone(),
                                element: e.attr("id").unwrap_or_default().to_string(),
                                message: format!(
                                    "{} 引用了不存在的控制器 \"{controller}\"",
                                    e.name
                                ),
                            }),
                            Some(&page_count) => {
                                if let Some(pages) = e.attr("pages") {
                                    if pages
                                        .split(',')
                                        .filter_map(|p| p.trim().parse::<usize>().ok())
                                        .any(|p| p >= page_count)
                                    {
                                        issues.push(Issue {
                                            level: "warning".into(),
                                            kind: "invalid_controller_page".into(),
                                            package: pkg.info.dir.clone(),
                                            component: component_for_issue.clone(),
                                            element: e.attr("id").unwrap_or_default().to_string(),
                                            message: format!(
                                                "{} 的 pages=\"{pages}\" 超出控制器 \"{controller}\" 的 {page_count} 页",
                                                e.name
                                            ),
                                        });
                                    }
                                }
                            }
                        }
                    }
                }
                if e.name == "list" {
                    if let Some(controller) = e.attr("selectionController") {
                        if !controllers.contains_key(controller) {
                            issues.push(Issue {
                                level: "warning".into(),
                                kind: "unknown_controller".into(),
                                package: pkg.info.dir.clone(),
                                component: component_for_issue.clone(),
                                element: e.attr("id").unwrap_or_default().to_string(),
                                message: format!(
                                    "list selectionController 引用了不存在的控制器 \"{controller}\""
                                ),
                            });
                        }
                    }
                }
            });
            let mut ids: HashMap<String, usize> = HashMap::new();
            visit_elements(&doc.root, &mut |e| {
                if let Some(id) = e.attr("id") {
                    *ids.entry(id.to_string()).or_insert(0) += 1;
                }
                if let Some(src) = e.attr("src") {
                    let target_pkg = e
                        .attr("pkg")
                        .and_then(|p| self.package_by_id(p))
                        .or(Some(pkg));
                    let known = target_pkg
                        .map(|p| p.resource_by_id(src).is_some())
                        .unwrap_or(false);
                    if !known {
                        issues.push(Issue {
                            level: "error".into(),
                            kind: "unknown_src".into(),
                            package: pkg.info.dir.clone(),
                            component: cname.clone(),
                            element: e.attr("id").unwrap_or_default().to_string(),
                            message: format!("src=\"{src}\" 在包中不存在"),
                        });
                    }
                }
                if let Some(url) = e.attr("url") {
                    if url.starts_with("ui://") {
                        match split_ui_url(url) {
                            None => issues.push(Issue {
                                level: "error".into(),
                                kind: "bad_url".into(),
                                package: pkg.info.dir.clone(),
                                component: cname.clone(),
                                element: e.attr("id").unwrap_or_default().to_string(),
                                message: format!("url 格式不正确（包 id 需 8 位）：{url}"),
                            }),
                            Some((pid, rid)) => {
                                let ok = self
                                    .package_by_id(pid)
                                    .map(|p| p.resource_by_id(rid).is_some())
                                    .unwrap_or(false);
                                if !ok {
                                    issues.push(Issue {
                                        level: "error".into(),
                                        kind: "unknown_url".into(),
                                        package: pkg.info.dir.clone(),
                                        component: cname.clone(),
                                        element: e.attr("id").unwrap_or_default().to_string(),
                                        message: format!(
                                            "url 指向不存在的资源：{url}（包 {pid} / 资源 {rid}）"
                                        ),
                                    });
                                }
                            }
                        }
                    }
                }
            });
            for (id, n) in ids.iter().filter(|(_, n)| **n > 1) {
                issues.push(Issue {
                    level: "error".into(),
                    kind: "duplicate_id".into(),
                    package: pkg.info.dir.clone(),
                    component: cname.clone(),
                    element: id.clone(),
                    message: format!("元素 id 重复 {n} 次"),
                });
            }
        }
        issues
    }
}

// ---------------------------------------------------------------------------
// 组件
// ---------------------------------------------------------------------------

pub struct Component {
    pub package: String,
    pub name: String,
    pub path: PathBuf,
    pub doc: fgui_xml::Document,
}

#[derive(Debug, Clone, Serialize)]
pub struct ElementInfo {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub attrs: BTreeMap<String, String>,
    pub depth: usize,
}

impl Component {
    pub fn elements(&self) -> Vec<ElementInfo> {
        let mut out = Vec::new();
        walk(&self.doc.root, 0, &mut out);
        out
    }

    /// displayList 下的元素（按声明顺序、深度优先），不含 displayList/controller 等结构节点。
    pub fn display_elements(&self) -> Vec<ElementInfo> {
        let mut out = Vec::new();
        if let Some(dl) = self.doc.root.elems().find(|e| e.name == "displayList") {
            for c in dl.elems() {
                walk(c, 1, &mut out);
            }
        }
        out
    }

    pub fn controllers(&self) -> Vec<BTreeMap<String, String>> {
        self.doc
            .root
            .elems()
            .filter(|e| e.name == "controller")
            .map(|e| {
                e.attrs
                    .iter()
                    .map(|a| (a.name.clone(), a.value.clone()))
                    .collect()
            })
            .collect()
    }

    pub fn element(&self, key: &str) -> Result<&Element> {
        if key.is_empty() {
            return Ok(&self.doc.root);
        }
        let mut hits = Vec::new();
        find(&self.doc.root, key, &mut hits);
        match hits.len() {
            0 => Err(Error::NotFound(format!("元素 {key}"))),
            1 => Ok(hits[0]),
            n => Err(Error::Invalid(format!(
                "元素 {key} 命中 {n} 个（id 重复？）"
            ))),
        }
    }

    pub fn element_mut(&mut self, key: &str) -> Result<&mut Element> {
        if key.is_empty() {
            return Ok(&mut self.doc.root);
        }
        let mut count = 0;
        count_matches(&self.doc.root, key, &mut count);
        if count == 0 {
            return Err(Error::NotFound(format!("元素 {key}")));
        }
        if count > 1 {
            return Err(Error::Invalid(format!("元素 {key} 命中 {count} 个")));
        }
        Ok(find_mut(&mut self.doc.root, key).expect("counted"))
    }

    /// 控制器名 → 当前选中页（selected），缺省视为 "0"
    pub fn controller_pages(&self) -> BTreeMap<String, String> {
        let mut map = BTreeMap::new();
        for c in self.doc.root.elems().filter(|e| e.name == "controller") {
            let name = c.attr("name").unwrap_or_default().to_string();
            let selected = c.attr("selected").unwrap_or("0").to_string();
            if !name.is_empty() {
                map.insert(name, selected);
            }
        }
        map
    }

    /// 被 gearDisplay 隐藏的元素 id 集合（控制器当前页不在 pages 里）。
    pub fn gear_hidden(&self) -> std::collections::HashSet<String> {
        self.gear_hidden_with(&self.controller_pages())
    }

    /// 指定控制器页的 gearDisplay 可见性。
    pub fn gear_hidden_with(
        &self,
        pages: &BTreeMap<String, String>,
    ) -> std::collections::HashSet<String> {
        let mut hidden = std::collections::HashSet::new();
        fn walk(
            e: &Element,
            pages: &BTreeMap<String, String>,
            hidden: &mut std::collections::HashSet<String>,
        ) {
            let gears: Vec<&Element> = e
                .elems()
                .filter(|c| c.name == "gearDisplay" || c.name == "gearDisplay2")
                .collect();
            if !gears.is_empty() {
                if let Some(id) = e.attr("id") {
                    let connected = |g: &&Element| {
                        let page = pages
                            .get(g.attr("controller").unwrap_or_default())
                            .map_or("0", String::as_str);
                        g.attr("pages")
                            .unwrap_or_default()
                            .split(',')
                            .any(|id| id == page)
                    };
                    let mut visible = gears
                        .iter()
                        .filter(|g| g.name == "gearDisplay")
                        .all(connected);
                    for second in gears.iter().filter(|g| g.name == "gearDisplay2") {
                        if second.attr("condition") == Some("1") {
                            visible |= connected(second)
                        } else {
                            visible &= connected(second)
                        }
                    }
                    if !visible {
                        hidden.insert(id.to_string());
                    }
                }
            }
            for c in e.elems() {
                walk(c, pages, hidden);
            }
        }
        walk(&self.doc.root, pages, &mut hidden);
        hidden
    }

    pub fn json(&self) -> serde_json::Value {
        self.json_with_pages(&self.controller_pages())
    }

    /// 指定控制器页的组件 JSON（含 page 状态与按页计算的 gearDisplay 可见性）。
    pub fn json_with_pages(&self, pages: &BTreeMap<String, String>) -> serde_json::Value {
        let hidden = self.gear_hidden_with(pages);
        let mut out = Vec::new();
        if let Some(dl) = self.doc.root.elems().find(|e| e.name == "displayList") {
            for c in dl.elems() {
                walk_json(c, 1, &hidden, &mut out);
            }
        }
        serde_json::json!({
            "package": self.package,
            "component": self.name,
            "file": self.path.display().to_string(),
            "size": self.doc.root.attr("size").unwrap_or("0,0"),
            "root_attrs": self.doc.root.attrs.iter().map(|a| (a.name.clone(), a.value.clone())).collect::<BTreeMap<_,_>>(),
            "controllers": self.controllers(),
            "pages": pages,
            // 根级 relation 不在 displayList 里，单独下发；查看器不再自己解析 XML。
            "relations": self
                .doc
                .root
                .elems()
                .filter(|e| e.name == "relation")
                .map(|e| {
                    e.attrs
                        .iter()
                        .map(|a| (a.name.clone(), a.value.clone()))
                        .collect::<BTreeMap<_, _>>()
                })
                .collect::<Vec<_>>(),
            // 过渡/动效：查看器用它做预览；默认不自动播放，不影响设计视图抓图。
            "transitions": self
                .doc
                .root
                .elems()
                .filter(|e| e.name == "transition")
                .map(|t| {
                    serde_json::json!({
                        "name": t.attr("name").unwrap_or(""),
                        "options": t.attr("options").unwrap_or(""),
                        // XML 的 time/duration 是帧，官方发布按 fps 折算成秒（publish 缺省 24）。
                        // 查看器预览必须用同一口径，否则会比官方快/慢 fps/60 倍。
                        "fps": transition_frame_rate(t.attr("frameRate")),
                        "autoPlay": t.attr("autoPlay") == Some("true"),
                        "autoPlayRepeat": t.attr("autoPlayRepeat").and_then(|v| v.parse::<i32>().ok()).unwrap_or(0),
                        // 官方 GTransition.play(times=1) 是「播 1 次」；autoPlayTimes 才是次数，
                        // autoPlayRepeat 是旧写法。两者都缺省时按 1 次。
                        "autoPlayTimes": t
                            .attr("autoPlayTimes")
                            .or_else(|| t.attr("autoPlayRepeat"))
                            .and_then(|v| v.parse::<i32>().ok())
                            .unwrap_or(1),
                        "items": t.elems()
                            .filter(|i| i.name == "item")
                            .map(|i| i.attrs.iter().map(|a| (a.name.clone(), a.value.clone())).collect::<BTreeMap<_, _>>())
                            .collect::<Vec<_>>(),
                    })
                })
                .collect::<Vec<_>>(),
            "elements": out,
        })
    }

    pub fn to_bytes(&self) -> String {
        write_raw(&self.doc)
    }
}

fn walk(e: &Element, depth: usize, out: &mut Vec<ElementInfo>) {
    if depth > 0 {
        out.push(ElementInfo {
            id: e.attr("id").unwrap_or_default().to_string(),
            name: e.attr("name").unwrap_or_default().to_string(),
            kind: e.name.clone(),
            attrs: e
                .attrs
                .iter()
                .map(|a| (a.name.clone(), a.value.clone()))
                .collect(),
            depth,
        });
    }
    for c in e.elems() {
        walk(c, depth + 1, out);
    }
}

fn walk_json(
    e: &Element,
    depth: usize,
    hidden: &std::collections::HashSet<String>,
    out: &mut Vec<serde_json::Value>,
) {
    let id = e.attr("id").unwrap_or_default();
    out.push(serde_json::json!({
        "id": id,
        "name": e.attr("name").unwrap_or_default(),
        "kind": e.name,
        "depth": depth,
        "gear_hidden": hidden.contains(id),
        "attrs": e.attrs.iter().map(|a| (a.name.clone(), a.value.clone())).collect::<BTreeMap<_,_>>(),
    }));
    for c in e.elems() {
        walk_json(c, depth + 1, hidden, out);
    }
}

fn controller_page_counts(doc: &fgui_xml::Document) -> HashMap<String, usize> {
    doc.root
        .elems()
        .filter(|e| e.name == "controller")
        .filter_map(|e| {
            let name = e.attr("name")?;
            let count = e
                .attr("pages")
                .unwrap_or("")
                .split(',')
                .filter(|p| !p.trim().is_empty())
                .count()
                / 2;
            Some((name.to_string(), count))
        })
        .collect()
}

fn visit_elements<'a>(e: &'a Element, f: &mut impl FnMut(&'a Element)) {
    f(e);
    for c in e.elems() {
        visit_elements(c, f);
    }
}

pub fn elem_matches(e: &Element, key: &str) -> bool {
    e.attr("id") == Some(key) || (e.attr("name") == Some(key) && e.attr("id").is_some())
}

fn find<'a>(e: &'a Element, key: &str, hits: &mut Vec<&'a Element>) {
    if elem_matches(e, key) {
        hits.push(e);
    }
    for c in e.elems() {
        find(c, key, hits);
    }
}

fn count_matches(e: &Element, key: &str, n: &mut usize) {
    if elem_matches(e, key) {
        *n += 1;
    }
    for c in e.elems() {
        count_matches(c, key, n);
    }
}

fn find_mut<'a>(e: &'a mut Element, key: &str) -> Option<&'a mut Element> {
    if elem_matches(e, key) {
        return Some(e);
    }
    for c in e.children_mut() {
        if let Some(hit) = find_mut(c, key) {
            return Some(hit);
        }
    }
    None
}

// ---------------------------------------------------------------------------
// 编辑（事务）
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SetOp {
    pub package: String,
    pub component: String,
    pub element: String,
    #[serde(default)]
    pub attrs: BTreeMap<String, String>,
    #[serde(default)]
    pub remove: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Change {
    pub kind: String,
    pub file: String,
    pub component: String,
    pub element: String,
    pub attr: String,
    pub from: Option<String>,
    pub to: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ApplyReport {
    pub dry_run: bool,
    pub changed_files: usize,
    pub changes: Vec<Change>,
    pub issues: Vec<Issue>,
    pub written: bool,
    /// 写入后校验新增了 error，已整批回滚
    pub rolled_back: bool,
    /// 逆操作（按撤销顺序排列；dry_run 时是预演值）
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub inverse: Vec<SetOp>,
}

impl Project {
    /// 事务化修改：全部成功且校验无 error 才落盘。
    pub fn apply(&self, ops: &[SetOp], dry_run: bool) -> Result<ApplyReport> {
        // 锁必须在校验/读取之前拿到：否则两个写者会各自读到旧状态。
        let _lock = if dry_run {
            None
        } else {
            Some(ProjectLock::acquire(&self.root)?)
        };
        self.apply_locked(ops, dry_run)
    }

    /// 调用方必须已持有写锁（或 dry_run）。
    pub(crate) fn apply_locked(&self, ops: &[SetOp], dry_run: bool) -> Result<ApplyReport> {
        self.prepare_set(ops, dry_run, None)
    }
    pub(crate) fn prepare_set(
        &self,
        ops: &[SetOp],
        dry_run: bool,
        output: Option<&mut Option<(PathBuf, String)>>,
    ) -> Result<ApplyReport> {
        if !dry_run && !self.overlays.is_empty() {
            return Err(Error::Invalid("请先保存或放弃文档草稿".into()));
        }
        // 按文件分组，保证同一文件只读一次、写一次
        let mut groups: BTreeMap<(String, String), Vec<&SetOp>> = BTreeMap::new();
        for op in ops {
            groups
                .entry((op.package.clone(), op.component.clone()))
                .or_default()
                .push(op);
        }

        let baseline_errors = if output.is_some() {
            0
        } else {
            self.validate()
                .iter()
                .filter(|i| i.level == "error")
                .count()
        };
        let mut changes = Vec::new();
        let mut inverse_ops: Vec<SetOp> = Vec::new();
        // (路径, 原文本, 新文本, 组件名)
        let mut pending: Vec<(PathBuf, String, String, String)> = Vec::new();

        for ((pkg_key, comp_key), group) in groups {
            let pkg = self.package(&pkg_key)?;
            let mut comp = self.load_component(pkg, &comp_key)?;
            let original = self.component_text(&comp.path)?;
            let file = comp.path.display().to_string();
            let cname = comp.name.clone();
            let root_id = comp.doc.root.attr("id").unwrap_or_default().to_string();
            for op in group {
                let element_key = if op.element.is_empty() {
                    root_id.clone()
                } else {
                    op.element.clone()
                };
                // 先按原值构造逆命令，再做修改；同一个属性被改两次时逆命令也按反序回放。
                let mut inv = SetOp {
                    package: op.package.clone(),
                    component: op.component.clone(),
                    element: op.element.clone(),
                    attrs: BTreeMap::new(),
                    remove: Vec::new(),
                };
                let elem = comp.element_mut(&op.element)?;
                for (k, v) in &op.attrs {
                    let from = elem.attr(k).map(|s| s.to_string());
                    match &from {
                        Some(old) => {
                            inv.attrs.insert(k.clone(), old.clone());
                        }
                        None => inv.remove.push(k.clone()),
                    }
                    elem.set_attr(k, v);
                    changes.push(Change {
                        kind: "set_attr".into(),
                        file: file.clone(),
                        component: cname.clone(),
                        element: element_key.clone(),
                        attr: k.clone(),
                        from,
                        to: Some(v.clone()),
                    });
                }
                for k in &op.remove {
                    let from = elem.attr(k).map(|s| s.to_string());
                    match &from {
                        Some(old) => {
                            inv.attrs.insert(k.clone(), old.clone());
                        }
                        None => inv.remove.push(k.clone()),
                    }
                    elem.remove_attr(k);
                    changes.push(Change {
                        kind: "set_attr".into(),
                        file: file.clone(),
                        component: cname.clone(),
                        element: element_key.clone(),
                        attr: k.clone(),
                        from,
                        to: None,
                    });
                }
                inverse_ops.push(inv);
            }
            // 组件内校验
            let ids = duplicate_ids(&comp.doc.root);
            if !ids.is_empty() {
                return Err(Error::Invalid(format!(
                    "{} 元素 id 重复：{:?}",
                    comp.name, ids
                )));
            }
            pending.push((
                comp.path.clone(),
                original,
                comp.to_bytes(),
                comp.name.clone(),
            ));
        }

        if let Some(out) = output {
            let row = pending
                .first()
                .ok_or_else(|| Error::Invalid("空编辑".into()))?;
            *out = Some((row.0.clone(), row.2.clone()));
            inverse_ops.reverse();
            return Ok(ApplyReport {
                dry_run: true,
                changed_files: 1,
                changes,
                issues: vec![],
                written: false,
                rolled_back: false,
                inverse: inverse_ops,
            });
        }
        let mut issues;

        let mut rolled_back = false;
        let batch = atomic::BatchWrite::new(
            pending
                .iter()
                .map(|(path, old, new, _name)| {
                    (
                        path.clone(),
                        old.as_bytes().to_vec(),
                        new.as_bytes().to_vec(),
                    )
                })
                .collect(),
        );
        if !dry_run {
            batch.commit()?;
            issues = self.validate();
            let now_errors = issues.iter().filter(|i| i.level == "error").count();
            if now_errors > baseline_errors {
                // 引入了新错误：整批回滚（原子写，失败会返回错误而不是留半成品）
                batch.rollback()?;
                rolled_back = true;
                issues = self.validate();
            }
        } else {
            issues = self.validate();
        }

        inverse_ops.reverse();
        Ok(ApplyReport {
            dry_run,
            changed_files: pending.len(),
            changes,
            issues,
            written: !dry_run && !rolled_back,
            rolled_back,
            inverse: inverse_ops,
        })
    }
}

/// 解析 `ui://<pkgid 8位><resourceId 变长>`。
pub fn split_ui_url(url: &str) -> Option<(&str, &str)> {
    let rest = url.strip_prefix("ui://")?;
    if rest.len() <= 8 {
        return None;
    }
    Some((&rest[..8], &rest[8..]))
}

fn duplicate_ids(root: &Element) -> Vec<String> {
    let mut counts: HashMap<String, usize> = HashMap::new();
    visit_elements(root, &mut |e| {
        if let Some(id) = e.attr("id") {
            *counts.entry(id.to_string()).or_insert(0) += 1;
        }
    });
    counts
        .into_iter()
        .filter(|(_, n)| *n > 1)
        .map(|(id, _)| id)
        .collect()
}

/// 语义比较工具：用于"改完是否只动了预期位置"的自检。
pub fn semantically_equal(a: &fgui_xml::Document, b: &fgui_xml::Document) -> bool {
    normalize(&a.root) == normalize(&b.root)
}

/// 便捷读取：把组件里的 displayList 元素按 id 建索引。
pub fn element_index(doc: &fgui_xml::Document) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    fn walk(e: &Element, map: &mut BTreeMap<String, String>) {
        if let (Some(id), Some(name)) = (e.attr("id"), e.attr("name")) {
            map.insert(id.to_string(), name.to_string());
        }
        for c in e.elems() {
            walk(c, map);
        }
    }
    walk(&doc.root, &mut map);
    map
}

/// 判断节点是否是纯空白（供外部工具使用）
pub fn is_blank(n: &Node) -> bool {
    matches!(n, Node::Text(t) if t.trim().is_empty())
}

/// 同目录下按 ASCII 大小写不敏感找实际文件名（Windows 文件系统本身不区分大小写，
/// 但这里显式做一次匹配，便于跨平台与给出真实路径）。
fn case_insensitive_file(path: &std::path::Path) -> Option<PathBuf> {
    let dir = path.parent()?;
    let want = path.file_name()?.to_str()?.to_ascii_lowercase();
    std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .find(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .map(|n| n.to_ascii_lowercase() == want)
                .unwrap_or(false)
        })
}
