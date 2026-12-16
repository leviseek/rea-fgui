//! 工程级资源创建：新建包 / 新建组件。
//!
//! 与属性/结构编辑共用同一把工程写锁；`package.xml` 与组件文件都走原子写。
//! 只负责「登记 + 落盘」，不做导入（PSD/Spine 等由 `fgui-import` 负责）。

mod extract;
use crate::{Error, Project, ProjectLock, Result};
use fgui_xml::{escape, parse};
use serde::Serialize;
use std::collections::HashSet;
use std::path::Path;

#[derive(Debug, Clone, Serialize)]
pub struct CreatePackageReport {
    pub id: String,
    pub name: String,
    pub dir: String,
    pub file: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct CreateComponentReport {
    pub id: String,
    pub package: String,
    pub name: String,
    pub path: String,
    pub file: String,
    pub size: String,
}

fn fnv(s: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

fn base36(mut n: u64, width: usize) -> String {
    const A: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let mut s = vec![b'0'; width];
    for slot in s.iter_mut().rev() {
        *slot = A[(n % 36) as usize];
        n /= 36;
    }
    String::from_utf8(s).unwrap_or_else(|_| "0".repeat(width))
}

pub(crate) fn unique_id(existing: &HashSet<String>, seed: &str, width: usize) -> String {
    let mut n = fnv(seed);
    loop {
        let id = base36(n, width);
        if !existing.contains(&id) {
            return id;
        }
        n = n.wrapping_add(1);
    }
}

pub(crate) fn validate_package_name(name: &str) -> Result<()> {
    let name = name.trim();
    if name.is_empty() {
        return Err(Error::Invalid("包名不能为空".into()));
    }
    if !name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return Err(Error::Invalid(format!(
            "包名必须是 ASCII 字母/数字/下划线/短横线：{name}"
        )));
    }
    Ok(())
}

pub(crate) fn normalize_path(path: &str) -> Result<String> {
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

pub(super) fn validate_component_name(name: &str) -> Result<String> {
    let name = name.trim();
    if name.is_empty() {
        return Err(Error::Invalid("组件名不能为空".into()));
    }
    if name.contains(['/', '\\']) || name == "." || name == ".." {
        return Err(Error::Invalid(format!("非法组件名：{name}")));
    }
    if !name.is_ascii() {
        return Err(Error::Invalid(format!(
            "FGUI 组件名必须是 ASCII：{name}（中文名请先重命名）"
        )));
    }
    if name.to_ascii_lowercase().ends_with(".xml") {
        Ok(name.to_string())
    } else {
        Ok(format!("{name}.xml"))
    }
}

fn add_resource_line(pkg_file: &Path, kind: &str, id: &str, name: &str, path: &str) -> Result<()> {
    let text = std::fs::read_to_string(pkg_file)?;
    let out = resource_line(&text, kind, id, name, path)?;
    crate::atomic::BatchWrite::new(vec![(pkg_file.to_owned(),text.into_bytes(),out.into_bytes())]).commit()
}

fn resource_line(text:&str,kind:&str,id:&str,name:&str,path:&str)->Result<String>{
    let close = "</resources>";
    let pos = text
        .rfind(close)
        .ok_or_else(|| Error::Invalid("package.xml 缺少 </resources>".into()))?;
    // A compact package may put other XML on the closing tag's line.
    // Insert before the tag in that case, never before its parent element.
    let line_start=text[..pos].rfind('\n').map_or(0,|i|i+1);
    let line_start=if text[line_start..pos].trim().is_empty(){line_start}else{pos};
    let close_indent = &text[line_start..pos];
    let indent = if close_indent.trim().is_empty() {
        format!("{close_indent}  ")
    } else {
        "    ".to_string()
    };
    let nl = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let line = format!(
        "<{kind} id=\"{}\" name=\"{}\" path=\"{}\"/>",
        escape(id),
        escape(name),
        escape(path)
    );
    let mut out = String::with_capacity(text.len() + line.len() + 32);
    out.push_str(&text[..line_start]);
    out.push_str(&indent);
    out.push_str(&line);
    out.push_str(nl);
    out.push_str(&text[line_start..]);
    parse(&out).map_err(|e| Error::Invalid(format!("package.xml 非法：{e}")))?;
    Ok(out)
}

impl Project {
    /// 新建一个空包（`assets/<name>/package.xml`）。
    pub fn create_package(&self, name: &str) -> Result<CreatePackageReport> {
        let name = name.trim();
        validate_package_name(name)?;
        let _lock = ProjectLock::acquire(&self.root)?;
        let dir = self.root.join("assets").join(name);
        if dir.exists() {
            return Err(Error::Invalid(format!("包已存在：{}", dir.display())));
        }
        let mut ids: HashSet<String> = self.packages.iter().map(|p| p.info.id.clone()).collect();
        let id = unique_id(&ids, &format!("package:{name}"), 8);
        ids.insert(id.clone());
        std::fs::create_dir_all(&dir)?;
        let pkg_text = format!(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<packageDescription id=\"{id}\">\n  <resources>\n  </resources>\n  <publish name=\"{}\"/>\n</packageDescription>\n",
            escape(name)
        );
        let pkg_file = dir.join("package.xml");
        crate::write_atomic(&pkg_file, pkg_text.as_bytes())?;
        Ok(CreatePackageReport {
            id,
            name: name.to_string(),
            dir: dir.display().to_string(),
            file: pkg_file.display().to_string(),
        })
    }

    /// 在已有包里创建一个空白组件，并登记到 `package.xml`。
    pub fn create_component(
        &self,
        package: &str,
        name: &str,
        path: &str,
        width: i32,
        height: i32,
        extension: Option<&str>,
    ) -> Result<CreateComponentReport> {
        let pkg = self.package(package)?;
        let name = validate_component_name(name)?;
        let path = normalize_path(path)?;
        if width <= 0 || height <= 0 {
            return Err(Error::Invalid("组件宽高必须大于 0".into()));
        }
        let extension = extension
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string);
        if let Some(ext) = &extension {
            const ALLOWED: &[&str] = &[
                "Button",
                "Label",
                "ComboBox",
                "ProgressBar",
                "Slider",
                "ScrollBar",
            ];
            if !ALLOWED.contains(&ext.as_str()) {
                return Err(Error::Invalid(format!(
                    "未知组件扩展：{ext}（支持 Button/Label/ComboBox/ProgressBar/Slider/ScrollBar）"
                )));
            }
        }
        let main_pkg_dir = self.root.join("assets").join(&pkg.info.dir);
        let branch = self.branch.clone();
        if let Some(branch) = &branch {
            if pkg.branch_package_file().is_none() {
                // 在分支里新建资源时自动补上该包的分支数据库（官方右键创建分支的等价动作）。
                self.create_package_branch(branch, package, false)?;
            }
        }
        let _lock = ProjectLock::acquire(&self.root)?;
        let (pkg_dir, registry_file) = match &branch {
            Some(branch) => {
                let dir = self
                    .root
                    .join(format!("assets_{branch}"))
                    .join(&pkg.info.dir);
                if !dir.is_dir() {
                    return Err(Error::NotFound(format!("分支包目录 {}", dir.display())));
                }
                let registry = dir.join("package_branch.xml");
                (dir, registry)
            }
            None => (main_pkg_dir.clone(), main_pkg_dir.join("package.xml")),
        };
        let target_dir = pkg_dir.join(path.trim_start_matches('/'));
        let target = target_dir.join(&name);
        if target.exists() {
            return Err(Error::Invalid(format!(
                "组件文件已存在：{}",
                target.display()
            )));
        }
        if let Some(existing) = pkg
            .info
            .resources
            .iter()
            .find(|r| r.path == path && r.name == name)
        {
            if branch.is_none() || existing.branch_owned {
                return Err(Error::Invalid(format!("资源已登记：{path}{name}")));
            }
        }
        let mut ids: HashSet<String> = pkg.info.resources.iter().map(|r| r.id.clone()).collect();
        let id = unique_id(&ids, &format!("component:{package}:{path}:{name}"), 5);
        ids.insert(id.clone());
        let ext_attr = extension
            .as_ref()
            .map(|e| format!(" extention=\"{}\"", escape(e)))
            .unwrap_or_default();
        let ext_body = extension
            .as_ref()
            .map(|e| format!("  <{e}/>\n"))
            .unwrap_or_default();
        let body = format!(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<component size=\"{width},{height}\"{ext_attr}>\n  <displayList>\n  </displayList>\n{ext_body}</component>\n"
        );
        std::fs::create_dir_all(&target_dir)?;
        crate::write_atomic(&target, body.as_bytes())?;
        // 组件文件写入后若登记文件失败，删除本次新增的文件，避免孤儿。
        if let Err(e) = add_resource_line(&registry_file, "component", &id, &name, &path) {
            let _ = std::fs::remove_file(&target);
            return Err(e);
        }
        parse(&body).map_err(|e| Error::Invalid(format!("生成的组件 XML 非法：{e}")))?;
        Ok(CreateComponentReport {
            id,
            package: pkg.info.dir.clone(),
            name,
            path,
            file: target.display().to_string(),
            size: format!("{width},{height}"),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn temp_project(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!(
            "fgui-projectedit-{tag}-{}-{}",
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
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\r\n<packageDescription id=\"testpkg\">\r\n  <resources>\r\n  </resources>\r\n  <publish name=\"Test\"/>\r\n</packageDescription>\r\n",
        )
        .unwrap();
        root
    }

    #[test]
    fn creates_package_and_component() {
        let root = temp_project("create");
        let project = Project::open(&root).unwrap();
        let pkg = project.create_package("NewPack").unwrap();
        assert_eq!(pkg.id.len(), 8);
        assert!(root.join("assets/NewPack/package.xml").is_file());
        let reloaded = Project::open(&root).unwrap();
        assert!(reloaded.package("NewPack").is_ok());

        let comp = project
            .create_component("Test", "MyCom", "/sub/", 120, 80, Some("Button"))
            .unwrap();
        assert_eq!(comp.name, "MyCom.xml");
        assert!(root.join("assets/Test/sub/MyCom.xml").is_file());
        let text = std::fs::read_to_string(root.join("assets/Test/sub/MyCom.xml")).unwrap();
        assert!(text.contains("size=\"120,80\""));
        assert!(text.contains("extention=\"Button\""));
        let pkg_text = std::fs::read_to_string(root.join("assets/Test/package.xml")).unwrap();
        assert!(pkg_text.contains("name=\"MyCom.xml\""));
        assert!(pkg_text.contains("\r\n"));
        parse(&pkg_text).unwrap();
    }

    #[test]
    fn creates_component_in_active_branch_without_touching_main() {
        let root = temp_project("branch");
        std::fs::create_dir_all(root.join("assets_dev")).unwrap();
        let project = Project::open_branch(&root, Some("dev")).unwrap();
        let comp = project
            .create_component("Test", "BranchCom", "/sub/", 32, 24, None)
            .unwrap();
        assert_eq!(comp.name, "BranchCom.xml");
        assert!(comp.file.contains("assets_dev") && comp.file.ends_with("BranchCom.xml"));
        assert!(root.join("assets_dev/Test/sub/BranchCom.xml").is_file());
        let main_pkg = std::fs::read_to_string(root.join("assets/Test/package.xml")).unwrap();
        assert!(
            !main_pkg.contains("BranchCom.xml"),
            "主干 package.xml 不应登记分支组件"
        );
        let branch_pkg =
            std::fs::read_to_string(root.join("assets_dev/Test/package_branch.xml")).unwrap();
        assert!(branch_pkg.contains("BranchCom.xml"));
        let view = Project::open_branch(&root, Some("dev")).unwrap();
        let pkg = view.package("Test").unwrap();
        let res = pkg.resource_by_name("BranchCom.xml").unwrap();
        assert!(res.branch_owned);
        assert_eq!(
            view.load_component(pkg, "BranchCom.xml")
                .unwrap()
                .doc
                .root
                .attr("size"),
            Some("32,24")
        );
        assert!(Project::open(&root)
            .unwrap()
            .package("Test")
            .unwrap()
            .resource_by_name("BranchCom.xml")
            .is_none());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_duplicate_component_and_bad_names() {
        let root = temp_project("reject");
        let project = Project::open(&root).unwrap();
        project
            .create_component("Test", "A", "/", 10, 10, None)
            .unwrap();
        assert!(project
            .create_component("Test", "A", "/", 10, 10, None)
            .is_err());
        assert!(project
            .create_component("Test", "中文", "/", 10, 10, None)
            .is_err());
        assert!(project.create_package("bad name").is_err());
    }
}
