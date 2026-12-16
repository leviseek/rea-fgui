//! 项目分支目录：`assets_<name>` 的清单 / 新建 / 重命名 / 删除。
//!
//! 工程级目录（`assets_<branch>`）与包分支副本（`assets_<branch>/<pkg>/package_branch.xml`）；
//! 分支包只放与主干有差别的内容，创建时写空的 `branchDescription > resources` 骨架。

use crate::{write_atomic, Error, Project, ProjectLock, Result};
use serde::Serialize;
use std::path::Path;

#[derive(Debug, Clone, Serialize)]
pub struct BranchReport {
    pub branch: String,
    pub dir: String,
}

/// 一个包在某个分支下的副本（`assets_<branch>/<pkg>/package_branch.xml`）。
#[derive(Debug, Clone, Serialize)]
pub struct PackageBranchInfo {
    pub branch: String,
    pub package: String,
    pub dir: String,
    pub file: String,
    /// package_branch.xml 里 `<resources>` 的直接子资源数。
    pub resources: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct PackageBranchReport {
    pub branch: String,
    pub package: String,
    pub dir: String,
    pub file: String,
    pub created: bool,
    pub resources: usize,
}

/// 官方空的 `package_branch.xml` 骨架（OpenFairyGUI `ProjectWriter._renderBranchDescriptionXml`
/// 的格式：`branchDescription > resources`）。
const EMPTY_BRANCH_XML: &str = "<?xml version=\"1.0\" encoding=\"utf-8\"?>
<branchDescription>
  <resources>
  </resources>
</branchDescription>
";

fn validate_branch(name: &str) -> Result<String> {
    let name = name.trim();
    if name.is_empty() {
        return Err(Error::Invalid("分支名不能为空".into()));
    }
    if name == "assets" || name == "." || name == ".." {
        return Err(Error::Invalid(format!("非法分支名：{name}")));
    }
    if !name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return Err(Error::Invalid(format!(
            "分支名必须是 ASCII 字母/数字/下划线/短横线：{name}"
        )));
    }
    Ok(name.to_string())
}

pub fn list_branches(root: &Path) -> Result<Vec<String>> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(root)?.flatten() {
        let path = e.path();
        if !path.is_dir() {
            continue;
        }
        let name = e.file_name().to_string_lossy().to_string();
        if let Some(branch) = name.strip_prefix("assets_") {
            if !branch.is_empty() {
                out.push(branch.to_string());
            }
        }
    }
    out.sort();
    out.dedup();
    Ok(out)
}

fn branch_dir(root: &Path, name: &str) -> std::path::PathBuf {
    root.join(format!("assets_{name}"))
}

impl Project {
    /// action：create / remove / rename。
    pub fn edit_branch(
        &self,
        action: &str,
        name: &str,
        new_name: Option<&str>,
    ) -> Result<BranchReport> {
        let name = validate_branch(name)?;
        let _lock = ProjectLock::acquire(&self.root)?;
        match action {
            "create" => {
                let dir = branch_dir(&self.root, &name);
                if dir.exists() {
                    return Err(Error::Invalid(format!("分支已存在：{name}")));
                }
                std::fs::create_dir_all(&dir)?;
                Ok(BranchReport {
                    branch: name,
                    dir: dir.display().to_string(),
                })
            }
            "remove" => {
                let dir = branch_dir(&self.root, &name);
                if !dir.is_dir() {
                    return Err(Error::NotFound(format!("分支 {name}")));
                }
                std::fs::remove_dir_all(&dir)?;
                Ok(BranchReport {
                    branch: name,
                    dir: dir.display().to_string(),
                })
            }
            "rename" => {
                let new_name = validate_branch(
                    new_name
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .ok_or_else(|| Error::Invalid("rename 需要 new_name".into()))?,
                )?;
                let from = branch_dir(&self.root, &name);
                let to = branch_dir(&self.root, &new_name);
                if !from.is_dir() {
                    return Err(Error::NotFound(format!("分支 {name}")));
                }
                if to.exists() {
                    return Err(Error::Invalid(format!("分支已存在：{new_name}")));
                }
                std::fs::rename(&from, &to)?;
                Ok(BranchReport {
                    branch: new_name,
                    dir: to.display().to_string(),
                })
            }
            other => Err(Error::Invalid(format!("未知 action：{other}"))),
        }
    }

    /// 列出某个包在所有分支下的副本（只算 package_branch.xml 存在的目录）。
    pub fn list_package_branches(&self, package: &str) -> Result<Vec<PackageBranchInfo>> {
        let pkg = self.package(package)?;
        let mut out = Vec::new();
        for branch in list_branches(&self.root)? {
            let dir = branch_dir(&self.root, &branch).join(&pkg.info.dir);
            let file = dir.join("package_branch.xml");
            if !file.is_file() {
                continue;
            }
            let text = std::fs::read_to_string(&file)?;
            let resources = fgui_xml::parse(&text)
                .ok()
                .and_then(|doc| {
                    doc.root
                        .elems()
                        .find(|e| e.name == "resources")
                        .map(|e| e.elems().filter(|r| r.attr("id").is_some()).count())
                })
                .unwrap_or(0);
            out.push(PackageBranchInfo {
                branch,
                package: pkg.info.dir.clone(),
                dir: dir.display().to_string(),
                file: file.display().to_string(),
                resources,
            });
        }
        Ok(out)
    }

    /// 给包创建分支副本：`assets_<branch>/<pkg>/package_branch.xml`。
    ///
    /// 官方分支机制只放与主干有差别的内容，所以这里只写空的 `branchDescription`
    /// 骨架（和 OpenFairyGUI 的 ProjectWriter 一致），不复制主干资源。
    pub fn create_package_branch(
        &self,
        branch: &str,
        package: &str,
        dry_run: bool,
    ) -> Result<PackageBranchReport> {
        let branch = validate_branch(branch)?;
        let pkg = self.package(package)?;
        let branch_root = branch_dir(&self.root, &branch);
        if !branch_root.is_dir() {
            return Err(Error::NotFound(format!(
                "分支 {branch}（先创建 assets_{branch}）"
            )));
        }
        let dir = branch_root.join(&pkg.info.dir);
        let file = dir.join("package_branch.xml");
        if file.is_file() {
            return Err(Error::Invalid(format!(
                "分支包已存在：{branch}/{}",
                pkg.info.dir
            )));
        }
        let _lock = if dry_run {
            None
        } else {
            Some(ProjectLock::acquire(&self.root)?)
        };
        let dir_existed = dir.is_dir();
        if !dry_run {
            if !dir_existed {
                std::fs::create_dir_all(&dir)?;
            }
            if let Err(e) = write_atomic(&file, EMPTY_BRANCH_XML.as_bytes()) {
                if !dir_existed {
                    let _ = std::fs::remove_dir_all(&dir);
                }
                return Err(e);
            }
        }
        Ok(PackageBranchReport {
            branch,
            package: pkg.info.dir.clone(),
            dir: dir.display().to_string(),
            file: file.display().to_string(),
            created: !dry_run,
            resources: 0,
        })
    }
}

/// 一个资源被复制到分支后的报告。
#[derive(Debug, Clone, Serialize)]
pub struct BranchResourceCopyReport {
    pub branch: String,
    pub package: String,
    pub source_id: String,
    pub id: String,
    pub name: String,
    pub path: String,
    pub file: String,
    pub package_file: String,
    pub created_package: bool,
    pub copied_file: bool,
}

fn insert_resource_line(text: &str, line: &str) -> Result<String> {
    let close = "</resources>";
    let pos = text
        .rfind(close)
        .ok_or_else(|| Error::Invalid("package_branch.xml 缺少 </resources>".into()))?;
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
    Ok(out)
}

fn main_resource_element(pkg_file: &Path, res: &crate::ResourceInfo) -> Result<fgui_xml::Element> {
    let text = std::fs::read_to_string(pkg_file)?;
    let doc = fgui_xml::parse(&text)?;
    let found = doc
        .root
        .elems()
        .flat_map(|e| e.elems())
        .find(|e| e.attr("id") == Some(res.id.as_str()))
        .cloned();
    if let Some(mut el) = found {
        el.children.clear();
        el.self_closing = true;
        return Ok(el);
    }
    let mut el = fgui_xml::Element {
        name: res.kind.clone(),
        attrs: Vec::new(),
        children: Vec::new(),
        self_closing: true,
    };
    el.set_attr("id", &res.id);
    el.set_attr("name", &res.name);
    el.set_attr("path", &res.path);
    if res.exported {
        el.set_attr("exported", "true");
    }
    Ok(el)
}

impl Project {
    /// 把主干资源复制成当前分支的副本（copy-on-write 的入口）。
    ///
    /// 官方分支只放与主干有差异的内容。这里把资源的实体文件复制到
    /// `assets_<branch>/<pkg>/<path>/<name>`，并在 `package_branch.xml` 里登记一条
    /// 新 id 的资源；之后在分支视图里编辑该资源只写分支文件，主干字节不动。
    pub fn copy_resource_to_branch(
        &self,
        branch: &str,
        package: &str,
        key: &str,
        dry_run: bool,
    ) -> Result<BranchResourceCopyReport> {
        let branch = validate_branch(branch)?;
        let _lock = if dry_run {
            None
        } else {
            Some(ProjectLock::acquire(&self.root)?)
        };
        let main = Project::open(&self.root)?;
        let pkg = main.package(package)?;
        let res = pkg
            .resource_by_id(key)
            .or_else(|| pkg.resource_by_name(key))
            .ok_or_else(|| Error::NotFound(format!("资源 {key}")))?;
        let branch_root = branch_dir(&self.root, &branch);
        if !branch_root.is_dir() {
            return Err(Error::NotFound(format!(
                "分支 {branch}（先创建 assets_{branch}）"
            )));
        }
        let pkg_dir = branch_root.join(&pkg.info.dir);
        let pkg_file = pkg_dir.join("package_branch.xml");
        let created_package = !pkg_file.is_file();
        let text = if created_package {
            EMPTY_BRANCH_XML.to_string()
        } else {
            std::fs::read_to_string(&pkg_file)?
        };
        let doc = fgui_xml::parse(&text)?;
        if doc.root.name != "branchDescription" {
            return Err(Error::Invalid(format!(
                "{} 根节点不是 branchDescription",
                pkg_file.display()
            )));
        }
        let existing = doc.root.elems().flat_map(|e| e.elems());
        let mut existing_ids = std::collections::HashSet::new();
        for el in existing {
            let Some(id) = el.attr("id") else { continue };
            existing_ids.insert(id.to_string());
            let same = el.name == res.kind
                && el.attr("path").unwrap_or("/") == res.path
                && el.attr("name").unwrap_or("") == res.name;
            if same {
                return Err(Error::Invalid(format!(
                    "分支副本已存在：{branch}/{}/{}",
                    res.path, res.name
                )));
            }
        }
        for r in &pkg.info.resources {
            existing_ids.insert(r.id.clone());
        }
        let id = crate::projectedit::unique_id(
            &existing_ids,
            &format!("branch:{branch}:{}:{}:{}", pkg.info.dir, res.path, res.name),
            5,
        );
        let source_file = pkg.resource_file(res);
        let target_file = pkg_dir
            .join(res.path.trim_start_matches('/'))
            .join(&res.name);
        let copied_file = res.file.is_some();
        if copied_file && !source_file.is_file() {
            return Err(Error::NotFound(format!(
                "主干资源文件 {}",
                source_file.display()
            )));
        }
        if copied_file && target_file.exists() {
            return Err(Error::Invalid(format!(
                "分支目标文件已存在：{}",
                target_file.display()
            )));
        }
        let rel_file = target_file
            .strip_prefix(&self.root)
            .map(|p| p.to_string_lossy().replace('\\', "/"))
            .unwrap_or_else(|_| target_file.display().to_string());
        let rel_pkg_file = pkg_file
            .strip_prefix(&self.root)
            .map(|p| p.to_string_lossy().replace('\\', "/"))
            .unwrap_or_else(|_| pkg_file.display().to_string());
        if !dry_run {
            if let Some(parent) = target_file.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let mut el = main_resource_element(&pkg.dir().join("package.xml"), res)?;
            el.set_attr("id", &id);
            let line = fgui_xml::write_raw_element(&el);
            let next = insert_resource_line(&text, &line)?;
            fgui_xml::parse(&next)?;
            // Reserve the destination before copying. Roll back only this new file,
            // never other, unregistered files already present in the branch directory.
            if copied_file {
                use std::io::Write;
                let mut input = std::fs::File::open(&source_file)?;
                let mut output = std::fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&target_file)?;
                let copy = std::io::copy(&mut input, &mut output)
                    .and_then(|_| output.flush())
                    .and_then(|_| output.sync_all());
                drop(output);
                if let Err(e) = copy {
                    let _ = std::fs::remove_file(&target_file);
                    return Err(e.into());
                }
            }
            let save = (|| -> Result<()> {
                if created_package {
                    if pkg_file.symlink_metadata().is_ok() {
                        return Err(Error::Invalid("分支登记已在外部创建".into()));
                    }
                } else if std::fs::read_to_string(&pkg_file)? != text {
                    return Err(Error::Invalid("分支登记已在外部修改".into()));
                }
                write_atomic(&pkg_file, next.as_bytes())
            })();
            if let Err(e) = save {
                if copied_file {
                    let _ = std::fs::remove_file(&target_file);
                }
                return Err(e);
            }
        }
        Ok(BranchResourceCopyReport {
            branch,
            package: pkg.info.dir.clone(),
            source_id: res.id.clone(),
            id,
            name: res.name.clone(),
            path: res.path.clone(),
            file: rel_file,
            package_file: rel_pkg_file,
            created_package,
            copied_file,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_project() -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!(
            "fgui-branchedit-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(root.join("assets/P")).unwrap();
        std::fs::write(
            root.join("assets/P/package.xml"),
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<packageDescription id=\"pkg00001\"><resources/></packageDescription>\n",
        )
        .unwrap();
        root
    }

    #[test]
    fn creates_lists_renames_and_removes_branch() {
        let root = temp_project();
        let p = Project::open(&root).unwrap();
        p.edit_branch("create", "dev", None).unwrap();
        assert!(root.join("assets_dev").is_dir());
        assert_eq!(list_branches(&root).unwrap(), ["dev"]);
        p.edit_branch("rename", "dev", Some("release")).unwrap();
        assert!(!root.join("assets_dev").exists());
        assert!(root.join("assets_release").is_dir());
        assert_eq!(list_branches(&root).unwrap(), ["release"]);
        p.edit_branch("remove", "release", None).unwrap();
        assert!(!root.join("assets_release").exists());
        assert!(list_branches(&root).unwrap().is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn creates_package_branch_with_empty_description() {
        let root = temp_project();
        let p = Project::open(&root).unwrap();
        p.edit_branch("create", "dev", None).unwrap();
        let rep = p.create_package_branch("dev", "P", false).unwrap();
        assert!(rep.created);
        assert_eq!(rep.resources, 0);
        let file = root.join("assets_dev/P/package_branch.xml");
        assert_eq!(std::fs::read_to_string(&file).unwrap(), EMPTY_BRANCH_XML);
        // 再建一次应拒绝，不覆盖已有内容。
        assert!(p.create_package_branch("dev", "P", false).is_err());
        let listed = p.list_package_branches("P").unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].branch, "dev");
        assert_eq!(listed[0].resources, 0);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn package_branch_requires_existing_branch_and_package() {
        let root = temp_project();
        let p = Project::open(&root).unwrap();
        assert!(p.create_package_branch("dev", "P", false).is_err());
        p.edit_branch("create", "dev", None).unwrap();
        assert!(p.create_package_branch("dev", "Missing", false).is_err());
        let dry = p.create_package_branch("dev", "P", true).unwrap();
        assert!(!dry.created);
        assert!(!root.join("assets_dev/P/package_branch.xml").exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    fn write(path: &std::path::Path, text: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    #[test]
    fn branch_view_overlays_by_kind_path_name_and_keeps_main_ids() {
        let root = temp_project();
        write(
            &root.join("assets/P/package.xml"),
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<packageDescription id=\"pkg00001\">\n  <resources>\n    <component id=\"main0001\" name=\"Main.xml\" path=\"/\"/>\n    <image id=\"main0002\" name=\"face.png\" path=\"/\" width=\"4\" height=\"5\"/>\n  </resources>\n</packageDescription>\n",
        );
        write(
            &root.join("assets/P/Main.xml"),
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<component size=\"2,2\" marker=\"main\"><displayList/></component>\n",
        );
        write(&root.join("assets/P/face.png"), "main-face");
        let p = Project::open(&root).unwrap();
        p.edit_branch("create", "dev", None).unwrap();
        p.create_package_branch("dev", "P", false).unwrap();
        write(
            &root.join("assets_dev/P/package_branch.xml"),
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<branchDescription>\n  <resources>\n    <component id=\"dev00001\" name=\"Main.xml\" path=\"/\"/>\n    <image id=\"dev00002\" name=\"face.png\" path=\"/\" width=\"10\" height=\"20\" scale=\"9grid\" scale9grid=\"1,2,3,4\"/>\n    <component id=\"dev00003\" name=\"BranchOnly.xml\" path=\"/BranchOnlyDir/\"/>\n  </resources>\n</branchDescription>\n",
        );
        write(
            &root.join("assets_dev/P/Main.xml"),
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<component size=\"3,3\" marker=\"dev\"><displayList/></component>\n",
        );
        write(&root.join("assets_dev/P/face.png"), "dev-face");
        write(
            &root.join("assets_dev/P/BranchOnlyDir/BranchOnly.xml"),
            "<?xml version=\"1.0\" encoding=\"utf-8\"?><component size=\"1,1\"><displayList/></component>",
        );

        let view = Project::open_branch(&root, Some("dev")).unwrap();
        assert_eq!(view.branch.as_deref(), Some("dev"));
        let pkg = view.package("P").unwrap();
        assert!(pkg.branch_dir().is_some());
        let main = pkg.resource_by_name("Main.xml").unwrap();
        assert_eq!(main.id, "main0001", "分支视图继续用主干 id");
        assert_eq!(main.branch_id.as_deref(), Some("dev00001"));
        assert!(main.branch_owned);
        assert!(main
            .file
            .as_deref()
            .unwrap()
            .contains("assets_dev/P/Main.xml"));
        let comp = view.load_component(pkg, "Main.xml").unwrap();
        assert_eq!(comp.doc.root.attr("marker"), Some("dev"));
        assert_eq!(
            view.load_component(pkg, "dev00001")
                .unwrap()
                .doc
                .root
                .attr("marker"),
            Some("dev")
        );

        let face = pkg.resource_by_name("face.png").unwrap();
        assert_eq!(face.branch_id.as_deref(), Some("dev00002"));
        assert_eq!(face.width, Some(10));
        assert_eq!(face.scale9, Some([1, 2, 3, 4]));
        assert!(view
            .package("P")
            .unwrap()
            .resource_path("main0002")
            .unwrap()
            .ends_with("assets_dev/P/face.png"));

        let only = pkg.resource_by_name("BranchOnly.xml").unwrap();
        assert!(only.branch_owned);
        assert_eq!(only.id, "dev00003");
        assert!(pkg
            .folders()
            .unwrap()
            .contains(&"/BranchOnlyDir/".to_string()));

        let main_view = Project::open(&root).unwrap();
        let pkg = main_view.package("P").unwrap();
        assert!(!pkg.resource_by_name("Main.xml").unwrap().branch_owned);
        assert_eq!(
            main_view
                .load_component(pkg, "Main.xml")
                .unwrap()
                .doc
                .root
                .attr("marker"),
            Some("main")
        );
        assert!(pkg.resource_by_name("BranchOnly.xml").is_none());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn copy_resource_to_branch_copies_bytes_and_registers_entry() {
        let root = temp_project();
        write(
            &root.join("assets/P/package.xml"),
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<packageDescription id=\"pkg00001\">\n  <resources>\n    <component id=\"main0001\" name=\"Main.xml\" path=\"/\" exported=\"true\"/>\n  </resources>\n</packageDescription>\n",
        );
        write(
            &root.join("assets/P/Main.xml"),
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<component size=\"2,2\" marker=\"main\"><displayList/></component>\n",
        );
        let p = Project::open(&root).unwrap();
        p.edit_branch("create", "dev", None).unwrap();
        let rep = p
            .copy_resource_to_branch("dev", "P", "main0001", false)
            .unwrap();
        assert!(rep.created_package);
        assert!(rep.copied_file);
        assert_eq!(rep.source_id, "main0001");
        assert_eq!(rep.name, "Main.xml");
        assert!(!rep.id.is_empty() && rep.id != rep.source_id);
        assert_eq!(
            std::fs::read_to_string(root.join("assets_dev/P/Main.xml")).unwrap(),
            std::fs::read_to_string(root.join("assets/P/Main.xml")).unwrap()
        );
        let branch_xml =
            std::fs::read_to_string(root.join("assets_dev/P/package_branch.xml")).unwrap();
        assert!(branch_xml.contains(&format!("id=\"{}\"", rep.id)));
        assert!(branch_xml.contains("exported=\"true\""));
        // 重复复制拒绝，且不覆盖已有分支文件。
        assert!(p
            .copy_resource_to_branch("dev", "P", "main0001", false)
            .is_err());
        // 分支视图里编辑只写分支文件。
        let view = Project::open_branch(&root, Some("dev")).unwrap();
        let pkg = view.package("P").unwrap();
        write(
            &root.join("assets_dev/P/Main.xml"),
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<component size=\"3,3\" marker=\"dev\"><displayList/></component>\n",
        );
        assert_eq!(
            view.load_component(pkg, "Main.xml")
                .unwrap()
                .doc
                .root
                .attr("marker"),
            Some("dev")
        );
        assert!(std::fs::read_to_string(root.join("assets/P/Main.xml"))
            .unwrap()
            .contains("marker=\"main\""));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn copy_resource_to_branch_dry_run_does_not_write() {
        let root = temp_project();
        write(
            &root.join("assets/P/package.xml"),
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<packageDescription id=\"pkg00001\">\n  <resources>\n    <component id=\"main0001\" name=\"Main.xml\" path=\"/\"/>\n  </resources>\n</packageDescription>\n",
        );
        write(
            &root.join("assets/P/Main.xml"),
            "<component size=\"2,2\"><displayList/></component>",
        );
        let p = Project::open(&root).unwrap();
        p.edit_branch("create", "dev", None).unwrap();
        let rep = p
            .copy_resource_to_branch("dev", "P", "main0001", true)
            .unwrap();
        assert!(rep.created_package);
        assert!(!root.join("assets_dev/P/package_branch.xml").exists());
        assert!(!root.join("assets_dev/P/Main.xml").exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_bad_names_and_duplicates() {
        let root = temp_project();
        let p = Project::open(&root).unwrap();
        assert!(p.edit_branch("create", "../x", None).is_err());
        p.edit_branch("create", "dev", None).unwrap();
        assert!(p.edit_branch("create", "dev", None).is_err());
        let _ = std::fs::remove_dir_all(&root);
    }
}
