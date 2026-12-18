//! Optional, mainline-only managed output. Never adopt a foreign directory or
//! use the project's external codePath as a destination.
use super::catalog::{publish_all, publish_definition, publish_package};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
};

const INDEX: &str = ".rea-output-v1";
type Files = BTreeMap<String, String>;

fn hash(path: &Path) -> io::Result<String> {
    let mut digest = Sha256::new();
    io::copy(&mut fs::File::open(path)?, &mut digest)?;
    Ok(format!("{:x}", digest.finalize()))
}

fn inventory(root: &Path, folder: &Path, files: &mut Files) -> io::Result<()> {
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            inventory(root, &path, files)?;
        } else if entry.file_type()?.is_file() {
            let name = path
                .strip_prefix(root)
                .unwrap()
                .to_str()
                .ok_or_else(|| io::Error::other("无效发布文件名"))?
                .replace('\\', "/");
            files.insert(name, hash(&path)?);
        } else {
            return Err(io::Error::other("发布产物包含链接"));
        }
    }
    Ok(())
}

// Check every component, including paths from a previous (possibly edited) manifest.
fn checked(base: &Path, name: &str) -> io::Result<PathBuf> {
    let mut path = base.to_owned();
    for part in name.split('/') {
        if part.is_empty()
            || part.starts_with('.')
            || part.ends_with(['.', ' '])
            || part.contains(['\\', ':'])
        {
            return Err(io::Error::other(format!("无效发布路径：{name}")));
        }
        path.push(part);
        match path.symlink_metadata() {
            Ok(meta)
                if meta.file_type().is_symlink() || !path.canonicalize()?.starts_with(base) =>
            {
                return Err(io::Error::other(format!("发布路径越界：{name}")))
            }
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
            _ => {}
        }
    }
    Ok(path)
}

fn verify(path: &Path, expected: Option<&String>) -> io::Result<()> {
    match path.symlink_metadata() {
        Ok(m) if m.is_file() && expected.is_some_and(|v| hash(path).as_ref().ok() == Some(v)) => {
            Ok(())
        }
        Err(e) if expected.is_none() && e.kind() == io::ErrorKind::NotFound => Ok(()),
        _ => Err(io::Error::other(format!(
            "文件未受管理、已移除或已在外部修改：{}",
            path.display()
        ))),
    }
}

struct Change {
    target: PathBuf,
    source: Option<PathBuf>,
    old: Option<String>,
}

fn commit(changes: &[Change], parent: &Path) -> io::Result<()> {
    let backup = tempfile::Builder::new()
        .prefix(".rea-rollback-")
        .tempdir_in(parent)?;
    let mut applied = Vec::new();
    let result = (|| -> io::Result<()> {
        for (i, change) in changes.iter().enumerate() {
            let target = &change.target;
            fs::create_dir_all(target.parent().unwrap())?;
            verify(target, change.old.as_ref())?;
            let previous = backup.path().join(format!("{i}.bak"));
            if change.old.is_some() {
                fs::rename(target, &previous)?;
            }
            applied.push((change, previous, false));
            if change.old.is_some() {
                verify(&applied.last().unwrap().1, change.old.as_ref())?;
            }
            if let Some(src) = &change.source {
                // Copy into a private file before exposing a complete, no-clobber result.
                let mut file = tempfile::NamedTempFile::new_in(backup.path())?;
                io::copy(&mut fs::File::open(src)?, &mut file)?;
                file.as_file().sync_all()?;
                file.persist_noclobber(target).map_err(|e| e.error)?;
                applied.last_mut().unwrap().2 = true;
            }
        }
        Ok(())
    })();
    if let Err(err) = result {
        let mut failed = false;
        for (change, previous, installed) in applied.into_iter().rev() {
            let target = &change.target;
            if installed
                && (hash(target)
                    .ok()
                    .zip(change.source.as_ref().and_then(|src| hash(src).ok()))
                    .is_none_or(|(actual, expected)| actual != expected)
                    || fs::remove_file(target).is_err())
            {
                failed = true;
                continue;
            }
            if change.old.is_some()
                && (target.symlink_metadata().is_ok() || fs::rename(&previous, target).is_err())
            {
                failed = true;
            }
        }
        if failed {
            return Err(io::Error::other(format!(
                "{err}；回滚未完成，请保留 {}",
                backup.keep().display()
            )));
        }
        return Err(err);
    }
    Ok(())
}

fn sync(project: &Path, stage: &Path, target: &Path) -> io::Result<()> {
    let parent = target.parent().unwrap();
    let owner = project.canonicalize()?;
    let mut generated = Files::new();
    inventory(stage, stage, &mut generated)?;
    for key in generated.keys() {
        checked(stage, key)?;
    }
    let fresh = match fs::create_dir(target) {
        Ok(()) => true,
        Err(e)
            if e.kind() == io::ErrorKind::AlreadyExists && target.symlink_metadata()?.is_dir() =>
        {
            false
        }
        Err(e) => return Err(e),
    };
    let base = target.canonicalize()?;
    if base.parent() != Some(parent) {
        return Err(io::Error::other("发布目录异常"));
    }
    let index = base.join(INDEX);
    if !fresh && !index.symlink_metadata().is_ok_and(|m| m.is_file()) {
        return Err(io::Error::other("目标目录没有发布清单，请选择其他父目录"));
    }
    let lock_path = base.join(".rea-output-lock");
    if let Ok(m) = lock_path.symlink_metadata() {
        if !m.is_file() {
            return Err(io::Error::other("发布锁异常"));
        }
    }
    let lock = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(lock_path)?;
    lock.try_lock()
        .map_err(|_| io::Error::other("目录正在发布，请稍后重试"))?;
    // Leave a valid empty baseline on a failed first commit so it can be retried.
    if fresh {
        let mut init = tempfile::NamedTempFile::new_in(parent)?;
        serde_json::to_writer(&mut init, &(&owner, Files::new()))?;
        init.persist_noclobber(&index).map_err(|e| e.error)?;
    }
    let (mut tracked, baseline) = {
        let bytes = fs::read(&index)?;
        let (root, files): (PathBuf, Files) = serde_json::from_slice(&bytes)?;
        if root != owner {
            return Err(io::Error::other("目标目录属于其他工程"));
        }
        (files, Some(format!("{:x}", Sha256::digest(&bytes))))
    };
    let mut changes = Vec::new();
    // Only retire generated classes when their package emitted a new Binder.
    // An omitted atlas or a disabled code generator is not a deletion request.
    let mut retired = Vec::new();
    for (key, old) in &tracked {
        if generated.contains_key(key) {
            continue;
        }
        let parts: Vec<_> = key.split('/').collect();
        if let ["code", pkg, file] = parts.as_slice() {
            if file.ends_with(".cs")
                && generated.contains_key(&format!("code/{pkg}/{pkg}Binder.cs"))
            {
                let dest = checked(&base, key)?;
                verify(&dest, Some(old))?;
                changes.push(Change {
                    target: dest,
                    source: None,
                    old: Some(old.clone()),
                });
                retired.push(key.clone());
            }
        }
    }
    for key in retired {
        tracked.remove(&key);
    }
    for (key, digest) in generated {
        let dest = checked(&base, &key)?;
        let old = tracked.get(&key);
        verify(&dest, old)?;
        if old != Some(&digest) {
            changes.push(Change {
                target: dest,
                source: Some(stage.join(&key)),
                old: old.cloned(),
            });
            tracked.insert(key, digest);
        }
    }
    if !changes.is_empty() {
        let metadata = tempfile::tempdir_in(parent)?;
        let manifest = metadata.path().join(INDEX);
        fs::write(&manifest, serde_json::to_vec_pretty(&(owner, tracked))?)?;
        changes.push(Change {
            target: index,
            source: Some(manifest),
            old: baseline,
        });
        commit(&changes, parent)?;
    }
    Ok(())
}

pub fn publish_incremental(
    root: &Path,
    only: Option<&str>,
    parent: &Path,
    atlas: bool,
) -> Result<PathBuf, String> {
    if only.is_some_and(|pkg| {
        pkg.is_empty() || pkg.contains(['/', '\\', ':']) || pkg.ends_with(['.', ' '])
    }) {
        return Err("无效发布包目录".into());
    }
    let parent = parent.canonicalize().map_err(|e| e.to_string())?;
    let scratch = tempfile::Builder::new()
        .prefix(".rea-stage-")
        .tempdir_in(&parent)
        .map_err(|e| e.to_string())?;
    let stage = match (only, atlas) {
        (Some(pkg), true) => publish_package(root, pkg, scratch.path()),
        (Some(pkg), false) => publish_definition(root, pkg, scratch.path()),
        (None, _) => publish_all(root, scratch.path(), atlas),
    }?;
    let target =
        parent.join(only.map_or_else(|| "FGUI-all".to_string(), |pkg| format!("FGUI-pkg-{pkg}")));
    sync(root, &stage, &target).map_err(|err| err.to_string())?;
    Ok(target)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn put(root: &Path, key: &str, data: &str) {
        let p = root.join(key);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, data).unwrap();
    }
    #[test]
    fn incremental_preserves_edits_and_unowned_files() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap();
        let full = root.join("full");
        let next = root.join("next");
        let target = root.join("target");
        for stage in [&full, &next] {
            put(stage, "code/P/PBinder.cs", "binder");
        }
        put(&full, "code/P/UI_Old.cs", "old");
        put(&full, "P.png", "pixels");
        put(&full, "P.bytes", "before");
        put(&next, "code/P/UI_New.cs", "new");
        put(&next, "P.bytes", "after");
        sync(&root, &full, &target).unwrap();
        put(&target, "code/P/Manual.cs", "mine");
        put(&target, "code/P/UI_Old.cs", "edited");
        assert!(sync(&root, &next, &target).is_err());
        assert_eq!(
            fs::read(target.join("code/P/UI_Old.cs")).unwrap(),
            b"edited"
        );
        put(&target, "code/P/UI_Old.cs", "old");
        put(&target, "code/P/UI_New.cs", "not generated");
        assert!(sync(&root, &next, &target).is_err());
        assert_eq!(fs::read(target.join("P.bytes")).unwrap(), b"before");
        fs::remove_file(target.join("code/P/UI_New.cs")).unwrap();
        assert!(sync(&next, &next, &target).is_err());
        sync(&root, &next, &target).unwrap();
        assert_eq!(fs::read(target.join("P.bytes")).unwrap(), b"after");
        assert_eq!(fs::read(target.join("P.png")).unwrap(), b"pixels");
        assert_eq!(fs::read(target.join("code/P/Manual.cs")).unwrap(), b"mine");
        assert!(!target.join("code/P/UI_Old.cs").exists());
        assert!(checked(&target, "code/../bad").is_err());
        assert!(sync(&root, &next, &full).is_err());
    }
    #[test]
    fn incremental_first_failure_can_retry() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap();
        let stage = root.join("stage");
        let target = root.join("dest");
        put(&stage, ".invalid", "bad");
        assert!(sync(&root, &stage, &target).is_err());
        assert!(!target.exists());
        fs::remove_file(stage.join(".invalid")).unwrap();
        put(&stage, "P.bytes", "fresh");
        sync(&root, &stage, &target).unwrap();
        let lock = fs::File::options()
            .write(true)
            .open(target.join(".rea-output-lock"))
            .unwrap();
        lock.try_lock().unwrap();
        put(&stage, "P.bytes", "next");
        assert!(sync(&root, &stage, &target).is_err());
        assert_eq!(fs::read(target.join("P.bytes")).unwrap(), b"fresh");
        drop(lock);
        sync(&root, &stage, &target).unwrap();
    }
    #[test]
    fn incremental_rolls_back_on_late_collision() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        put(root, "old", "a");
        put(root, "staged", "b");
        put(root, "late", "external");
        let plan = ["old", "new", "late"].map(|file| Change {
            target: root.join(file),
            source: Some(root.join("staged")),
            old: (file == "old").then(|| hash(&root.join(file)).unwrap()),
        });
        assert!(commit(&plan, root).is_err());
        assert_eq!(fs::read(root.join("old")).unwrap(), b"a");
        assert!(!root.join("new").exists());
        assert_eq!(fs::read(root.join("late")).unwrap(), b"external");
    }
    #[test]
    #[ignore = "requires a fresh isolated Basic Unity capture"]
    fn incremental_basic_probe() {
        let sample = PathBuf::from(std::env::var_os("REA_INCREMENTAL_SAMPLE").unwrap())
            .canonicalize()
            .unwrap();
        let out = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../out")
            .canonicalize()
            .unwrap();
        let tmp = tempfile::Builder::new()
            .prefix("incremental-")
            .tempdir_in(out)
            .unwrap();
        let project = tmp.path().join("project");
        fn copy(src: &Path, dst: &Path) {
            fs::create_dir_all(dst).unwrap();
            for entry in fs::read_dir(src).unwrap() {
                let entry = entry.unwrap();
                let target = dst.join(entry.file_name());
                if entry.file_type().unwrap().is_dir() {
                    copy(&entry.path(), &target);
                } else {
                    assert!(entry.file_type().unwrap().is_file());
                    fs::copy(entry.path(), target).unwrap();
                }
            }
        }
        copy(&sample, &project);
        let publish =
            |atlas| publish_incremental(&project, Some("Basic"), tmp.path(), atlas).unwrap();
        let target = publish(true);
        let definition = target.join("Basic_fui.bytes");
        let code = target.join("code/Basic");
        let snapshot = |p: &Path| {
            (
                hash(p).unwrap(),
                fs::metadata(p).unwrap().modified().unwrap(),
            )
        };
        let files = || {
            fs::read_dir(&code)
                .unwrap()
                .map(|item| {
                    let p = item.unwrap().path();
                    (p.clone(), snapshot(&p))
                })
                .collect::<BTreeMap<_, _>>()
        };
        let before = files();
        assert_eq!(before.len(), 40);
        let png = fs::read_dir(&target)
            .unwrap()
            .map(|f| f.unwrap().path())
            .find(|p| p.extension().is_some_and(|x| x == "png"))
            .unwrap();
        let pixels = snapshot(&png);
        let full = hash(&definition).unwrap();
        assert_eq!(publish(false), target);
        assert_eq!(files(), before);
        assert_eq!(snapshot(&png), pixels);
        assert_eq!(hash(&definition).unwrap(), full);
        fgui_model::Project::open(&project)
            .unwrap()
            .rename_resource("Basic", "wqe79a", "XYRenamed.xml")
            .unwrap();
        assert_eq!(publish(false), target);
        assert_eq!(snapshot(&png), pixels);
        assert!(!code.join("UI_XYInput.cs").exists());
        let class = fs::read_to_string(code.join("UI_XYRenamed.cs")).unwrap();
        assert!(class.contains("ui://nk9ejx23wqe79a"));
        let binder = fs::read_to_string(code.join("BasicBinder.cs")).unwrap();
        assert!(binder.contains("UI_XYRenamed") && !binder.contains("UI_XYInput"));
        assert_eq!(files().len(), 40);
        println!(
            "INCREMENTAL {}",
            serde_json::json!({"full":full,"renamed":hash(&definition).unwrap(),"unchanged_cs":before.len(),"atlas_unchanged":true,"old_in_current":false,"new_in_binder":true})
        );
    }
}
