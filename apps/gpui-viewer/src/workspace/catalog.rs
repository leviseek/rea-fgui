use super::*;
use std::path::{Path, PathBuf};
impl Workspace {
    fn checked_project(&self) -> Result<Project, String> {
        let reload = || -> Result<Project, String> {
            let mut project =
                Project::open_branch(&self.project.root, self.project.branch.as_deref())
                    .map_err(|e| e.to_string())?;
            project.journal_dir = self.project.journal_dir.clone();
            Ok(project)
        };
        // Do not write against a stale package database. The editor uses both
        // package and resource indices, so check the identities, not just counts.
        let same_catalog = |other: &Project| {
            self.project.packages.len() == other.packages.len()
                && self
                    .project
                    .packages
                    .iter()
                    .zip(&other.packages)
                    .all(|(a, b)| {
                        a.info.id == b.info.id
                            && a.info.dir == b.info.dir
                            && a.info.resources.len() == b.info.resources.len()
                            && a.info
                                .resources
                                .iter()
                                .zip(&b.info.resources)
                                .all(|(a, b)| {
                                    a.id == b.id
                                        && a.name == b.name
                                        && a.path == b.path
                                        && a.kind == b.kind
                                        && a.branch_owned == b.branch_owned
                                })
                    })
        };
        let current = reload()?;
        if current.branch != self.project.branch {
            return Err("工程分支发生变化，请重新打开".into());
        }
        if !same_catalog(&current) {
            return Err("资源目录已被外部修改，请重新打开工程".into());
        }

        Ok(current)
    }
    fn refresh_added(&mut self) -> Result<(), String> {
        let mut updated = Project::open_branch(&self.project.root, self.project.branch.as_deref())
            .map_err(|e| e.to_string())?;
        if updated.branch != self.project.branch {
            return Err("分支已变化，请重新打开".into());
        }
        updated.journal_dir = self.project.journal_dir.clone();
        let mut next = Self::new(updated);
        // Rebuild package/resource offsets from persistent package ID + item ID.
        let count = next.entries.len();
        let mut by_id = next
            .entries
            .drain(..)
            .map(|e| {
                (
                    (
                        next.project.packages[e.package].info.id.clone(),
                        e.id.clone(),
                    ),
                    e,
                )
            })
            .collect::<BTreeMap<_, _>>();
        let missing = || String::from("资源目录发生变化，请重新打开工程");
        if by_id.len() != count {
            return Err(missing());
        }
        for e in &self.entries {
            let key = (
                self.project.packages[e.package].info.id.clone(),
                e.id.clone(),
            );
            let remapped = by_id.remove(&key).ok_or_else(missing)?;
            if remapped.path != e.path || remapped.component != e.component {
                return Err(missing());
            }
            next.entries.push(remapped);
        }

        next.entries.extend(by_id.into_values());
        self.project = next.project;
        self.entries = next.entries;
        self.filter("");
        Ok(())
    }
    pub fn add_package(&mut self, name: &str) -> Result<(), String> {
        self.require_main()?;
        self.checked_project()?
            .create_package(name)
            .map_err(|e| e.to_string())?;
        self.refresh_added()
            .map_err(|e| format!("已新建包，刷新失败：{e}"))
    }
    pub fn require_main(&self) -> Result<(), String> {
        if self.project.branch.is_some() {
            return Err("该操作仅支持主干".into());
        }
        Ok(())
    }
    pub fn current_package(&self) -> Option<&str> {
        let e = &self.entries[self.doc()?.entry];
        Some(&self.project.packages[e.package].info.dir)
    }
    pub fn create_in(
        &mut self,
        dir: &str,
        folder: &str,
        name: &str,
        extension: Option<&str>,
        size: [i32; 2],
    ) -> Result<(), String> {
        if self.project.branch.is_some()
            && (!self.writable() || self.current_package() != Some(dir))
        {
            return Err("当前分支没有可写目标".into());
        }
        let current = self.checked_project()?;
        let package = current
            .packages
            .iter()
            .find(|p| p.info.dir == dir)
            .ok_or("请选择目标包")?;
        let report = current
            .create_component(dir, name, folder, size[0], size[1], extension)
            .map_err(|e| e.to_string())?;
        self.refresh_added()
            .map_err(|e| format!("已创建 {}，刷新失败：{e}", report.file))?;
        let index = self
            .entries
            .iter()
            .position(|e| {
                self.project.packages[e.package].info.id == package.info.id && e.id == report.id
            })
            .ok_or("已创建，请重新打开工程")?;
        self.open(index)?;
        self.fold_library(Some(index));
        Ok(())
    }
    pub fn import_asset(&mut self, dir: &str, source: PathBuf) -> Result<(), String> {
        use fgui_import::AssetKind::*;
        self.require_main()?;
        let project = self.checked_project()?;
        if !project.packages.iter().any(|p| p.info.dir == dir) {
            return Err("请选择目标包".into());
        }
        let ext = source
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        let kind = [Image, Font, Sound, Movieclip]
            .into_iter()
            .find(|k| k.allowed_ext().contains(&ext.as_str()))
            .ok_or("仅支持图片、字体、音频和 JTA 文件")?;
        let imported = fgui_import::import_checked(&fgui_import::ImportRequest {
            project: project.root.clone(),
            package: dir.into(),
            kind,
            source,
            path: "/".into(),
            name: None,
            exported: true,
            attrs: Default::default(),
        })
        .map_err(|e| e.to_string())?;
        self.refresh_added()
            .map_err(|e| format!("已导入 {}，刷新失败：{e}", imported.name))?;
        self.closed.remove(dir);
        self.rebuild();
        Ok(())
    }
    pub fn publish_plan(&self, dir: &str) -> Result<(PathBuf, String), String> {
        self.require_main()?;
        let current = self.checked_project()?;
        if !current.packages.iter().any(|p| p.info.dir == dir) {
            return Err("请选择发布包".into());
        }
        Ok((current.root, dir.into()))
    }
}
// Publish definitions and atlases as a unit. Always reserve a new directory,
// never overwrite an existing build or leave partial files in its place.
pub fn publish_package(root: &Path, dir: &str, parent: &Path) -> Result<PathBuf, String> {
    if dir.is_empty() || dir.starts_with('.') || dir.contains(['/', '\\', ':']) {
        return Err("无效包名".into());
    }
    let temp = tempfile::Builder::new()
        .prefix(&format!("{dir}-"))
        .tempdir_in(parent)
        .map_err(|e| e.to_string())?;
    let out = temp.path().join(format!("{dir}_fui.bytes"));
    let atlas = temp.path().join(format!("{dir}_atlas0.png"));
    fgui_publish::publish::from_xml(&fgui_publish::publish::Request {
        project: root,
        package: dir,
        baseline: None,
        from_scratch: true,
        out: &out,
        atlas_png: Some(&atlas),
        branches: None,
        branch_mode: None,
        branch: None,
        id_map: None,
        rotated_wh: true,
    })
    .map_err(|e| e.to_string())?;
    let bytes = std::fs::read(&out).map_err(|e| e.to_string())?;
    fgui_publish::decode::decode(&bytes).map_err(|e| e.to_string())?;
    Ok(temp.keep())
}
