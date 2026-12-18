//! Move one registered file or a whole registered subtree. Check all consumers
//! before reserving the destination and swapping the registries together.
use super::*;
use crate::atomic::BatchWrite;
use std::{collections::BTreeMap, fs, path::PathBuf};

fn safe_dir(base: &Path, path: &str) -> Result<PathBuf> {
    if !path.starts_with('/')
        || path.contains("//")
        || path.contains(['\\', ':', '*', '?', '"', '<', '>', '|'])
        || path.chars().any(char::is_control)
        || path
            .split('/')
            .any(|s| s.ends_with('.') || s.ends_with(' '))
    {
        return Err(Error::Invalid("请输入合法的包内目录".into()));
    }
    let mut out = base.to_owned();
    for part in path.split('/').filter(|x| !x.is_empty()) {
        out.push(part);
        if out.try_exists()?
            && (!out.is_dir()
                || fs::symlink_metadata(&out)?.file_type().is_symlink()
                || !out.canonicalize()?.starts_with(base.canonicalize()?))
        {
            return Err(Error::Invalid("目录不是包内普通目录".into()));
        }
    }
    Ok(out)
}
fn rewrite(
    el: &mut Element,
    owner: &str,
    src: &str,
    dst: &str,
    paths: &BTreeMap<String, String>,
    moving_component: bool,
) -> Result<bool> {
    let mut changed = false;
    let local = el.attr("pkg").filter(|s| !s.is_empty()).is_none();
    if let Some(id) = el.attr("src").map(str::to_owned) {
        if el.attr("pkg").filter(|s| !s.is_empty()).unwrap_or(owner) == src
            && paths.contains_key(&id)
        {
            if el.attr("fileName").is_some() {
                el.set_attr("fileName", &paths[&id]);
                changed = true;
            }
            if src != dst {
                if owner == dst || moving_component {
                    el.remove_attr("pkg");
                } else {
                    el.set_attr("pkg", dst);
                }
                changed = true;
            }
        } else if moving_component && local && !id.is_empty() {
            el.set_attr("pkg", src);
            changed = true;
        }
    }
    if src != dst {
        let prefix = format!("ui://{src}");
        let attrs = el
            .attrs
            .iter()
            .filter(|a| {
                !matches!(
                    a.name.as_str(),
                    "text" | "title" | "name" | "prompt" | "tooltips"
                )
            })
            .map(|a| (a.name.clone(), a.value.clone()))
            .collect::<Vec<_>>();
        for (key, value) in attrs {
            if !value.contains(&prefix) {
                continue;
            }
            let mut result = String::new();
            let mut rest = value.as_str();
            while let Some((left, right)) = rest.split_once(&prefix) {
                result.push_str(left);
                let end = right
                    .find(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                    .unwrap_or(right.len());
                let id = &right[..end];
                if paths.contains_key(id) {
                    result.push_str(&format!("ui://{dst}"));
                } else {
                    result.push_str(&prefix);
                }
                rest = right;
            }
            result.push_str(rest);
            if result != value {
                el.set_attr(&key, &result);
                changed = true;
            }
        }
    }
    for child in el.children_mut() {
        changed |= rewrite(child, owner, src, dst, paths, moving_component)?;
    }
    Ok(changed)
}
impl Project {
    fn check_transfer_catalog(&self) -> Result<()> {
        let current = Project::open_branch(&self.root, None)?;
        if current.branch.is_some()
            || current.packages.len() != self.packages.len()
            || self.packages.iter().any(|old| {
                current.package_by_id(&old.info.id).is_none_or(|new| {
                    new.info.dir != old.info.dir
                        || old.info.resources.len() != new.info.resources.len()
                        || old.info.resources.iter().any(|r| {
                            new.resource_by_id(&r.id).is_none_or(|v| {
                                v.path != r.path || v.name != r.name || v.kind != r.kind
                            })
                        })
                })
            })
        {
            return Err(Error::Invalid("工程资源登记已变化，请重新打开".into()));
        }
        for pkg in &current.packages {
            let root = pkg.dir().canonicalize()?;
            if !root.starts_with(self.root.join("assets").canonicalize()?)
                || fs::symlink_metadata(pkg.dir().join("package.xml"))?
                    .file_type()
                    .is_symlink()
            {
                return Err(Error::Invalid("资源包路径无效".into()));
            }
        }
        Ok(())
    }
    pub fn transfer_resource(
        &self,
        source: &str,
        key: &str,
        target: &str,
        directory: &str,
        folder: bool,
        opened: &[(String, String)],
    ) -> Result<()> {
        reject_branch_view(self, "移动资源")?;
        let _lock = ProjectLock::acquire(&self.root)?;
        self.check_transfer_catalog()?;
        let src = self.package(source)?;
        let dst = self.package(target)?;
        let cross = src.info.id != dst.info.id;
        if cross
            && (!src.info.id.is_ascii()
                || src.info.id.len() != 8
                || !dst.info.id.is_ascii()
                || dst.info.id.len() != 8)
        {
            return Err(Error::Invalid("包 ID 必须为八位 ASCII".into()));
        }
        if cross == folder {
            return Err(Error::Invalid(
                "请选择不同的目标包，文件夹仅支持包内移动".into(),
            ));
        }
        let base = self.root.join("assets").canonicalize()?;
        for pkg in [src, dst] {
            if !pkg.dir().canonicalize()?.starts_with(&base) {
                return Err(Error::Invalid("包路径越界".into()));
            }
        }
        let res = src
            .resource_by_id(key)
            .ok_or_else(|| Error::NotFound(key.into()))?;
        let directory = normalize_path(directory)?;
        let folder_dest = safe_dir(dst.dir(), &directory)?;
        let (from, to) = if folder {
            if res.path == "/"
                || directory == "/"
                || directory
                    .to_lowercase()
                    .starts_with(&res.path.to_lowercase())
            {
                return Err(Error::Invalid("不能移动包根目录或移入自身".into()));
            }
            (safe_dir(src.dir(), &res.path)?, folder_dest)
        } else {
            validate_name(&res.name)?;
            if !matches!(
                res.kind.as_str(),
                "image" | "sound" | "component" | "movieclip"
            ) {
                return Err(Error::Invalid(
                    "仅支持图片、声音、组件和序列帧跨包移动".into(),
                ));
            }
            (src.resource_file(res), folder_dest.join(&res.name))
        };
        if to.try_exists()?
            || !from.canonicalize()?.starts_with(src.dir().canonicalize()?)
            || fs::symlink_metadata(&from)?.file_type().is_symlink()
        {
            return Err(Error::Invalid("目标已存在或源路径无效".into()));
        }
        // Directory renames must not take unregistered files along with them.
        if folder {
            let known = src
                .info
                .resources
                .iter()
                .filter(|r| r.path.starts_with(&res.path))
                .map(|r| src.resource_file(r))
                .collect::<HashSet<_>>();
            let mut todo = vec![from.clone()];
            while let Some(path) = todo.pop() {
                for item in fs::read_dir(path)? {
                    let item = item?;
                    let kind = item.file_type()?;
                    if kind.is_dir() {
                        todo.push(item.path());
                    } else if !kind.is_file() || !known.contains(&item.path()) {
                        return Err(Error::Invalid(format!(
                            "目录包含未登记文件或链接：{}",
                            item.path().display()
                        )));
                    }
                }
            }
        }
        if !folder
            && (!from.is_file()
                || from.canonicalize()? == src.dir().join("package.xml").canonicalize()?)
        {
            return Err(Error::Invalid("无效资源文件".into()));
        }
        let mut paths = BTreeMap::new();
        let registry = src.dir().join("package.xml");
        let before = fs::read_to_string(&registry)?;
        let mut xml = parse(&before)?;
        for r in src.info.resources.iter().filter(|r| {
            if folder {
                r.path.starts_with(&res.path)
            } else {
                r.id == key
            }
        }) {
            if opened.iter().any(|(p, c)| p == &src.info.id && c == &r.id) {
                return Err(Error::Invalid(format!("请先关闭 {}", r.name)));
            }
            let sub = if folder {
                r.path.strip_prefix(&res.path).unwrap()
            } else {
                ""
            };
            let newpath = format!("{directory}{sub}");
            if dst.info.resources.iter().any(|v| {
                cross && v.id == r.id
                    || v.name.eq_ignore_ascii_case(&r.name) && v.path.eq_ignore_ascii_case(&newpath)
            }) {
                return Err(Error::Invalid(format!(
                    "目标存在同名资源或相同 ID：{}",
                    r.name
                )));
            }
            let elem =
                resource_elem(&mut xml, &r.id).ok_or_else(|| Error::NotFound(r.id.clone()))?;
            if elem.attr("id") != Some(r.id.as_str())
                || elem.attr("name") != Some(r.name.as_str())
                || elem.attr("path").unwrap_or("/") != r.path
            {
                return Err(Error::Invalid("资源登记已变化".into()));
            }
            elem.set_attr("path", &newpath);
            paths.insert(
                r.id.clone(),
                format!("{}{}", newpath.trim_start_matches('/'), r.name),
            );
        }
        if paths.is_empty() {
            return Err(Error::Invalid("没有可移动的资源".into()));
        }
        let mut writes = Vec::new();
        if cross {
            let dest = dst.dir().join("package.xml");
            let raw = fs::read_to_string(&dest)?;
            let mut reg = parse(&raw)?;
            let resources =
                resources_mut(&mut xml).ok_or_else(|| Error::Invalid("源包缺少资源表".into()))?;
            let i = resources
                .children
                .iter()
                .position(|n| matches!(n,Node::Elem(e) if e.attr("id")==Some(key)))
                .ok_or_else(|| Error::NotFound(key.into()))?;
            let node = resources.children.remove(i);
            let table =
                resources_mut(&mut reg).ok_or_else(|| Error::Invalid("目标包缺少资源表".into()))?;
            table.self_closing = false;
            table.children.push(node);
            let after = write_raw(&reg);
            if !after.contains(&format!("id=\"{key}\"")) && !after.contains(&format!("id='{key}'"))
            {
                return Err(Error::Invalid("目标登记写入失败".into()));
            }
            writes.push((dest, raw.into_bytes(), after.into_bytes()));
        }
        writes.push((registry, before.into_bytes(), write_raw(&xml).into_bytes()));
        for owner in &self.packages {
            for comp in owner
                .info
                .resources
                .iter()
                .filter(|r| r.kind == "component")
            {
                let path = owner.resource_file(comp);
                let before = fs::read_to_string(&path)?;
                let mut doc = parse(&before)?;
                let moving = cross && path == from;
                if cross
                    && before.contains(&format!(
                        "ui://{}/{}",
                        src.info.dir,
                        res.name.split('.').next().unwrap_or_default()
                    ))
                {
                    return Err(Error::Invalid(
                        "存在按名称引用的 URL，请先转换为 ID 引用".into(),
                    ));
                }
                if !rewrite(
                    &mut doc.root,
                    &owner.info.id,
                    &src.info.id,
                    &dst.info.id,
                    &paths,
                    moving,
                )? {
                    continue;
                }
                if opened
                    .iter()
                    .any(|(p, c)| p == &owner.info.id && c == &comp.id)
                {
                    return Err(Error::Invalid(format!("请先关闭引用文档 {}", comp.name)));
                }
                if !path.canonicalize()?.starts_with(&base)
                    || fs::symlink_metadata(&path)?.file_type().is_symlink()
                {
                    return Err(Error::Invalid("引用文件路径无效".into()));
                }
                let new = if moving {
                    to.clone()
                } else if folder && path.starts_with(&from) {
                    to.join(path.strip_prefix(&from).unwrap())
                } else {
                    path
                };
                writes.push((new, before.into_bytes(), write_raw(&doc).into_bytes()));
            }
        }
        fs::create_dir_all(to.parent().unwrap())?;
        if folder {
            fs::rename(&from, &to)?
        } else {
            fs::hard_link(&from, &to)?
        }
        let commit = (|| -> Result<()> {
            for (path, old, _) in &writes {
                if fs::read(path)? != *old {
                    return Err(Error::Invalid(format!("{} 已被外部修改", path.display())));
                }
            }
            let batch = BatchWrite::new(writes);
            batch.commit()?;
            if !folder {
                if let Err(e) = fs::remove_file(&from) {
                    batch.rollback()?;
                    return Err(e.into());
                }
            }
            Ok(())
        })();
        if let Err(e) = commit {
            if folder {
                fs::rename(&to, &from)?
            } else {
                fs::remove_file(&to)?
            }
            return Err(e);
        }
        Ok(())
    }
}

impl Project {
    /// Restore a single registration into today's package, not the whole old registry.
    pub fn recover_resource(&self, token: &str) -> Result<String> {
        reject_branch_view(self, "恢复资源")?;
        if token.is_empty() || !token.bytes().all(|b| b.is_ascii_digit() || b == b'-') {
            return Err(Error::Invalid("回收记录无效".into()));
        }
        let _lock = ProjectLock::acquire(&self.root)?;
        self.check_transfer_catalog()?;
        let trash = self.root.join(".rea-trash").join(token);
        let base = trash.canonicalize()?;
        if !base.starts_with(self.root.canonicalize()?)
            || fs::symlink_metadata(&trash)?.file_type().is_symlink()
        {
            return Err(Error::Invalid("回收路径无效".into()));
        }
        for file in ["source.txt", "package.xml.before"] {
            let p = trash.join(file);
            if !p.is_file()
                || fs::symlink_metadata(&p)?.file_type().is_symlink()
                || !p.canonicalize()?.starts_with(&base)
            {
                return Err(Error::Invalid("回收记录文件路径无效".into()));
            }
        }
        let source = fs::read_to_string(trash.join("source.txt"))?;
        let (dir, relative) = source
            .split_once('/')
            .ok_or_else(|| Error::Invalid("原始位置无效".into()))?;
        let pkg = self
            .packages
            .iter()
            .find(|p| p.info.dir == dir)
            .ok_or_else(|| Error::NotFound(dir.into()))?;
        let mut old = parse(&fs::read_to_string(trash.join("package.xml.before"))?)?;
        if old.root.attr("id") != Some(pkg.info.id.as_str()) {
            return Err(Error::Invalid("原始资源包 ID 已变化".into()));
        }
        let candidates = resources_mut(&mut old)
            .ok_or_else(|| Error::Invalid("无法读取回收登记".into()))?
            .elems()
            .filter(|r| {
                format!(
                    "{}{}",
                    r.attr("path").unwrap_or("/").trim_start_matches('/'),
                    r.attr("name").unwrap_or("")
                ) == relative
            })
            .cloned()
            .collect::<Vec<_>>();
        let [resource] = candidates.as_slice() else {
            return Err(Error::Invalid("无法唯一确定回收资源".into()));
        };
        if !matches!(
            resource.name.as_str(),
            "component"
                | "image"
                | "movieclip"
                | "font"
                | "sound"
                | "misc"
                | "spine"
                | "dragonbones"
                | "atlas"
        ) {
            return Err(Error::Invalid("不支持的回收资源类型".into()));
        }
        let name = resource.attr("name").unwrap_or("");
        let id = resource.attr("id").unwrap_or("");
        validate_name(name)?;
        let location = resource.attr("path").unwrap_or("/");
        let folder = safe_dir(pkg.dir(), location)?;
        let dest = folder.join(name);
        let backup = trash.join("original").join(name);
        if id.is_empty()
            || name.contains([':', '\\', '/'])
            || name.ends_with(['.', ' '])
            || name.eq_ignore_ascii_case("package.xml")
            || !backup.is_file()
            || !backup.canonicalize()?.starts_with(&base)
            || dest.try_exists()?
            || pkg.resource_by_id(id).is_some()
            || pkg
                .info
                .resources
                .iter()
                .any(|r| r.name.eq_ignore_ascii_case(name) && r.path.eq_ignore_ascii_case(location))
        {
            return Err(Error::Invalid("原位置、名称或 ID 冲突，无法恢复".into()));
        }
        let registry = pkg.dir().join("package.xml");
        let before = fs::read_to_string(&registry)?;
        let mut xml = parse(&before)?;
        let items =
            resources_mut(&mut xml).ok_or_else(|| Error::Invalid("当前资源表无效".into()))?;
        items.self_closing = false;
        items.children.push(Node::Elem(resource.clone()));
        let after = write_raw(&xml);
        parse(&after)?;
        fs::create_dir_all(folder)?;
        let mut input = fs::File::open(backup)?;
        let mut out = fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&dest)?;
        let result = (|| -> Result<()> {
            std::io::copy(&mut input, &mut out)?;
            out.sync_all()?;
            if fs::read(&registry)? != before.as_bytes() {
                return Err(Error::Invalid("登记文件已变化".into()));
            }
            crate::write_atomic(&registry, after.as_bytes())
        })();
        drop(out);
        if let Err(e) = result {
            fs::remove_file(&dest)?;
            return Err(e);
        }
        Ok(source)
    }
    pub fn trash_resource(&self, package: &str, key: &str) -> Result<PathBuf> {
        reject_branch_view(self, "移入回收站")?;
        let _lock = ProjectLock::acquire(&self.root)?;
        self.check_transfer_catalog()?;
        let pkg = self.package(package)?;
        let res = pkg
            .resource_by_id(key)
            .ok_or_else(|| Error::NotFound(key.into()))?;
        validate_name(&res.name)?;
        let path = pkg.resource_file(res);
        let pkgfile = pkg.dir().join("package.xml");
        if !path.is_file()
            || !path.canonicalize()?.starts_with(pkg.dir().canonicalize()?)
            || !pkg
                .dir()
                .canonicalize()?
                .starts_with(self.root.join("assets").canonicalize()?)
            || fs::symlink_metadata(&path)?.file_type().is_symlink()
            || path.canonicalize()? == pkgfile.canonicalize()?
        {
            return Err(Error::Invalid("无效资源路径".into()));
        }
        let token = format!("ui://{}{key}", pkg.info.id);
        let named = format!(
            "ui://{}/{}",
            pkg.info.dir,
            res.name.split('.').next().unwrap_or_default()
        );
        for (owner, name, comp) in self.component_files() {
            let text = fs::read_to_string(comp)?;
            let doc = parse(&text)?;
            let mut used = None;
            crate::visit_elements(&doc.root, &mut |el| {
                if used.is_some() {
                    return;
                }
                if el.attr("src") == Some(key)
                    && el
                        .attr("pkg")
                        .filter(|s| !s.is_empty())
                        .unwrap_or(&owner.info.id)
                        == pkg.info.id
                    || el
                        .attrs
                        .iter()
                        .any(|a| a.value.contains(&token) || a.value.contains(&named))
                {
                    used = Some(
                        el.attr("id")
                            .or_else(|| el.attr("name"))
                            .unwrap_or("根节点")
                            .to_owned(),
                    );
                }
            });
            if let Some(node) = used {
                return Err(Error::Invalid(format!(
                    "{} / {name} 的节点 {node} 正在引用该资源，请先解除引用",
                    owner.info.dir
                )));
            }
        }
        let raw = fs::read_to_string(&pkgfile)?;
        let mut xml = parse(&raw)?;
        let table = resources_mut(&mut xml).ok_or_else(|| Error::Invalid("缺少资源表".into()))?;
        let i=table.children.iter().position(|n|matches!(n,Node::Elem(e) if e.attr("id")==Some(key)&&e.attr("name")==Some(&res.name)&&e.attr("path").unwrap_or("/")==res.path)).ok_or_else(||Error::Invalid("登记已变化".into()))?;
        table.children.remove(i);
        let parent = self.root.join(".rea-trash");
        fs::create_dir_all(&parent)?;
        if !parent
            .canonicalize()?
            .starts_with(self.root.canonicalize()?)
        {
            return Err(Error::Invalid("回收站路径无效".into()));
        }
        let trash = parent.join(format!(
            "{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        fs::create_dir(&trash)?;
        fs::write(trash.join("package.xml.before"), raw.as_bytes())?;
        fs::write(
            trash.join("source.txt"),
            format!("{}{}{}", pkg.info.dir, res.path, res.name),
        )?;
        let backup = trash.join("original");
        fs::create_dir(&backup)?;
        let dst = backup.join(&res.name);
        fs::hard_link(&path, &dst)?;
        if fs::read(&pkgfile)? != raw.as_bytes() {
            return Err(Error::Invalid("资源登记已变化".into()));
        }
        crate::write_atomic(&pkgfile, write_raw(&xml).as_bytes())?;
        if let Err(err) = fs::remove_file(&path) {
            crate::write_atomic(&pkgfile, raw.as_bytes())?;
            return Err(err.into());
        }
        Ok(trash)
    }
}
