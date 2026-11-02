//! `fgui-import`：把外部图片/字体/音频登记进 FGUI 包。
//!
//! 例：
//! ```text
//! fgui-import --project D:/p --package Basic --kind font \
//!   --file D:/p/JTFont.ttf --path /fonts/ --exported
//! ```

use fgui_import::{import_checked, AssetKind, ImportRequest};
use fgui_import::{
    import_dragonbones, import_psd, import_spine, DragonBonesRequest, PsdRequest, SpineRequest,
};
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
    let raw: Vec<String> = std::env::args().skip(1).collect();
    if raw.first().map(String::as_str) == Some("psd") {
        run_psd(&raw[1..]);
        return;
    }
    if raw.first().map(String::as_str) == Some("spine") {
        run_spine(&raw[1..]);
        return;
    }
    if raw.first().map(String::as_str) == Some("dragonbones") {
        run_dragonbones(&raw[1..]);
        return;
    }
    let mut args = raw.into_iter();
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
    match import_checked(&req) {
        Ok(r) => println!("{}", serde_json::to_string_pretty(&r).unwrap()),
        Err(e) => {
            eprintln!("导入失败：{e}");
            std::process::exit(1);
        }
    }
}

fn run_psd(args: &[String]) {
    let mut project = None;
    let mut package = None;
    let mut file = None;
    let mut path = "/psd/".to_string();
    let mut prefix = String::new();
    let mut flatten = true;
    let mut layers = false;
    let mut include_hidden = false;
    let mut manifest = None;
    let mut component = None;
    let mut component_path = "/".to_string();
    let mut nested = false;
    let mut text_padding: f32 = 0.25;
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        match a.as_str() {
            "--project" => {
                i += 1;
                project = args.get(i).map(PathBuf::from);
            }
            "--package" => {
                i += 1;
                package = args.get(i).cloned();
            }
            "--file" | "--input" => {
                i += 1;
                file = args.get(i).map(PathBuf::from);
            }
            "--path" => {
                i += 1;
                path = args.get(i).cloned().unwrap_or(path);
            }
            "--prefix" => {
                i += 1;
                prefix = args.get(i).cloned().unwrap_or_default();
            }
            "--no-flatten" => flatten = false,
            "--flatten" => flatten = true,
            "--layers" => layers = true,
            "--include-hidden" => include_hidden = true,
            "--manifest" => {
                i += 1;
                manifest = args.get(i).map(PathBuf::from);
            }
            "--component" => {
                i += 1;
                component = args.get(i).cloned();
            }
            "--component-path" => {
                i += 1;
                component_path = args.get(i).cloned().unwrap_or(component_path);
            }
            "--nested" => nested = true,
            "--text-padding" => {
                i += 1;
                let raw = args.get(i).map(String::as_str).unwrap_or_else(|| {
                    eprintln!("--text-padding 缺少数值");
                    std::process::exit(2)
                });
                text_padding = raw.parse().unwrap_or_else(|_| {
                    eprintln!("--text-padding 需为数字：{raw}");
                    std::process::exit(2)
                });
            }
            "--no-text-padding" => text_padding = 0.0,
            "-h" | "--help" => {
                eprintln!("用法：fgui-import psd --project <工程> --package <包> --file <psd> [--path /psd/] [--prefix x] [--no-flatten] [--layers] [--include-hidden] [--component Home.xml] [--nested] [--text-padding 0.25|0] [--manifest out.json]");
                std::process::exit(2);
            }
            other => {
                eprintln!("未知参数：{other}");
                std::process::exit(2);
            }
        }
        i += 1;
    }
    let req = PsdRequest {
        project: project.unwrap_or_else(|| {
            eprintln!("缺少 --project");
            std::process::exit(2)
        }),
        package: package.unwrap_or_else(|| {
            eprintln!("缺少 --package");
            std::process::exit(2)
        }),
        source: file.unwrap_or_else(|| {
            eprintln!("缺少 --file");
            std::process::exit(2)
        }),
        path,
        prefix,
        flatten,
        layers,
        include_hidden,
        manifest,
        component,
        component_path,
        nested,
        text_padding,
    };
    match import_psd(&req) {
        Ok(r) => println!("{}", serde_json::to_string_pretty(&r).unwrap()),
        Err(e) => {
            eprintln!("PSD 导入失败：{e}");
            std::process::exit(1);
        }
    }
}

fn run_spine(args: &[String]) {
    let mut project = None;
    let mut package = None;
    let mut skeleton = None;
    let mut atlas = None;
    let mut textures = Vec::new();
    let mut path = "/spine/".to_string();
    let mut width = 0;
    let mut height = 0;
    let mut anchor = "0,0".to_string();
    let mut atlas_names = None;
    let mut exported = false;
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        match a.as_str() {
            "--project" => {
                i += 1;
                project = args.get(i).map(PathBuf::from);
            }
            "--package" => {
                i += 1;
                package = args.get(i).cloned();
            }
            "--file" | "--skeleton" => {
                i += 1;
                skeleton = args.get(i).map(PathBuf::from);
            }
            "--atlas" => {
                i += 1;
                atlas = args.get(i).map(PathBuf::from);
            }
            "--texture" => {
                i += 1;
                if let Some(p) = args.get(i) {
                    textures.push(PathBuf::from(p));
                }
            }
            "--path" => {
                i += 1;
                path = args.get(i).cloned().unwrap_or(path);
            }
            "--width" => {
                i += 1;
                width = args.get(i).and_then(|s| s.parse().ok()).unwrap_or(0);
            }
            "--height" => {
                i += 1;
                height = args.get(i).and_then(|s| s.parse().ok()).unwrap_or(0);
            }
            "--anchor" => {
                i += 1;
                anchor = args.get(i).cloned().unwrap_or(anchor);
            }
            "--atlas-names" => {
                i += 1;
                atlas_names = args.get(i).cloned();
            }
            "--exported" => exported = true,
            "-h" | "--help" => {
                eprintln!("用法：fgui-import spine --project <工程> --package <包> --skeleton <skel|json> [--atlas a.atlas] [--texture t.png ...] [--path /spine/] [--width N --height N] [--anchor x,y] [--atlas-names name] [--exported]");
                std::process::exit(2);
            }
            other => {
                eprintln!("未知参数：{other}");
                std::process::exit(2);
            }
        }
        i += 1;
    }
    let req = SpineRequest {
        project: project.unwrap_or_else(|| {
            eprintln!("缺少 --project");
            std::process::exit(2)
        }),
        package: package.unwrap_or_else(|| {
            eprintln!("缺少 --package");
            std::process::exit(2)
        }),
        path,
        skeleton: skeleton.unwrap_or_else(|| {
            eprintln!("缺少 --skeleton");
            std::process::exit(2)
        }),
        atlas,
        textures,
        width,
        height,
        anchor,
        atlas_names,
        exported,
    };
    match import_spine(&req) {
        Ok(r) => println!("{}", serde_json::to_string_pretty(&r).unwrap()),
        Err(e) => {
            eprintln!("Spine 导入失败：{e}");
            std::process::exit(1);
        }
    }
}

fn run_dragonbones(args: &[String]) {
    let mut project = None;
    let mut package = None;
    let mut skeleton = None;
    let mut texture_json = None;
    let mut texture = None;
    let mut path = "/dragon/".to_string();
    let mut width = 0;
    let mut height = 0;
    let mut anchor = "0,0".to_string();
    let mut atlas_names = String::new();
    let mut exported = false;
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        match a.as_str() {
            "--project" => {
                i += 1;
                project = args.get(i).map(PathBuf::from);
            }
            "--package" => {
                i += 1;
                package = args.get(i).cloned();
            }
            "--skeleton" | "--file" => {
                i += 1;
                skeleton = args.get(i).map(PathBuf::from);
            }
            "--texture-json" => {
                i += 1;
                texture_json = args.get(i).map(PathBuf::from);
            }
            "--texture" => {
                i += 1;
                texture = args.get(i).map(PathBuf::from);
            }
            "--path" => {
                i += 1;
                path = args.get(i).cloned().unwrap_or(path);
            }
            "--width" => {
                i += 1;
                width = args.get(i).and_then(|s| s.parse().ok()).unwrap_or(0);
            }
            "--height" => {
                i += 1;
                height = args.get(i).and_then(|s| s.parse().ok()).unwrap_or(0);
            }
            "--anchor" => {
                i += 1;
                anchor = args.get(i).cloned().unwrap_or(anchor);
            }
            "--atlas-names" => {
                i += 1;
                atlas_names = args.get(i).cloned().unwrap_or_default();
            }
            "--exported" => exported = true,
            "-h" | "--help" => {
                eprintln!("用法：fgui-import dragonbones --project <工程> --package <包> --skeleton <ske.json> --texture-json <tex.json> --texture <png> [--path /dragon/] [--width N --height N] [--anchor x,y] [--atlas-names name] [--exported]");
                std::process::exit(2);
            }
            other => {
                eprintln!("未知参数：{other}");
                std::process::exit(2);
            }
        }
        i += 1;
    }
    let req = DragonBonesRequest {
        project: project.unwrap_or_else(|| {
            eprintln!("缺少 --project");
            std::process::exit(2)
        }),
        package: package.unwrap_or_else(|| {
            eprintln!("缺少 --package");
            std::process::exit(2)
        }),
        path,
        skeleton: skeleton.unwrap_or_else(|| {
            eprintln!("缺少 --skeleton");
            std::process::exit(2)
        }),
        texture_json: texture_json.unwrap_or_else(|| {
            eprintln!("缺少 --texture-json");
            std::process::exit(2)
        }),
        texture: texture.unwrap_or_else(|| {
            eprintln!("缺少 --texture");
            std::process::exit(2)
        }),
        width,
        height,
        anchor,
        atlas_names,
        exported,
    };
    match import_dragonbones(&req) {
        Ok(r) => println!("{}", serde_json::to_string_pretty(&r).unwrap()),
        Err(e) => {
            eprintln!("DragonBones 导入失败：{e}");
            std::process::exit(1);
        }
    }
}
