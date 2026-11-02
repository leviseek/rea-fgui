//! 工程写锁：所有写入口（属性编辑 / 结构编辑 / 资产导入 / 撤销）共用一把锁。
//!
//! 锁文件放在工程根 `.fgui-mcp.lock`，内容是 `<pid> <秒级时间戳> <nonce>`；
//! 持有期间每 60 秒原子刷新时间戳（长导入/大批量操作不会被当成残留锁）。
//! 超过 10 分钟没有刷新才回收；Drop 只删自己 nonce 的锁，避免误删别人的新锁。
//! 锁必须在**读工程之前**拿到，否则两个写者会各自读到旧状态、后写者覆盖先写者。

use crate::{Error, Result};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

const STALE_SECS: u64 = 600;
const HEARTBEAT_SECS: u64 = 60;

#[derive(Debug)]
pub struct ProjectLock {
    path: PathBuf,
    nonce: String,
    stop: Arc<AtomicBool>,
    heartbeat: Option<JoinHandle<()>>,
}

impl ProjectLock {
    /// 排他锁：同一工程同一时刻只允许一个写者；超过 10 分钟未刷新的残留锁会被回收。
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
                    let nonce = now_nanos_hex();
                    let content = lock_content(&nonce);
                    if let Err(e) = f.write_all(content.as_bytes()) {
                        drop(f);
                        let _ = std::fs::remove_file(&path);
                        return Err(Error::Io(format!("写锁文件 {} 失败：{e}", path.display())));
                    }
                    drop(f);

                    let stop = Arc::new(AtomicBool::new(false));
                    let heartbeat = {
                        let stop = stop.clone();
                        let path = path.clone();
                        let nonce = nonce.clone();
                        thread::spawn(move || {
                            let mut ticks = 0u64;
                            while !stop.load(Ordering::Relaxed) {
                                thread::sleep(Duration::from_millis(100));
                                if stop.load(Ordering::Relaxed) {
                                    break;
                                }
                                ticks += 1;
                                if !ticks.is_multiple_of(HEARTBEAT_SECS * 10) {
                                    continue;
                                }
                                if !path.is_file() {
                                    break;
                                }
                                if crate::atomic::write_atomic(
                                    &path,
                                    lock_content(&nonce).as_bytes(),
                                )
                                .is_err()
                                {
                                    break;
                                }
                            }
                        })
                    };
                    return Ok(ProjectLock {
                        path,
                        nonce,
                        stop,
                        heartbeat: Some(heartbeat),
                    });
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                    let stale = std::fs::read_to_string(&path)
                        .ok()
                        .and_then(|s| s.split_whitespace().nth(1)?.parse::<u64>().ok())
                        .map(|t| now_secs().saturating_sub(t) > STALE_SECS)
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
        self.stop.store(true, Ordering::Relaxed);
        if let Some(heartbeat) = self.heartbeat.take() {
            let _ = heartbeat.join();
        }
        let pid = std::process::id().to_string();
        let owned = std::fs::read_to_string(&self.path)
            .ok()
            .map(|s| {
                let mut it = s.split_whitespace();
                it.next() == Some(pid.as_str()) && it.nth(1) == Some(self.nonce.as_str())
            })
            .unwrap_or(false);
        if owned {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

fn lock_content(nonce: &str) -> String {
    format!("{} {} {nonce}\n", std::process::id(), now_secs())
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn now_nanos_hex() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{nanos:x}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drop_does_not_remove_foreign_lock() {
        let root = std::env::temp_dir().join(format!("rea-lock-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let lock = ProjectLock::acquire(&root).unwrap();
        std::fs::write(root.join(".fgui-mcp.lock"), "999999 999999 foreign\n").unwrap();
        drop(lock);
        assert!(
            root.join(".fgui-mcp.lock").is_file(),
            "不应删除他人 nonce 的锁"
        );
        std::fs::remove_dir_all(&root).unwrap();
    }
}
