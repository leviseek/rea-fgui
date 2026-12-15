//! 分支自动发现：官方把分支差异放在 `<project>/assets_<branch>/<pkg>/package_branch.xml`
//! （根节点 `branchDescription`），分支资源与主干按 **类型 + path + name** 匹配。
//!
//! 本模块只做“推导/映射”，不改变发布字节：
//! - `branches`：工程内出现的分支名（`assets_*` 目录后缀，排序）；
//! - `items`：分支资源及其对应主干 id（`main_id`，匹配不到为 None）。
//!
//! 官方 fixture（OpenFairyGUI FairyGUI-Experiments / Branch）的实测：
//! - merged（Publish.json `branchProcessing=1`）：输出只保留主干 id，内容/尺寸取分支，
//!   item.branches 记录分支 id，字符串保留分支 id，单 atlas；
//! - separate（`branchProcessing=0`）：主干与分支 item 都输出，分支 item 带 branch=dev，
//!   双 atlas（`atlas100/atlas0_dev.png` + `atlas0/atlas0.png`），无 block5。
//!   这两种发布模式由 [`crate::xmlpkg::build_branch`] 接线：merged 用主干 id + 分支内容，
//!   separate 输出双 item/双 atlas；fixture 与官方产物逐字节一致。

use crate::Error;
use fgui_model::ResourceInfo;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct BranchItem {
    pub branch: String,
    pub id: String,
    /// 资源类型（XML 标签名，如 image/component）
    pub kind: String,
    pub name: String,
    pub path: String,
    pub exported: bool,
    pub width: Option<i32>,
    pub height: Option<i32>,
    pub scale: Option<String>,
    pub scale9: Option<[i32; 4]>,
    /// package_branch.xml 的 `gridTile`（发布格式的 tileGridIndice）
    pub grid_tile: Option<i32>,
    /// package_branch.xml 的 `duplicatePadding`（图集打包用）
    pub duplicate_padding: bool,
    pub smoothing: bool,
    pub atlas: String,
    /// 分支目录下的实体文件
    pub file: PathBuf,
    /// 主干同类型/path/name 的资源 id；匹配不到为 None
    pub main_id: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct BranchPlan {
    pub branches: Vec<String>,
    pub items: Vec<BranchItem>,
}

/// 官方 `branchProcessing` 的两种发布模式。
///
/// - `Merged`（`branchProcessing=1`）：只输出主干 id，内容取活跃分支；
/// - `Separate`（`branchProcessing=0`）：主干与所有分支资源都输出。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BranchMode {
    Merged,
    Separate,
}

impl BranchMode {
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "merged" => Some(BranchMode::Merged),
            "separate" => Some(BranchMode::Separate),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            BranchMode::Merged => "merged",
            BranchMode::Separate => "separate",
        }
    }
}

/// 构建时携带的分支上下文（`xmlpkg::build_branch` 使用）。
pub struct BranchContext<'a> {
    pub mode: BranchMode,
    pub plan: &'a BranchPlan,
    /// merged 模式使用的活跃分支；separate 忽略
    pub active: Option<&'a str>,
}

fn parse_i32(v: Option<&str>) -> Option<i32> {
    v.and_then(|s| s.trim().parse::<i32>().ok())
}

fn parse_scale9(v: Option<&str>) -> Option<[i32; 4]> {
    let parts: Vec<i32> = v?
        .split(',')
        .map(|s| s.trim().parse::<i32>().unwrap_or(0))
        .collect();
    (parts.len() == 4).then(|| [parts[0], parts[1], parts[2], parts[3]])
}

fn main_key(kind: &str, path: &str, name: &str) -> String {
    format!("{kind}\0{path}\0{name}")
}

/// 扫描工程的分支目录，解析指定包的分支资源并与主干匹配。
pub fn discover(project: &Path, package: &str) -> Result<BranchPlan, Error> {
    let fgui = fgui_model::Project::open(project)
        .map_err(|e| Error::Format(format!("打开工程 {} 失败：{e}", project.display())))?;
    let pkg = fgui
        .packages
        .iter()
        .find(|p| p.info.dir == package || p.info.id == package)
        .ok_or_else(|| Error::Format(format!("工程里找不到包 {package}")))?;
    let main_by_key: HashMap<String, &ResourceInfo> = pkg
        .info
        .resources
        .iter()
        .map(|r| (main_key(&r.kind, &r.path, &r.name), r))
        .collect();

    let mut names: Vec<String> = Vec::new();
    for entry in std::fs::read_dir(project)
        .map_err(|e| Error::Io(format!("读工程目录 {} 失败：{e}", project.display())))?
        .flatten()
    {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        if let Some(branch) = name.strip_prefix("assets_") {
            if !branch.is_empty() {
                names.push(branch.to_string());
            }
        }
    }
    names.sort();
    names.dedup();

    let mut items = Vec::new();
    for branch in &names {
        let dir = project.join(format!("assets_{branch}")).join(package);
        let xml_path = dir.join("package_branch.xml");
        if !xml_path.is_file() {
            continue;
        }
        let text = std::fs::read_to_string(&xml_path)
            .map_err(|e| Error::Io(format!("读 {} 失败：{e}", xml_path.display())))?;
        let doc = fgui_xml::parse(&text)
            .map_err(|e| Error::Format(format!("{}: {e:?}", xml_path.display())))?;
        if doc.root.name != "branchDescription" {
            return Err(Error::Format(format!(
                "{} 根节点不是 branchDescription",
                xml_path.display()
            )));
        }
        for res in doc.root.elems().flat_map(|e| e.elems()) {
            let Some(id) = res.attr("id").filter(|s| !s.is_empty()) else {
                continue;
            };
            let name = res.attr("name").unwrap_or_default().to_string();
            let path = res.attr("path").unwrap_or("/").to_string();
            let kind = res.name.clone();
            let file = dir.join(path.trim_start_matches('/')).join(&name);
            let main_id = main_by_key
                .get(&main_key(&kind, &path, &name))
                .map(|r| r.id.clone());
            items.push(BranchItem {
                branch: branch.clone(),
                id: id.to_string(),
                kind,
                name,
                path,
                exported: res.attr("exported") == Some("true"),
                width: parse_i32(res.attr("width")),
                height: parse_i32(res.attr("height")),
                scale: res.attr("scale").map(str::to_string),
                scale9: parse_scale9(res.attr("scale9grid")),
                grid_tile: parse_i32(res.attr("gridTile")),
                duplicate_padding: res.attr("duplicatePadding") == Some("true"),
                smoothing: res.attr("smoothing") != Some("false"),
                atlas: res.attr("atlas").unwrap_or_default().into(),
                file,
                main_id,
            });
        }
    }
    Ok(BranchPlan {
        branches: names,
        items,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(path: &Path, text: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    #[test]
    fn discovers_two_branches_and_unmatched_resources() {
        let root = std::env::temp_dir().join(format!("fgui-branch-two-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        write(
            &root.join("assets/P/package.xml"),
            "<?xml version=\"1.0\" encoding=\"utf-8\"?><packageDescription id=\"pkg00001\"><resources><component id=\"main0001\" name=\"Main.xml\" path=\"/\"/></resources></packageDescription>",
        );
        write(
            &root.join("assets_dev/P/package_branch.xml"),
            "<?xml version=\"1.0\" encoding=\"utf-8\"?><branchDescription><resources><component id=\"dev00001\" name=\"Main.xml\" path=\"/\"/><image id=\"dev00002\" name=\"branch_only.png\" path=\"/\" width=\"8\" height=\"9\" scale=\"9grid\" gridTile=\"7\" duplicatePadding=\"true\"/></resources></branchDescription>",
        );
        write(&root.join("assets_dev/P/Main.xml"), "<component/>");
        write(&root.join("assets_dev/P/branch_only.png"), "");
        write(
            &root.join("assets_prod/P/package_branch.xml"),
            "<?xml version=\"1.0\" encoding=\"utf-8\"?><branchDescription><resources><component id=\"prod00001\" name=\"Main.xml\" path=\"/\"/></resources></branchDescription>",
        );
        write(&root.join("assets_prod/P/Main.xml"), "<component/>");
        let plan = discover(&root, "P").unwrap();
        assert_eq!(plan.branches, ["dev", "prod"]);
        assert_eq!(plan.items.len(), 3);
        let dev = plan
            .items
            .iter()
            .find(|i| i.branch == "dev" && i.name == "branch_only.png")
            .unwrap();
        assert_eq!(dev.main_id, None);
        assert_eq!(dev.width, Some(8));
        assert_eq!(dev.height, Some(9));
        assert_eq!(dev.grid_tile, Some(7));
        assert!(dev.duplicate_padding);
        let prod = plan.items.iter().find(|i| i.branch == "prod").unwrap();
        assert_eq!(prod.main_id.as_deref(), Some("main0001"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn discovers_branch_names_and_main_matches() {
        let root = std::env::temp_dir().join(format!("fgui-branch-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        write(
            &root.join("assets/P/package.xml"),
            "<?xml version=\"1.0\" encoding=\"utf-8\"?><packageDescription id=\"pkg00001\"><resources><component id=\"main0001\" name=\"Main.xml\" path=\"/\"/><image id=\"main0002\" name=\"face.png\" path=\"/\"/></resources></packageDescription>",
        );
        write(
            &root.join("assets_dev/P/package_branch.xml"),
            "<?xml version=\"1.0\" encoding=\"utf-8\"?><branchDescription><resources><component id=\"br000001\" name=\"Main.xml\" path=\"/\"/><image id=\"br000002\" name=\"face.png\" path=\"/\" width=\"62\" height=\"60\"/></resources></branchDescription>",
        );
        write(&root.join("assets_dev/P/Main.xml"), "<component/>");
        write(&root.join("assets_dev/P/face.png"), "");
        let plan = discover(&root, "P").unwrap();
        assert_eq!(plan.branches, ["dev"]);
        assert_eq!(plan.items.len(), 2);
        assert_eq!(plan.items[0].branch, "dev");
        assert_eq!(plan.items[0].main_id.as_deref(), Some("main0001"));
        assert_eq!(plan.items[1].main_id.as_deref(), Some("main0002"));
        assert_eq!(plan.items[1].width, Some(62));
        assert!(plan.items[1].file.ends_with("assets_dev/P/face.png"));
        let _ = std::fs::remove_dir_all(&root);
    }
}
