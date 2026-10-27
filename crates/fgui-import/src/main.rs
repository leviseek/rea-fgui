//! `fgui-import`：把外部图片/字体/音频登记进 FGUI 包。
//!
//! 例：
//! ```text
//! fgui-import --project D:/p --package Basic --kind font \
//!   --file D:/p/JTFont.ttf --path /fonts/ --exported
//! ```

use fgui_import::{import, AssetKind, ImportRequest};
use std::collections::HashMap;
use std::path::PathBuf;

fn usage() -> ! {
    eprintln!(
        "用法：fgui-import --project <工程> --package <包> --kind <image|font|sound> \
         --file <源文件> [--path /images/] [--name <目标名>] [--exported] [--attr k=v ...]"
    );
    std::process::exit(2)
}

fn main() {
    let mut args = std::env::args().skip(1);
    let mut project = None;
    let mut package = None;
    let mut kind = None;
    let mut file = None;
    let mut path = "/".to_string();
    let mut name = None;
    let mut exported = false;
    let mut attrs: HashMap<String, String> = HashMap::new();
    while let Some(a) = args.next() {
        match a.as_str() {
            "--project" => project = args.next().map(PathBuf::from),
            "--package" => package = args.next(),
            "--kind" => kind = args.next(),
            "--file" => file = args.next().map(PathBuf::from),
            "--path" => path = args.next().unwrap_or_else(|| usage()),
            "--name" => name = args.next(),
            "--exported" => exported = true,
            "--attr" => {
                let kv = args.next().unwrap_or_else(|| usage());
                let (k, v) = kv.split_once('=').unwrap_or_else(|| usage());
                attrs.insert(k.to_string(), v.to_string());
            }
            "-h" | "--help" => usage(),
            other => {
                eprintln!("未知参数：{other}");
                usage();
            }
        }
    }
    let project = project.unwrap_or_else(|| usage());
    let package = package.unwrap_or_else(|| usage());
    let kind = AssetKind::from_str(&kind.unwrap_or_else(|| usage())).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(2);
    });
    let source = file.unwrap_or_else(|| usage());
    let mut attrs: Vec<(String, String)> = attrs.into_iter().collect();
    attrs.sort_by(|a, b| a.0.cmp(&b.0));
    if kind == AssetKind::Font && attrs.is_empty() {
        attrs.push(("renderMode".into(), "sdfaa".into()));
        attrs.push(("samplePointSize".into(), "90".into()));
    }
    let req = ImportRequest {
        project,
        package,
        kind,
        source,
        path,
        name,
        exported,
        attrs,
    };
    match import(&req) {
        Ok(r) => println!("{}", serde_json::to_string_pretty(&r).unwrap()),
        Err(e) => {
            eprintln!("导入失败：{e}");
            std::process::exit(1);
        }
    }
}
