//! 导入事务：快照包目录 → 执行导入 → 跑 FGUI 校验 → 有新增错误则回滚。
//!
//! 约束：导入流程只会**新增**文件并改写 `package.xml`，不会覆盖既有文件
//! （各 importer 遇到同名目标会直接报 Conflict）。因此回滚只需：
//! 恢复 `package.xml` 原字节 + 删除快照之后新增的文件/空目录。

use crate::Error;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

pub(crate) struct PackageTxn {
    dir: PathBuf,
    package_xml: Vec<u8>,
    files: HashSet<PathBuf>,
    dirs: HashSet<PathBuf>,
}

fn walk(root: &Path, files: &mut HashSet<PathBuf>, dirs: &mut HashSet<PathBuf>) -> Result<(), Error> {
    for entry in std::fs::read_dir(root)? {
        let entry = entry?;
        let path = entry.path();
        let file_type = entry.file_type()?;
        if file_type.is_dir() {
            dirs.insert(path.clone());
            walk(&path, files, dirs)?;
        } else {
            // 符号链接按文件处理，不递归到包外。
            files.insert(path);
        }
    }
    Ok(())
}

impl PackageTxn {
    pub(crate) fn begin(dir: &Path) -> Result<Self, Error> {
        let package_xml = std::fs::read(dir.join("package.xml"))
            .map_err(|e| Error::Io(format!("快照 package.xml 失败：{e}")))?;
        let mut files = HashSet::new();
        let mut dirs = HashSet::new();
        walk(dir, &mut files, &mut dirs)?;
        Ok(Self {
            dir: dir.to_path_buf(),
            package_xml,
            files,
            dirs,
        })
    }

    /// 恢复 `package.xml`，再删除本次新增的文件与空目录。
    /// 优先恢复包清单：即使后续删除因占用失败，包也不会停在半登记状态。
    pub(crate) fn rollback(&self) -> Result<(), Error> {
        std::fs::write(self.dir.join("package.xml"), &self.package_xml)
            .map_err(|e| Error::Io(format!("回滚 package.xml 失败：{e}")))?;

        let mut current_files = HashSet::new();
        let mut current_dirs = HashSet::new();
        walk(&self.dir, &mut current_files, &mut current_dirs)?;

        let mut first_error = None;
        for path in current_files.difference(&self.files) {
            if let Err(e) = std::fs::remove_file(path) {
                first_error.get_or_insert_with(|| {
                    format!("回滚删除 {} 失败：{e}", path.display())
                });
            }
        }

        let mut extra_dirs: Vec<&PathBuf> = current_dirs.difference(&self.dirs).collect();
        // 先删深层目录。
        extra_dirs.sort_by_key(|p| std::cmp::Reverse(p.components().count()));
        for dir in extra_dirs {
            let empty = std::fs::read_dir(dir)
                .map(|mut it| it.next().is_none())
                .unwrap_or(false);
            if empty {
                if let Err(e) = std::fs::remove_dir(dir) {
                    first_error.get_or_insert_with(|| {
                        format!("回滚删除目录 {} 失败：{e}", dir.display())
                    });
                }
            }
        }
        match first_error {
            Some(message) => Err(Error::Io(message)),
            None => Ok(()),
        }
    }
}

fn issue_keys(project_root: &Path) -> Result<HashSet<String>, Error> {
    let project = fgui_model::Project::open(project_root)
        .map_err(|e| Error::Invalid(format!("FGUI 校验无法加载工程：{e}")))?;
    Ok(project
        .validate()
        .into_iter()
        .filter(|i| i.level == "error")
        .map(|i| {
            format!(
                "{}|{}|{}|{}|{}",
                i.kind, i.package, i.component, i.element, i.message
            )
        })
        .collect())
}

/// 执行导入；成功后跑 FGUI 校验，若出现**新增** error 级问题则回滚。
pub(crate) fn import_guarded<T>(
    project_root: &Path,
    package_dir: &Path,
    run: impl FnOnce() -> Result<T, Error>,
) -> Result<T, Error> {
    // 与属性/结构编辑共用同一把工程锁：导入也是「读-改-写」。
    let _lock = fgui_model::ProjectLock::acquire(project_root)
        .map_err(|e| Error::Invalid(e.to_string()))?;
    let txn = PackageTxn::begin(package_dir)?;
    let before = issue_keys(project_root)?;
    match run() {
        Ok(value) => {
            let after = issue_keys(project_root)?;
            let mut new_issues: Vec<String> = after.difference(&before).cloned().collect();
            new_issues.sort();
            if new_issues.is_empty() {
                return Ok(value);
            }
            txn.rollback()?;
            Err(Error::Invalid(format!(
                "导入后 FGUI 校验发现 {} 个新错误，已回滚：\n{}",
                new_issues.len(),
                new_issues.join("\n")
            )))
        }
        Err(e) => {
            // 导入中途失败也回滚，避免留下半登记的包。
            if let Err(rollback) = txn.rollback() {
                return Err(Error::Io(format!("{e}；回滚也失败：{rollback}")));
            }
            Err(e)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::register_entry;

    fn project(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!(
            "fgui-txn-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let pkg = root.join("assets/Test");
        std::fs::create_dir_all(&pkg).unwrap();
        std::fs::write(
            pkg.join("package.xml"),
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<packageDescription id=\"testpkg1\">\n  <resources>\n    <component id=\"old1\" name=\"Old.xml\" path=\"/\"/>\n  </resources>\n</packageDescription>\n",
        )
        .unwrap();
        std::fs::write(
            pkg.join("Old.xml"),
            "<component size=\"10,10\"><displayList/></component>\n",
        )
        .unwrap();
        root
    }

    #[test]
    fn rollback_restores_package_and_removes_new_files() {
        let root = project("rollback");
        let pkg = root.join("assets/Test");
        let txn = PackageTxn::begin(&pkg).unwrap();

        std::fs::write(pkg.join("New.xml"), "<component size=\"1,1\"/>").unwrap();
        std::fs::create_dir_all(pkg.join("sub/deep")).unwrap();
        std::fs::write(pkg.join("sub/deep/extra.txt"), "x").unwrap();
        std::fs::write(
            pkg.join("package.xml"),
            "<packageDescription id=\"changed\"/>",
        )
        .unwrap();

        txn.rollback().unwrap();
        assert!(!pkg.join("New.xml").exists());
        assert!(!pkg.join("sub").exists());
        assert!(pkg.join("Old.xml").is_file());
        let xml = std::fs::read_to_string(pkg.join("package.xml")).unwrap();
        assert!(xml.contains("testpkg1"), "{xml}");
        assert!(!xml.contains("changed"), "{xml}");
    }

    #[test]
    fn guard_rolls_back_when_import_adds_validation_error() {
        let root = project("guard-fail");
        let pkg = root.join("assets/Test");
        let result: Result<(), Error> = import_guarded(&root, &pkg, || {
            std::fs::write(
                pkg.join("Bad.xml"),
                "<component size=\"10,10\"><displayList><image src=\"missing\"/></displayList></component>\n",
            )?;
            register_entry(&pkg, "component", "Bad.xml", "/", false, &[])?;
            Ok(())
        });
        let err = result.unwrap_err().to_string();
        assert!(err.contains("unknown_src"), "{err}");
        assert!(!pkg.join("Bad.xml").exists());
        let xml = std::fs::read_to_string(pkg.join("package.xml")).unwrap();
        assert!(!xml.contains("Bad.xml"), "{xml}");
    }

    #[test]
    fn guard_allows_preexisting_errors() {
        let root = project("guard-existing");
        let pkg = root.join("assets/Test");
        // 预先制造一个与本次导入无关的 error。
        std::fs::write(
            pkg.join("Old.xml"),
            "<component size=\"10,10\"><displayList><image src=\"missing\"/></displayList></component>
",
        )
        .unwrap();
        import_guarded(&root, &pkg, || {
            std::fs::write(
                pkg.join("Good.xml"),
                "<component size=\"10,10\"><displayList/></component>
",
            )?;
            register_entry(&pkg, "component", "Good.xml", "/", false, &[])?;
            Ok(())
        })
        .unwrap();
        assert!(pkg.join("Good.xml").is_file());
    }

    #[test]
    fn guard_keeps_valid_import() {
        let root = project("guard-ok");
        let pkg = root.join("assets/Test");
        import_guarded(&root, &pkg, || {
            std::fs::write(
                pkg.join("Good.xml"),
                "<component size=\"10,10\"><displayList/></component>\n",
            )?;
            register_entry(&pkg, "component", "Good.xml", "/", false, &[])?;
            Ok(())
        })
        .unwrap();
        assert!(pkg.join("Good.xml").is_file());
        assert!(std::fs::read_to_string(pkg.join("package.xml"))
            .unwrap()
            .contains("Good.xml"));
    }
}