use super::*;
use crate::atomic::BatchWrite;
use std::fs;
use std::io::Write;

impl Project {
    /// Publish the populated child and its registry entry together with a buffered
    /// parent edit. A rejected edit must not leave a new library resource behind.
    pub fn create_extracted_component(
        &self,
        package: &str,
        parent: &str,
        name: &str,
        origin: [i32; 2],
        size: [i32; 2],
        ids: &[String],
        stage: impl FnOnce(&str, &str) -> std::result::Result<(), String>,
    ) -> Result<()> {
        if self.branch.is_some() || ids.is_empty() || size.iter().any(|v| *v <= 0) {
            return Err(Error::Invalid("无效转换选区或分支".into()));
        }
        let name = validate_component_name(name)?;
        if name.starts_with('.')
            || name
                .chars()
                .any(|c| c.is_control() || ":*?\"<>|".contains(c))
        {
            return Err(Error::Invalid("无效组件名".into()));
        }
        let _lock = ProjectLock::acquire(&self.root)?;
        let pkg = self.package(package)?;
        let source = pkg
            .resource_by_id(parent)
            .ok_or_else(|| Error::Invalid("找不到父组件".into()))?;
        let folder = normalize_path(&source.path)?;
        let folder_path = pkg.resource_file(source).parent().unwrap().canonicalize()?;
        if !folder_path.starts_with(pkg.dir().canonicalize()?)
            || !folder_path.starts_with(self.root.canonicalize()?)
        {
            return Err(Error::Invalid("组件目录不在包内".into()));
        }
        let file = folder_path.join(&name);
        let registry = pkg.dir().join("package.xml");
        let before = fs::read_to_string(&registry)?;
        let index = parse(&before)?;
        let resources = index
            .root
            .elems()
            .find(|e| e.name == "resources")
            .ok_or_else(|| Error::Invalid("找不到资源清单".into()))?;
        let mut used = HashSet::new();
        for item in resources.elems() {
            if item
                .attr("path")
                .unwrap_or("/")
                .eq_ignore_ascii_case(&folder)
                && item
                    .attr("name")
                    .is_some_and(|n| n.eq_ignore_ascii_case(&name))
            {
                return Err(Error::Invalid("该目录已有同名资源".into()));
            }
            if let Some(id) = item.attr("id") {
                used.insert(id.to_owned());
            }
        }
        let id = unique_id(&used, &format!("component:{package}:{folder}:{name}"), 5);
        let updated = resource_line(&before, "component", &id, &name, &folder)?;
        let comp = self.load_component(pkg, parent)?;
        let list = comp
            .doc
            .root
            .elems()
            .find(|e| e.name == "displayList")
            .ok_or_else(|| Error::Invalid("父组件没有显示列表".into()))?;
        let mut body=format!("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<component size=\"{},{}\">\n  <displayList>\n",size[0],size[1]);
        for key in ids {
            let mut child = list
                .elems()
                .find(|e| e.attr("id") == Some(key.as_str()))
                .ok_or_else(|| Error::Invalid("选区已变化".into()))?
                .clone();
            let (x, y) = child
                .attr("xy")
                .and_then(|s| s.split_once(','))
                .ok_or_else(|| Error::Invalid("缺少坐标".into()))?;
            let relative = |n: &str, o: i32| {
                n.parse::<i32>()
                    .ok()
                    .and_then(|v| v.checked_sub(o))
                    .ok_or_else(|| Error::Invalid("坐标超出范围".into()))
            };
            let xy = format!("{},{}", relative(x, origin[0])?, relative(y, origin[1])?);
            child.set_attr("xy", &xy);
            body.push_str("    ");
            body.push_str(&fgui_xml::write_raw_element(&child));
            body.push('\n');
        }
        body.push_str("  </displayList>\n</component>\n");
        parse(&body)?;
        let change = BatchWrite::new(vec![(registry, before.into_bytes(), updated.into_bytes())]);
        let mut out = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&file)?;
        let written = out.write_all(body.as_bytes()).and_then(|_| out.sync_all());
        drop(out);
        if let Err(e) = written {
            fs::remove_file(&file)?;
            return Err(e.into());
        }
        let result = change.commit().and_then(|_| {
            let filename = format!("{}{}", folder.trim_start_matches('/'), name);
            if let Err(e) = stage(&id, &filename) {
                change.rollback()?;
                return Err(Error::Invalid(e));
            }
            Ok(())
        });
        if let Err(error) = result {
            if fs::read(&file)? != body.as_bytes()
                || fs::read_to_string(pkg.dir().join("package.xml"))?
                    .contains(&format!("id=\"{id}\""))
            {
                return Err(Error::Invalid(format!(
                    "{error}；资源发生变化，保留 {}",
                    file.display()
                )));
            }
            fs::remove_file(&file)?;
            return Err(error);
        }
        Ok(())
    }
}
