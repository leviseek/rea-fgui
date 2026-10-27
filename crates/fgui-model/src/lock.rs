//! 工程写锁：所有写入口（属性编辑 / 结构编辑 / 资产导入 / 撤销）共用一把锁。
//!
//! 锁文件放在工程根 `.fgui-mcp.lock`，内容是 `<pid> <秒级时间戳>`；
//! 超过 10 分钟视为残留锁自动回收。锁必须在**读工程之前**拿到，
//! 否则两个写者会各自读到旧状态、后写者覆盖先写者。

use crate::{Error, Result};
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub struct ProjectLock {
    path: PathBuf,
}

impl ProjectLock {
    /// 排他锁：同一工程同一时刻只允许一个写者；超过 10 分钟的残留锁会被回收。
    pub fn acquire(root: &Path) -> Result<ProjectLock> {
        let path = root.join(".fgui-mcp.lock");
        for _ in 0..2 {
            match std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
            {
                Ok(mut f) => {
                    use std::io::Write;
                    let _ = writeln!(f, "{} {}", std::process::id(), now_secs());
                    return Ok(ProjectLock { path });
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                    let stale = std::fs::read_to_string(&path)
                        .ok()
                        .and_then(|s| s.split_whitespace().nth(1)?.parse::<u64>().ok())
                        .map(|t| now_secs().saturating_sub(t) > 600)
                        .unwrap_or(true);
                    if stale {
                        let _ = std::fs::remove_file(&path);
                        continue;
                    }
                    let holder = std::fs::read_to_string(&path).unwrap_or_default();
                    return Err(Error::Invalid(format!(
                        "工程正被其他进程写入（{holder}）。稍后重试，或删除 {}",
                        path.display()
                    )));
                }
                Err(e) => return Err(Error::Io(e.to_string())),
            }
        }
        Err(Error::Invalid("无法获取工程写锁".into()))
    }
}

impl Drop for ProjectLock {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}