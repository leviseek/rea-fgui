//! MovieClip 资源设置独立于帧草稿。快照绑定登记文件和分支实际 id。
use super::*;

#[derive(Clone)]
pub struct MovieSettings {
    pub smoothing: bool,
    pub atlas: String,
    package: String,
    key: String,
    file: std::path::PathBuf,
    registry_id: String,
    hash: String,
}

impl Project {
    fn movie_registry(&self, package: &str, key: &str) -> Result<(std::path::PathBuf, String)> {
        let pkg = self.package(package)?;
        let res = pkg
            .resource_by_id(key)
            .ok_or_else(|| Error::NotFound(format!("动画 {key}")))?;
        if res.kind != "movieclip"
            || (self.branch.is_some() && (!res.branch_owned || pkg.branch_package_file().is_none()))
        {
            return Err(Error::Invalid("不是当前分支可编辑的动画".into()));
        }
        Ok(resource_registry(pkg, res))
    }

    pub fn movie_settings(&self, package: &str, key: &str) -> Result<MovieSettings> {
        let (file, registry_id) = self.movie_registry(package, key)?;
        let text = std::fs::read_to_string(&file)?;
        let mut doc = parse(&text)?;
        let el = movie_element(&mut doc, &registry_id)?;
        Ok(MovieSettings {
            smoothing: el.attr("smoothing") != Some("false"),
            atlas: el.attr("atlas").unwrap_or_default().into(),
            package: package.into(),
            key: key.into(),
            file,
            registry_id,
            hash: crate::journal::fnv_hex(text.as_bytes()),
        })
    }

    pub fn save_movie_settings(&self, s: &MovieSettings) -> Result<()> {
        let _lock = ProjectLock::acquire(&self.root)?;
        let (file, id) = self.movie_registry(&s.package, &s.key)?;
        let text = std::fs::read_to_string(&file)?;
        if file != s.file
            || id != s.registry_id
            || crate::journal::fnv_hex(text.as_bytes()) != s.hash
        {
            return Err(Error::Invalid(
                "资源登记已变化，请取消并重新打开资源设置".into(),
            ));
        }
        let mut doc = parse(&text)?;
        let el = movie_element(&mut doc, &id)?;
        if el.attr("atlas").unwrap_or_default() != s.atlas {
            if s.atlas.is_empty() {
                remove_attr(el, "atlas");
            } else if s
                .atlas
                .chars()
                .all(|c| c.is_alphanumeric() || matches!(c, '_' | '-'))
            {
                set_attr(el, "atlas", &s.atlas);
            } else {
                return Err(Error::Invalid(
                    "图集名仅支持文字、数字、下划线和短横线".into(),
                ));
            }
        }
        if (el.attr("smoothing") != Some("false")) != s.smoothing {
            if s.smoothing {
                remove_attr(el, "smoothing");
            } else {
                set_attr(el, "smoothing", "false");
            }
        }
        write_pkg(&doc, &file)
    }
}

fn movie_element<'a>(doc: &'a mut Document, id: &str) -> Result<&'a mut Element> {
    let mut matches = resources_mut(doc)
        .into_iter()
        .flat_map(|r| r.children.iter_mut())
        .filter_map(|node| match node {
            Node::Elem(e) if e.attr("id") == Some(id) => Some(e),
            _ => None,
        });
    match (matches.next(), matches.next()) {
        (Some(e), None) if e.name == "movieclip" => Ok(e),
        _ => Err(Error::Invalid(format!("动画登记缺失或重复：{id}"))),
    }
}
