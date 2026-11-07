//! `.fairypackage` 导入 / 导出。
//!
//! 官方资源包是一个 ZIP：根目录（或唯一的顶层目录）里有 `package.xml`，
//! 其余条目是包内资源文件。这里不依赖官方编辑器，按同一结构读写：
//! - 导出整包：把 `assets/<包>/` 下所有文件按相对路径写入 ZIP；
//! - 导入新包 / 已有包：解析 `package.xml`，校验条目路径，按资源清单落盘；
//! - 跨包 id 冲突时生成新的包 id，并把 `ui://<旧 id>` 改写成新 id。
//!
//! 入口只接受 ZIP 字节；HTTP 层负责 base64 / 服务器路径的读取。

use crate::projectedit::{normalize_path, unique_id, validate_package_name};
use crate::{write_atomic, Error, Project, ProjectLock, Result};
use fgui_xml::{parse, write_raw, Element, Node};
use serde::Serialize;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize)]
pub struct BundleResource {
    pub kind: String,
    pub name: String,
    pub path: String,
    pub size: u64,
    pub file: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct BundleInfo {
    pub package_id: String,
    pub resources: Vec<BundleResource>,
    pub files: usize,
    pub bytes: usize,
    /// 清单里登记了、ZIP 里找不到的文件；导入时会在写盘前拒绝。
    pub missing: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PackageExportReport {
    pub package: String,
    pub id: String,
    pub out: String,
    pub bytes: u64,
    pub files: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct PackageImportReport {
    pub package: String,
    pub id: String,
    pub dir: String,
    pub mode: String,
    pub resources: usize,
    pub files: usize,
    pub dry_run: bool,
}

struct Bundle {
    package_id: String,
    package_xml: String,
    entries: BTreeMap<String, Vec<u8>>,
    resources: Vec<Element>,
}

fn bundle_path(name: &str) -> Result<String> {
    let name = name.replace('\\', "/");
    let name = name.trim_start_matches("./").to_string();
    if name.is_empty() || name.starts_with('/') || name.contains(':') || name.contains('\0') {
        return Err(Error::Invalid(format!("资源包条目路径非法：{name}")));
    }
    if name
        .split('/')
        .any(|s| s.is_empty() || s == "." || s == "..")
    {
        return Err(Error::Invalid(format!("资源包条目路径非法：{name}")));
    }
    Ok(name)
}

fn read_bundle(bytes: &[u8]) -> Result<Bundle> {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes))
        .map_err(|e| Error::Invalid(format!("不是合法的 .fairypackage/ZIP：{e}")))?;
    let mut all = BTreeMap::new();
    let mut total = 0usize;
    for i in 0..archive.len() {
        let mut f = archive
            .by_index(i)
            .map_err(|e| Error::Invalid(format!("读取资源包条目失败：{e}")))?;
        if f.is_dir() {
            continue;
        }
        let name = bundle_path(f.name())?;
        let mut data = Vec::new();
        f.read_to_end(&mut data)?;
        total += data.len();
        if total > 256 * 1024 * 1024 {
            return Err(Error::Invalid("资源包超过 256 MB，已拒绝".into()));
        }
        all.insert(name, data);
    }
    let pkg_name = all
        .keys()
        .filter(|n| n.as_str() == "package.xml" || n.ends_with("/package.xml"))
        .min_by_key(|n| n.matches('/').count())
        .cloned()
        .ok_or_else(|| Error::Invalid("资源包里没有 package.xml".into()))?;
    let prefix = pkg_name
        .strip_suffix("package.xml")
        .unwrap_or_default()
        .to_string();
    let package_xml = all
        .remove(&pkg_name)
        .ok_or_else(|| Error::Invalid("资源包里没有 package.xml".into()))?;
    let text = String::from_utf8(package_xml)
        .map_err(|e| Error::Invalid(format!("package.xml 不是 UTF-8：{e}")))?;
    let doc = parse(&text).map_err(|e| Error::Invalid(format!("package.xml 解析失败：{e}")))?;
    if doc.root.name != "packageDescription" {
        return Err(Error::Invalid(format!(
            "package.xml 根节点不是 packageDescription：{}",
            doc.root.name
        )));
    }
    let package_id = doc.root.attr("id").unwrap_or_default().to_string();
    let resources: Vec<Element> = doc
        .root
        .elems()
        .find(|e| e.name == "resources")
        .map(|e| e.elems().cloned().collect())
        .unwrap_or_default();
    let mut entries = BTreeMap::new();
    for (name, data) in all {
        let Some(rest) = name.strip_prefix(&prefix) else {
            continue;
        };
        if rest.is_empty() {
            continue;
        }
        entries.insert(rest.to_string(), data);
    }
    Ok(Bundle {
        package_id,
        package_xml: text,
        entries,
        resources,
    })
}

fn resource_entry(bundle: &Bundle, res: &Element) -> Option<String> {
    let name = res.attr("name").unwrap_or_default();
    let path = res.attr("path").unwrap_or("/");
    let rel = format!("{}{}", path.trim_start_matches('/'), name);
    if bundle.entries.contains_key(&rel) {
        return Some(rel);
    }
    if bundle.entries.contains_key(name) {
        return Some(name.to_string());
    }
    None
}

fn bundle_info(bundle: &Bundle, bytes: usize) -> BundleInfo {
    let mut resources = Vec::new();
    let mut missing = Vec::new();
    for res in &bundle.resources {
        let name = res.attr("name").unwrap_or_default().to_string();
        let path = res.attr("path").unwrap_or("/").to_string();
        let file = resource_entry(bundle, res);
        let size = file
            .as_ref()
            .and_then(|f| bundle.entries.get(f))
            .map(|d| d.len() as u64)
            .unwrap_or(0);
        if file.is_none() {
            missing.push(format!("{}{}", path.trim_start_matches('/'), name));
        }
        resources.push(BundleResource {
            kind: res.name.clone(),
            name,
            path,
            size,
            file,
        });
    }
    BundleInfo {
        package_id: bundle.package_id.clone(),
        resources,
        files: bundle.entries.len() + 1,
        bytes,
        missing,
    }
}

fn display_path(path: &Path) -> String {
    let text = path.display().to_string();
    text.strip_prefix(r"\\?\\").unwrap_or(&text).to_string()
}

fn resolve_out(root: &Path, out: &Path) -> Result<PathBuf> {
    let root = std::fs::canonicalize(root)?;
    let requested = if out.is_absolute() {
        out.to_path_buf()
    } else {
        root.join(out)
    };
    let Some(name) = requested.file_name() else {
        return Err(Error::Invalid(format!(
            "导出路径没有文件名：{}",
            requested.display()
        )));
    };
    let parent = requested.parent().unwrap_or(&root);
    std::fs::create_dir_all(parent)?;
    let parent = std::fs::canonicalize(parent)?;
    if !parent.starts_with(&root) {
        return Err(Error::Invalid(format!(
            "导出文件必须位于工程目录内：{}",
            requested.display()
        )));
    }
    Ok(parent.join(name))
}

fn collect_files(dir: &Path, base: &Path, out: &mut Vec<(String, PathBuf)>) -> Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if name == "__MACOSX" || name == ".DS_Store" {
            continue;
        }
        if entry.file_type()?.is_dir() {
            collect_files(&path, base, out)?;
        } else if entry.file_type()?.is_file() {
            let rel = path
                .strip_prefix(base)
                .map_err(|_| Error::Invalid(format!("无法计算相对路径：{}", path.display())))?
                .to_string_lossy()
                .replace('\\', "/");
            out.push((rel, path));
        }
    }
    Ok(())
}

fn rewrite_ids(data: &[u8], name: &str, old_id: &str, new_id: &str) -> Vec<u8> {
    let text_like = name.ends_with(".xml") || name.ends_with(".fnt");
    if !text_like || old_id.is_empty() || old_id == new_id {
        return data.to_vec();
    }
    let text = String::from_utf8_lossy(data);
    let old_url = format!("ui://{old_id}");
    let new_url = format!("ui://{new_id}");
    let old_pkg = format!("pkg=\"{old_id}\"");
    let new_pkg = format!("pkg=\"{new_id}\"");
    text.replace(&old_url, &new_url)
        .replace(&old_pkg, &new_pkg)
        .into_bytes()
}

fn rewrite_imported_refs(
    data: &[u8],
    name: &str,
    old_pkg: &str,
    target_pkg: &str,
    id_map: &HashMap<String, String>,
) -> Vec<u8> {
    let text_like = name.ends_with(".xml") || name.ends_with(".fnt");
    if !text_like {
        return data.to_vec();
    }
    let mut text = String::from_utf8_lossy(data).into_owned();
    if !old_pkg.is_empty() && old_pkg != target_pkg {
        text = text.replace(&format!("ui://{old_pkg}"), &format!("ui://{target_pkg}"));
        text = text.replace(
            &format!("pkg=\"{old_pkg}\""),
            &format!("pkg=\"{target_pkg}\""),
        );
    }
    for (old_id, new_id) in id_map {
        if old_id.is_empty() || old_id == new_id {
            continue;
        }
        text = text.replace(&format!("src=\"{old_id}\""), &format!("src=\"{new_id}\""));
        // 包 id 可能已被上面替换成 target_pkg；两种前缀都处理。
        text = text.replace(
            &format!("ui://{target_pkg}{old_id}"),
            &format!("ui://{target_pkg}{new_id}"),
        );
        text = text.replace(
            &format!("ui://{old_pkg}{old_id}"),
            &format!("ui://{target_pkg}{new_id}"),
        );
    }
    text.into_bytes()
}

fn resources_elem_mut(doc: &mut fgui_xml::Document) -> Option<&mut Element> {
    doc.root.children.iter_mut().find_map(|n| match n {
        Node::Elem(e) if e.name == "resources" => Some(e),
        _ => None,
    })
}

impl Project {
    /// 整包导出为 `.fairypackage`（ZIP）；输出路径必须在工程目录内。
    pub fn export_package_bundle(&self, package: &str, out: &Path) -> Result<PackageExportReport> {
        let pkg = self.package(package)?;
        let out = resolve_out(&self.root, out)?;
        let _lock = ProjectLock::acquire(&self.root)?;
        let mut files = Vec::new();
        collect_files(pkg.dir(), pkg.dir(), &mut files)?;
        files.sort_by(|a, b| a.0.cmp(&b.0));
        if !files.iter().any(|(rel, _)| rel == "package.xml") {
            return Err(Error::Invalid(format!(
                "包 {} 缺少 package.xml",
                pkg.info.dir
            )));
        }
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        for (rel, path) in &files {
            zip.start_file(rel, options)
                .map_err(|e| Error::Io(format!("写入 ZIP 条目失败：{e}")))?;
            let data = std::fs::read(path)?;
            zip.write_all(&data)?;
        }
        let cursor = zip
            .finish()
            .map_err(|e| Error::Io(format!("结束 ZIP 失败：{e}")))?;
        let bytes = cursor.into_inner();
        write_atomic(&out, &bytes)?;
        Ok(PackageExportReport {
            package: pkg.info.dir.clone(),
            id: pkg.info.id.clone(),
            out: display_path(&out),
            bytes: bytes.len() as u64,
            files: files.len(),
        })
    }

    /// 只读检查资源包内容（对话框预览用），不落盘。
    pub fn inspect_package_bundle(&self, bytes: &[u8]) -> Result<BundleInfo> {
        let bundle = read_bundle(bytes)?;
        Ok(bundle_info(&bundle, bytes.len()))
    }

    /// 导入资源包。`package` 是新包名（new 模式）或目标包名（existing 模式）；
    /// `path` 是 existing 模式下的包内目标路径（如 `/imported/`）。
    pub fn import_package_bundle(
        &self,
        bytes: &[u8],
        mode: &str,
        package: Option<&str>,
        path: Option<&str>,
        dry_run: bool,
    ) -> Result<PackageImportReport> {
        let bundle = read_bundle(bytes)?;
        let info = bundle_info(&bundle, bytes.len());
        if !info.missing.is_empty() {
            return Err(Error::Invalid(format!(
                "资源包清单缺少文件：{}",
                info.missing.join(", ")
            )));
        }
        let mode = mode.trim().to_ascii_lowercase();
        if mode != "new" && mode != "existing" {
            return Err(Error::Invalid(format!("不支持的导入模式：{mode}")));
        }
        if dry_run {
            return Ok(PackageImportReport {
                package: package.unwrap_or_default().to_string(),
                id: info.package_id,
                dir: String::new(),
                mode,
                resources: info.resources.len(),
                files: info.files,
                dry_run: true,
            });
        }
        if mode == "new" {
            self.import_new_package(&bundle, &info, package)
        } else {
            self.import_into_package(&bundle, &info, package, path)
        }
    }

    fn import_new_package(
        &self,
        bundle: &Bundle,
        info: &BundleInfo,
        package: Option<&str>,
    ) -> Result<PackageImportReport> {
        let name = package.unwrap_or("").trim();
        validate_package_name(name)?;
        let _lock = ProjectLock::acquire(&self.root)?;
        let dir = self.root.join("assets").join(name);
        if dir.exists() {
            return Err(Error::Invalid(format!("包已存在：{}", dir.display())));
        }
        let existing: HashSet<String> = self.packages.iter().map(|p| p.info.id.clone()).collect();
        let new_id = if bundle.package_id.is_empty() || existing.contains(&bundle.package_id) {
            unique_id(
                &existing,
                &format!("bundle:{name}:{}", bundle.package_id),
                8,
            )
        } else {
            bundle.package_id.clone()
        };
        let mut pkg_doc = parse(&bundle.package_xml)
            .map_err(|e| Error::Invalid(format!("package.xml 解析失败：{e}")))?;
        pkg_doc.root.set_attr("id", &new_id);
        let pkg_text = write_raw(&pkg_doc);
        parse(&pkg_text).map_err(|e| Error::Invalid(format!("写回 package.xml 非法：{e}")))?;
        std::fs::create_dir_all(&dir)?;
        let result = (|| -> Result<()> {
            for (rel, data) in &bundle.entries {
                let target = dir.join(rel);
                if let Some(parent) = target.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                write_atomic(
                    &target,
                    &rewrite_ids(data, rel, &bundle.package_id, &new_id),
                )?;
            }
            write_atomic(&dir.join("package.xml"), pkg_text.as_bytes())?;
            Ok(())
        })();
        if let Err(e) = result {
            let _ = std::fs::remove_dir_all(&dir);
            return Err(e);
        }
        // 写完后重新解析一次，保证 package.xml 与资源文件都在。
        let check = std::fs::read_to_string(dir.join("package.xml"))?;
        let doc =
            parse(&check).map_err(|e| Error::Invalid(format!("导入后 package.xml 非法：{e}")))?;
        for res in doc.root.elems().flat_map(|e| e.elems()) {
            let rel = format!(
                "{}{}",
                res.attr("path").unwrap_or("/").trim_start_matches('/'),
                res.attr("name").unwrap_or_default()
            );
            if !dir.join(&rel).is_file() {
                let _ = std::fs::remove_dir_all(&dir);
                return Err(Error::Invalid(format!("导入后缺少资源文件：{rel}")));
            }
        }
        Ok(PackageImportReport {
            package: name.to_string(),
            id: new_id,
            dir: display_path(&dir),
            mode: "new".into(),
            resources: info.resources.len(),
            files: info.files,
            dry_run: false,
        })
    }

    fn import_into_package(
        &self,
        bundle: &Bundle,
        info: &BundleInfo,
        package: Option<&str>,
        path: Option<&str>,
    ) -> Result<PackageImportReport> {
        let target_name = package.unwrap_or("").trim();
        if target_name.is_empty() {
            return Err(Error::Invalid("导入到已有包时必须指定目标包".into()));
        }
        let target = self.package(target_name)?;
        let target_dir = target.dir().to_path_buf();
        let target_id = target.info.id.clone();
        let target_path = normalize_path(path.unwrap_or("/"))?;
        let _lock = ProjectLock::acquire(&self.root)?;
        let pkg_file = target_dir.join("package.xml");
        let old_pkg_text = std::fs::read_to_string(&pkg_file)?;
        let mut doc = parse(&old_pkg_text)
            .map_err(|e| Error::Invalid(format!("目标 package.xml 解析失败：{e}")))?;
        let mut ids: HashSet<String> = target.info.resources.iter().map(|r| r.id.clone()).collect();
        let mut files: Vec<(PathBuf, Vec<u8>, String)> = Vec::new();
        let mut new_elems: Vec<Element> = Vec::new();
        let mut id_map: HashMap<String, String> = HashMap::new();
        for res in &bundle.resources {
            let name = res.attr("name").unwrap_or_default().to_string();
            if name.is_empty() || name.contains(['/', '\\']) {
                return Err(Error::Invalid(format!("资源名非法：{name}")));
            }
            let file = resource_entry(bundle, res)
                .ok_or_else(|| Error::Invalid(format!("资源包缺少文件：{name}")))?;
            let data = bundle
                .entries
                .get(&file)
                .ok_or_else(|| Error::Invalid(format!("资源包缺少文件：{file}")))?;
            let rel = format!("{}{}", target_path.trim_start_matches('/'), name);
            let target_file = target_dir.join(&rel);
            if target_file.exists() {
                return Err(Error::Invalid(format!("目标资源已存在：{rel}")));
            }
            if target
                .info
                .resources
                .iter()
                .any(|r| r.path == target_path && r.name == name)
            {
                return Err(Error::Invalid(format!("目标包已登记资源：{rel}")));
            }
            let old_id = res.attr("id").unwrap_or("").to_string();
            let new_id = unique_id(&ids, &format!("{target_id}:{rel}:{old_id}"), 5);
            ids.insert(new_id.clone());
            let mut elem = res.clone();
            elem.set_attr("id", &new_id);
            elem.set_attr("name", &name);
            elem.set_attr("path", &target_path);
            new_elems.push(elem);
            id_map.insert(old_id, new_id);
            files.push((target_file, data.clone(), name));
        }
        for (_, data, name) in files.iter_mut() {
            *data = rewrite_imported_refs(data, name, &bundle.package_id, &target_id, &id_map);
        }
        let mut created: Vec<PathBuf> = Vec::new();
        for (file, data, _) in &files {
            if let Some(parent) = file.parent() {
                if let Err(e) = std::fs::create_dir_all(parent) {
                    for p in &created {
                        let _ = std::fs::remove_file(p);
                    }
                    return Err(e.into());
                }
            }
            if let Err(e) = write_atomic(file, data) {
                for p in &created {
                    let _ = std::fs::remove_file(p);
                }
                return Err(e);
            }
            created.push(file.clone());
        }
        let resources = resources_elem_mut(&mut doc)
            .ok_or_else(|| Error::Invalid("目标 package.xml 缺少 <resources>".into()))?;
        let tail = match resources.children.last() {
            Some(Node::Text(t)) if t.trim().is_empty() => {
                let t = t.clone();
                resources.children.pop();
                t
            }
            _ => "
"
            .to_string(),
        };
        for elem in new_elems {
            resources.children.push(Node::Text(
                "
    "
                .into(),
            ));
            resources.children.push(Node::Elem(elem));
        }
        resources.children.push(Node::Text(tail));
        let text = write_raw(&doc);
        if let Err(e) = parse(&text) {
            for p in &created {
                let _ = std::fs::remove_file(p);
            }
            return Err(Error::Invalid(format!("写入后 package.xml 非法：{e}")));
        }
        if let Err(e) = write_atomic(&pkg_file, text.as_bytes()) {
            for p in &created {
                let _ = std::fs::remove_file(p);
            }
            return Err(e);
        }
        Ok(PackageImportReport {
            package: target_name.to_string(),
            id: target_id,
            dir: display_path(&target_dir),
            mode: "existing".into(),
            resources: info.resources.len(),
            files: info.files,
            dry_run: false,
        })
    }
}
