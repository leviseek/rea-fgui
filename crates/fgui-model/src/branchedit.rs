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
