//! 资源管理：重命名 / 移动 / 删除 / 复制（文件 + package.xml）。
//!
//! 资源 id 不变时，组件里的 `src` 引用仍然有效；`fileName` 只是显示缓存。
//! 所有写入走工程锁、原子写；文件失败时尽量回滚已改的文件名。

use crate::{Error, Project, ProjectLock, Result};
use fgui_xml::{escape, parse, write_raw, write_raw_element, Attr, Document, Element, Node};
use serde::Serialize;
use std::collections::HashSet;
use std::path::Path;

#[derive(Debug, Clone, Serialize)]
pub struct ResourceEditReport {
    pub id: String,
    pub name: String,
    pub path: String,
    pub file: Option<String>,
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

fn resource_elem<'a>(doc: &'a mut Document, key: &str) -> Option<&'a mut Element> {
    let res = resources_mut(doc)?;
    res.children.iter_mut().find_map(|n| match n {
        Node::Elem(e) if e.attr("id") == Some(key) || e.attr("name") == Some(key) => Some(e),
        _ => None,
    })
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

impl Project {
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
        if old_path.is_file() && old_path != new_path {
            if let Some(parent) = new_path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::rename(&old_path, &new_path)?;
        }
        let text = std::fs::read_to_string(&pkg_file)?;
        let mut doc = parse(&text)?;
        if let Some(el) = resource_elem(&mut doc, &res.id) {
            set_attr(el, "path", &path);
        }
        if let Err(e) = write_pkg(&doc, &pkg_file) {
            if old_path.is_file() {
                let _ = std::fs::rename(&new_path, &old_path);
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
        let existing: HashSet<String> = pkg.info.resources.iter().map(|r| r.id.clone()).collect();
        let id = next_id(&existing, &format!("{package}:copy:{}", res.id));
        if src.is_file() {
            if let Some(parent) = dst.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::copy(&src, &dst)?;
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
}
