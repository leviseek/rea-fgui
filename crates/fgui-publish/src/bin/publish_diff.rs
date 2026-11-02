//! `publish-diff`：两个 `*_fui.bytes` 的字节级差异报告（带结构归因）。
//!
//! ```text
//! publish-diff <expected.bytes> <actual.bytes> [--max-runs N] [--all]
//!   --all  把每一段差异的十六进制都打出来（默认只打前 8 段）
//! ```

use fgui_publish::decode::decode;
use fgui_publish::diff;

fn main() {
    let mut args = std::env::args().skip(1);
    let mut files: Vec<String> = Vec::new();
    let mut max_runs = 40usize;
    let mut all = false;
    while let Some(a) = args.next() {
        match a.as_str() {
            "--max-runs" => max_runs = args.next().and_then(|v| v.parse().ok()).unwrap_or(40),
            "--all" => all = true,
            "-h" | "--help" => {
                println!("publish-diff <expected.bytes> <actual.bytes> [--max-runs N] [--all]");
                return;
            }
            other => files.push(other.to_string()),
        }
    }
    if files.len() != 2 {
        eprintln!("需要两个文件：publish-diff <expected.bytes> <actual.bytes>");
        std::process::exit(2);
    }
    let expected = std::fs::read(&files[0]).unwrap_or_else(|e| panic!("读 {} 失败：{e}", files[0]));
    let actual = std::fs::read(&files[1]).unwrap_or_else(|e| panic!("读 {} 失败：{e}", files[1]));
    let pkg = decode(&expected).ok();
    let d = diff::diff(&expected, &actual);
    println!("== {} vs {} ==", files[0], files[1]);
    print!("{}", diff::report(&d, pkg.as_ref(), max_runs));
    let show = if all {
        d.runs.len()
    } else {
        d.runs.len().min(8)
    };
    for i in 0..show {
        println!("\n{}", diff::detail(&d, &expected, &actual, i, 96));
    }
    if !d.identical {
        std::process::exit(1);
    }
}
