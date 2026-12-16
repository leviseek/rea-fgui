//! 原子写盘与批次快照：先写同目录临时文件、fsync、再 rename 覆盖。
//!
//! 目标不是数据库级事务，而是保证「进程崩溃/磁盘写失败」不会留下半写 XML；
//! 批次级回滚由 [`BatchWrite`] / [`FileSnapshot`] 负责，调用方决定何时回滚。

use crate::{Error, Result};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

fn temp_path(path: &Path) -> PathBuf {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "file".into());
    let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
    path.with_file_name(format!(".{name}.rea-tmp-{}-{seq}", std::process::id()))
}

fn io_err(path: &Path, what: &str, e: std::io::Error) -> Error {
    Error::Io(format!("{what} {} 失败：{e}", path.display()))
}

/// 原子写：同目录临时文件 + fsync + rename。目标文件要么是旧内容，要么是新内容。
pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    replace(path, bytes, None)
}

fn replace(path: &Path, bytes: &[u8], expected: Option<&[u8]>) -> Result<()> {
    let tmp = temp_path(path);
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp)
        .map_err(|e| io_err(&tmp, "创建临时文件", e))?;
    if let Err(e) = file.write_all(bytes).and_then(|_| file.sync_all()) {
        drop(file);
        let _ = fs::remove_file(&tmp);
        return Err(io_err(path, "写入", e));
    }
    drop(file);
    // Recheck after staging and syncing, not just at batch preflight. This
    // narrows the race with writers outside ProjectLock; rename is not CAS.
    if let Some(expected) = expected {
        let result = match fs::read(path) {
            Ok(current) if current == expected => Ok(()),
            Ok(_) => Err(Error::Invalid(format!(
                "{} 文件已在外部修改",
                path.display()
            ))),
            Err(e) => Err(io_err(path, "复核", e)),
        };
        if let Err(e) = result {
            let _ = fs::remove_file(&tmp);
            return Err(e);
        }
    }
    if let Err(e) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(io_err(path, "替换", e));
    }
    // POSIX 要求同步父目录才能保证 rename 落盘；Windows 无对应操作。
    #[cfg(unix)]
    if let Some(parent) = path.parent() {
        if let Ok(dir) = std::fs::File::open(parent) {
            let _ = dir.sync_all();
        }
    }
    Ok(())
}

/// 一次批次写入：保存每个文件的旧内容，失败时回滚已写入的前缀。
pub(crate) struct BatchWrite {
    files: Vec<(PathBuf, Vec<u8>, Vec<u8>)>,
}

impl BatchWrite {
    pub(crate) fn new(files: Vec<(PathBuf, Vec<u8>, Vec<u8>)>) -> Self {
        Self { files }
    }

    pub(crate) fn commit(&self) -> Result<()> {
        for (i, (path, old, new)) in self.files.iter().enumerate() {
            if let Err(e) = replace(path, new, Some(old)) {
                return Err(match self.restore_prefix(i) {
                    Err(re) => Error::Io(format!("{e}；回滚已写入的文件也失败：{re}")),
                    Ok(()) => e,
                });
            }
        }
        Ok(())
    }

    pub(crate) fn rollback(&self) -> Result<()> {
        self.restore_prefix(self.files.len())
    }

    fn restore_prefix(&self, count: usize) -> Result<()> {
        let mut failures = Vec::new();
        for (path, old, new) in self.files[..count].iter().rev() {
            if let Err(e) = replace(path, old, Some(new)) {
                failures.push(e.to_string());
            }
        }
        if !failures.is_empty() {
            return Err(Error::Io(format!("未能恢复：{}", failures.join("；"))));
        }
        Ok(())
    }
}

/// 批次开始前的文件快照：用于命令层在任意失败路径上整批恢复。
pub(crate) struct FileSnapshot {
    files: Vec<(PathBuf, Vec<u8>)>,
}

impl FileSnapshot {
    pub(crate) fn capture(paths: impl IntoIterator<Item = PathBuf>) -> Result<Self> {
        let mut files = Vec::new();
        for path in paths {
            match fs::read(&path) {
                Ok(bytes) => files.push((path, bytes)),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(io_err(&path, "读取快照", e)),
            }
        }
        Ok(Self { files })
    }

    pub(crate) fn restore(&self) -> Result<()> {
        for (path, bytes) in &self.files {
            write_atomic(path, bytes)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atomic_write_replaces_and_leaves_no_temp() {
        let dir = std::env::temp_dir().join(format!("rea-atomic-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("a.xml");
        fs::write(&path, b"old").unwrap();
        write_atomic(&path, b"new").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"new");
        let leftovers: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().contains(".rea-tmp-"))
            .collect();
        assert!(leftovers.is_empty(), "临时文件未清理");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn batch_preserves_late_edits_during_commit_and_rollback() {
        let dir = std::env::temp_dir().join(format!(
            "rea-late-{}-{}",
            std::process::id(),
            crate::journal::new_entry_id()
        ));
        fs::create_dir(&dir).unwrap();
        let a = dir.join("a.xml");
        let b = dir.join("b.xml");
        fs::write(&a, b"a0").unwrap();
        fs::write(&b, b"b0").unwrap();
        let batch = BatchWrite::new(vec![
            (a.clone(), fs::read(&a).unwrap(), b"a1".to_vec()),
            (b.clone(), fs::read(&b).unwrap(), b"b1".to_vec()),
        ]);
        fs::write(&b, b"external").unwrap();
        assert!(batch.commit().is_err());
        assert_eq!(fs::read(&b).unwrap(), b"external");
        assert_eq!(fs::read(&a).unwrap(), b"a0");
        fs::write(&b, b"b0").unwrap();
        batch.commit().unwrap();
        fs::write(&b, b"another edit").unwrap();
        let err = batch.rollback().unwrap_err();
        assert!(err.to_string().contains("b.xml"));
        assert_eq!(fs::read(&b).unwrap(), b"another edit");
        assert_eq!(fs::read(&a).unwrap(), b"a0");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn batch_rollback_restores_all_files() {
        let dir = std::env::temp_dir().join(format!("rea-batch-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let a = dir.join("a.xml");
        let b = dir.join("b.xml");
        fs::write(&a, b"a0").unwrap();
        fs::write(&b, b"b0").unwrap();
        let batch = BatchWrite::new(vec![
            (a.clone(), b"a0".to_vec(), b"a1".to_vec()),
            (b.clone(), b"b0".to_vec(), b"b1".to_vec()),
        ]);
        batch.commit().unwrap();
        assert_eq!(fs::read(&a).unwrap(), b"a1");
        assert_eq!(fs::read(&b).unwrap(), b"b1");
        batch.rollback().unwrap();
        assert_eq!(fs::read(&a).unwrap(), b"a0");
        assert_eq!(fs::read(&b).unwrap(), b"b0");
        fs::remove_dir_all(&dir).unwrap();
    }
}
