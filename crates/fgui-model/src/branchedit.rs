//! 项目分支目录：`assets_<name>` 的清单 / 新建 / 重命名 / 删除。
//!
//! 只做工程级目录操作（官方编辑器的分支内容仍由 `package_branch.xml` 描述）；
//! 新建得到的是空分支目录，之后可用官方编辑器或后续导入流程补包。

use crate::{Error, Project, ProjectLock, Result};
use serde::Serialize;
use std::path::Path;

#[derive(Debug, Clone, Serialize)]
pub struct BranchReport {
    pub branch: String,
    pub dir: String,
}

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
    fn rejects_bad_names_and_duplicates() {
        let root = temp_project();
        let p = Project::open(&root).unwrap();
        assert!(p.edit_branch("create", "../x", None).is_err());
        p.edit_branch("create", "dev", None).unwrap();
        assert!(p.edit_branch("create", "dev", None).is_err());
        let _ = std::fs::remove_dir_all(&root);
    }
}
