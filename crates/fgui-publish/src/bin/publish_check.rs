use fgui_model::Project;
use fgui_publish::{parse, png_size, PubPackage};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

#[derive(Debug, Serialize)]
struct Mismatch {
    kind: String,
    id: String,
    detail: String,
}

#[derive(Debug, Default, Serialize)]
struct PackageReport {
    package: String,
    published_file: String,
    version: i32,
    compressed: bool,
    published_id: String,
    source_resources: usize,
    published_items: usize,
    published_sprites: usize,
    kinds: BTreeMap<String, usize>,
    errors: Vec<Mismatch>,
    warnings: Vec<Mismatch>,
}

fn main() {
    let mut project: Option<String> = None;
    let mut published: Option<String> = None;
    let mut json_out: Option<String> = None;
    let mut dump_items: Option<String> = None;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--project" => project = args.next(),
            "--published" => published = args.next(),
            "--json" => json_out = args.next(),
            "--dump-items" => dump_items = args.next(),
            "-h" | "--help" => {
                println!("usage: publish-check --project <dir> --published <dir> [--json out.json]");
                return;
            }
            other => panic!("unknown argument: {other}"),
        }
    }
    let (Some(project), Some(published)) = (project, published) else {
        eprintln!("usage: publish-check --project <dir> --published <dir> [--json out.json]");
        std::process::exit(2);
    };

    let proj = Project::open(Path::new(&project)).expect("open project");
    let pub_dir = PathBuf::from(&published);
    let referenced = referenced_ids(&proj);
    let mut reports = Vec::new();

    for pkg in &proj.packages {
        let file = pub_dir.join(format!("{}_fui.bytes", pkg.info.dir));
        if !file.is_file() {
            continue;
        }
        let bytes = std::fs::read(&file).expect("read published");
        let pubpkg = match parse(&bytes) {
            Ok(p) => p,
            Err(e) => {
                eprintln!("[{}] 解析失败：{e}", pkg.info.dir);
                continue;
            }
        };
        let mut r = PackageReport {
            package: pkg.info.dir.clone(),
            published_file: file.display().to_string(),
            version: pubpkg.version,
            compressed: pubpkg.compressed,
            published_id: pubpkg.id.clone(),
            source_resources: pkg.info.resources.len(),
            published_items: pubpkg.items.len(),
            published_sprites: pubpkg.sprites.len(),
            kinds: BTreeMap::new(),
            errors: Vec::new(),
            warnings: Vec::new(),
        };
        for it in &pubpkg.items {
            *r.kinds.entry(it.type_name.clone()).or_insert(0) += 1;
        }
        compare(pkg, &pubpkg, &pub_dir, &referenced, &mut r);
        reports.push(r);
    }

    if let Some(want) = dump_items {
        for pkg in &proj.packages {
            if pkg.info.dir != want {
                continue;
            }
            let file = pub_dir.join(format!("{}_fui.bytes", pkg.info.dir));
            let bytes = std::fs::read(&file).expect("read published");
            let pubpkg = parse(&bytes).expect("parse");
            println!("{}", serde_json::to_string_pretty(&pubpkg.items).unwrap());
        }
        return;
    }

    if let Some(path) = json_out {
        let payload =
            serde_json::json!({ "project": project, "published": published, "packages": reports });
        std::fs::write(path, serde_json::to_vec_pretty(&payload).unwrap()).unwrap();
    }

    let mut total = 0;
    for r in &reports {
        total += r.errors.len();
        println!(
            "{}: v{} compressed={} 源资源={} 发布项={} 切片={} 错误={} 警告={}",
            r.package,
            r.version,
            r.compressed,
            r.source_resources,
            r.published_items,
            r.published_sprites,
            r.errors.len(),
            r.warnings.len()
        );
        for m in r.errors.iter().take(8) {
            println!("   x [{}] {} {}", m.kind, m.id, m.detail);
        }
        if r.errors.len() > 8 {
            println!("   ... 另有 {} 条错误", r.errors.len() - 8);
        }
        for m in r.warnings.iter().take(3) {
            println!("   . [{}] {} {}", m.kind, m.id, m.detail);
        }
        if r.warnings.len() > 3 {
            println!("   ... 另有 {} 条警告", r.warnings.len() - 3);
        }
    }
    println!("合计错误：{total}");
    if total > 0 {
        std::process::exit(1);
    }
}

fn kind_to_type(kind: &str) -> Option<u8> {
    Some(match kind {
        "image" => 0,
        "movieclip" => 1,
        "sound" => 2,
        "component" => 3,
        "atlas" => 4,
        "font" => 5,
        "misc" => 7,
        "spine" => 9,
        "dragonbones" => 10,
        _ => return None,
    })
}

fn stem(name: &str) -> &str {
    name.rsplit_once('.').map(|(s, _)| s).unwrap_or(name)
}

fn is_hires(name: &str) -> bool {
    stem(name)
        .rsplit_once('@')
        .map(|(_, tail)| matches!(tail, "2x" | "3x" | "4x"))
        .unwrap_or(false)
}

fn referenced_ids(proj: &Project) -> BTreeSet<String> {
    let mut set = BTreeSet::new();
    for (_, _, path) in proj.component_files() {
        let Ok(text) = std::fs::read_to_string(&path) else { continue };
        let Ok(doc) = fgui_xml::parse(&text) else { continue };
        fn walk(e: &fgui_xml::Element, set: &mut BTreeSet<String>) {
            if let Some(src) = e.attr("src") {
                set.insert(src.to_string());
            }
            if let Some(url) = e.attr("url") {
                if let Some(rest) = url.strip_prefix("ui://") {
                    if rest.len() > 8 {
                        set.insert(rest[8..].to_string());
                    }
                }
            }
            for c in e.elems() {
                walk(c, set);
            }
        }
        walk(&doc.root, &mut set);
    }
    set
}

fn compare(
    pkg: &fgui_model::Package,
    pubpkg: &PubPackage,
    pub_dir: &Path,
    referenced: &BTreeSet<String>,
    r: &mut PackageReport,
) {
    let source_ids: BTreeSet<&str> = pkg.info.resources.iter().map(|x| x.id.as_str()).collect();
    let published_ids: BTreeSet<&str> = pubpkg.items.iter().map(|x| x.id.as_str()).collect();
    let published_stems: BTreeSet<&str> = pubpkg.items.iter().map(|x| stem(&x.name)).collect();

    for res in &pkg.info.resources {
        if kind_to_type(&res.kind).is_none() || published_ids.contains(res.id.as_str()) {
            continue;
        }
        let kind = if referenced.contains(&res.id) {
            "missing_referenced"
        } else if is_hires(&res.name) && published_stems.contains(stem(&res.name)) {
            "hires_variant"
        } else {
            "unused_not_published"
        };
        let m = Mismatch {
            kind: kind.into(),
            id: res.id.clone(),
            detail: format!("{} {}", res.kind, res.name),
        };
        if m.kind == "missing_referenced" {
            r.errors.push(m);
        } else {
            r.warnings.push(m);
        }
    }

    for it in &pubpkg.items {
        if !source_ids.contains(it.id.as_str()) {
            r.warnings.push(Mismatch {
                kind: "extra_in_publish".into(),
                id: it.id.clone(),
                detail: format!("{} {}", it.type_name, it.name),
            });
            continue;
        }
        let Some(res) = pkg.info.resources.iter().find(|x| x.id == it.id) else { continue };
        if let Some(want) = kind_to_type(&res.kind) {
            if want != it.type_id {
                r.errors.push(Mismatch {
                    kind: "type_mismatch".into(),
                    id: it.id.clone(),
                    detail: format!("源 {} vs 发布 {}", res.kind, it.type_name),
                });
            }
        }
        if !res.name.is_empty() && !it.name.is_empty() && stem(&res.name) != stem(&it.name) {
            r.errors.push(Mismatch {
                kind: "name_mismatch".into(),
                id: it.id.clone(),
                detail: format!("源 {} vs 发布 {}", res.name, it.name),
            });
        }
        if res.kind == "image" {
            let file = pkg.resource_file(res);
            let is_svg = file
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.eq_ignore_ascii_case("svg"))
                .unwrap_or(false);
            if is_svg {
                // SVG 在发布时被光栅化为固定像素（通常是 16×16），源文件没有像素尺寸可比
                r.warnings.push(Mismatch {
                    kind: "svg_rasterized".into(),
                    id: it.id.clone(),
                    detail: format!("{} 发布为 {}x{}", res.name, it.width, it.height),
                });
                continue;
            }
            match png_size(&file) {
                Ok((w, h)) => {
                    if w as i32 != it.width || h as i32 != it.height {
                        r.errors.push(Mismatch {
                            kind: "image_size_mismatch".into(),
                            id: it.id.clone(),
                            detail: format!(
                                "{} 像素 {}x{} vs 发布 {}x{}",
                                res.name, w, h, it.width, it.height
                            ),
                        });
                    }
                }
                Err(e) => r.errors.push(Mismatch {
                    kind: "image_unreadable".into(),
                    id: it.id.clone(),
                    detail: format!("{}: {e}", res.name),
                }),
            }
        }
    }

    // 图集切片越界
    let mut atlas_size: BTreeMap<&str, (u32, u32)> = BTreeMap::new();
    for it in &pubpkg.items {
        if it.type_id != 4 {
            continue;
        }
        let names = [
            it.file.clone().unwrap_or_default(),
            format!("{}.png", it.file.clone().unwrap_or_default()),
            format!("{}.png", it.name),
        ];
        for c in names {
            let p = pub_dir.join(&c);
            if p.is_file() {
                if let Ok(dim) = png_size(&p) {
                    atlas_size.insert(it.id.as_str(), dim);
                    break;
                }
            }
        }
    }
    for sp in &pubpkg.sprites {
        let Some((aw, ah)) = atlas_size.get(sp.atlas_id.as_str()) else { continue };
        let [x, y, w, h] = sp.rect;
        if x < 0 || y < 0 || w < 0 || h < 0 || x + w > *aw as i32 || y + h > *ah as i32 {
            r.errors.push(Mismatch {
                kind: "sprite_out_of_atlas".into(),
                id: sp.item_id.clone(),
                detail: format!("rect {}x{}+{}+{} 超出图集 {}x{}", w, h, x, y, aw, ah),
            });
        }
    }
}
