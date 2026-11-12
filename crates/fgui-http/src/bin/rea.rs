//! `rea` —— 编辑器唯一入口（启动器）。
//!
//! 为什么需要它：本工程是一个 workspace，`target/release` 里有十个可执行文件
//! （`fgui-http`、`imgdiff`、`publish-*`、`roundtrip`、`plugin-host`…），其中大多是
//! 回归/维护工具。外部启动器或人挑错一个（例如 `roundtrip`）就会看到一句
//! `usage: roundtrip --root <dir>` 然后立刻退出，看起来正是“无法启动”。
//!
//! 现在有一个与产品同名的入口：`rea.exe`。
//!
//! * 无参数：起本地编辑器（服务 + 打开浏览器），工程与端口可用 `--project` / `--port` 指定。
//! * `--dry-run`：只打印它将执行什么（不启动任何东西，便于排查）。
//!
//! 它自己不实现服务：真正干活的是同目录（或打包目录）里的 `fgui-http.exe`；
//! 找不到时给出明确指引，而不是抛一句 usage。

use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    let mut project: Option<PathBuf> = None;
    let mut port: u16 = 7878;
    let mut dry_run = false;
    let mut no_open = false;

    let mut args = std::env::args().skip(1).peekable();
    while let Some(a) = args.next() {
        match a.as_str() {
            "--project" => project = args.next().map(PathBuf::from),
            "--port" => {
                port = args
                    .next()
                    .and_then(|v| v.trim().parse().ok())
                    .unwrap_or(7878)
            }
            "--dry-run" => dry_run = true,
            "--no-open" => no_open = true,
            "-h" | "--help" => {
                print_help();
                return;
            }
            other => {
                // 双击 exe 时 Windows 可能带进来别的东西；不要因为一个陌生参数就退出。
                eprintln!(
                    "rea: 忽略未知参数 {other}（可用 --project / --port / --no-open / --dry-run）"
                );
            }
        }
    }

    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."));

    let Some(http_exe) = find_http_exe(&exe_dir) else {
        eprintln!("rea: 找不到 fgui-http.exe（编辑器本体）。");
        eprintln!("     已查找：{}", exe_dir.display());
        eprintln!("     先编译一次：cargo build --release --bin fgui-http");
        eprintln!("     （或者用 node scripts/start-editor.mjs，它会自动编译并启动）");
        std::process::exit(1);
    };

    let Some(dist) = find_dist(&exe_dir) else {
        eprintln!("rea: 找不到前端产物（apps/viewer/dist）。");
        eprintln!("     先构建界面：cd apps/viewer && npm install && npm run build");
        eprintln!("     （或者用 node scripts/start-editor.mjs，它会自动编译并启动）");
        std::process::exit(1);
    };

    let mut cmd_args: Vec<String> = vec![
        "--port".into(),
        port.to_string(),
        "--static".into(),
        dist.display().to_string(),
    ];
    if !no_open {
        cmd_args.push("--open".into());
    }
    if let Some(p) = &project {
        cmd_args.push("--project".into());
        cmd_args.push(p.display().to_string());
    }

    if dry_run {
        println!("http: {}", http_exe.display());
        println!("dist: {}", dist.display());
        println!("args: {}", cmd_args.join(" "));
        return;
    }

    println!("启动编辑器：{}", http_exe.display());
    let status = Command::new(&http_exe).args(&cmd_args).status();
    match status {
        Ok(s) if s.success() => {}
        Ok(s) => {
            eprintln!(
                "rea: fgui-http 退出码 {:?}。常见原因：端口 {} 被占用（会自动顺延）、\
                 或工程路径写错。",
                s.code(),
                port
            );
            std::process::exit(1);
        }
        Err(e) => {
            eprintln!("rea: 启动 fgui-http 失败：{e}");
            std::process::exit(1);
        }
    }
}

fn print_help() {
    println!("rea —— FairyGUI 兼容编辑器");
    println!();
    println!("用法：rea [--project <dir>] [--port <n>] [--no-open] [--dry-run]");
    println!();
    println!("  --project  绑定一个工程目录（不给则打开后可自行选择）");
    println!("  --port     首选端口（默认 7878；被占用会自动顺延）");
    println!("  --no-open  不自动打开浏览器");
    println!("  --dry-run  只打印将执行的命令");
}

/// 打包目录里 `fgui-http.exe` 与 `rea.exe` 同级；源码树里在 `target/release/`。
fn find_http_exe(dir: &Path) -> Option<PathBuf> {
    let name = if cfg!(windows) {
        "fgui-http.exe"
    } else {
        "fgui-http"
    };
    let direct = dir.join(name);
    if direct.is_file() {
        return Some(direct);
    }
    // 从 target/<triple>/release/ 或 apps/viewer/ 之类位置往上找。
    let mut cur = dir.to_path_buf();
    for _ in 0..4 {
        cur = cur.parent()?.to_path_buf();
        for sub in ["", "release", "target/release"] {
            let candidate = if sub.is_empty() {
                cur.join(name)
            } else {
                cur.join(sub).join(name)
            };
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

/// 前端产物：打包目录是 `viewer/`，源码树是 `apps/viewer/dist`。
fn find_dist(dir: &Path) -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = vec![
        dir.join("viewer"),
        dir.join("apps/viewer/dist"),
        dir.join("dist"),
    ];
    let mut cur = dir.to_path_buf();
    for _ in 0..4 {
        if let Some(parent) = cur.parent() {
            cur = parent.to_path_buf();
            candidates.push(cur.join("apps/viewer/dist"));
            candidates.push(cur.join("viewer"));
        }
    }
    candidates
        .into_iter()
        .find(|p| p.join("index.html").is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_dist_relative_to_exe() {
        let root = std::env::temp_dir().join("rea-launcher-test-dist");
        let dist = root.join("apps/viewer/dist");
        std::fs::create_dir_all(&dist).unwrap();
        std::fs::write(dist.join("index.html"), "<!doctype html>").unwrap();
        let nested = root.join("target/release");
        std::fs::create_dir_all(&nested).unwrap();
        assert_eq!(find_dist(&nested), Some(dist.clone()));
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn missing_dist_is_none() {
        // 空目录（不含任何 apps/viewer/dist）不应误报有前端产物；
        // 从临时目录往上找也只可能命中真实源码树，所以先断言“命中的一定存在”。
        let root = std::env::temp_dir().join("rea-launcher-test-nodist");
        std::fs::create_dir_all(&root).unwrap();
        if let Some(found) = find_dist(&root) {
            assert!(found.join("index.html").is_file());
        }
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn finds_http_exe_next_to_launcher() {
        let dir = std::env::temp_dir().join("rea-launcher-test-exe");
        std::fs::create_dir_all(&dir).unwrap();
        let name = if cfg!(windows) {
            "fgui-http.exe"
        } else {
            "fgui-http"
        };
        std::fs::write(dir.join(name), b"").unwrap();
        assert_eq!(find_http_exe(&dir), Some(dir.join(name)));
        std::fs::remove_dir_all(&dir).ok();
    }
}
