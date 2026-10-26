//! PNG trim + 布局生成的回归：官方 Basic 的 87 张图（PNG/SVG）逐项。
//!
//! 依赖工程资源目录；找不到时跳过（和 roundtrip 测试同样的约定）。

use fgui_publish::atlas::{build_layout, AtlasSource, PackSettings, SourceKind, TrimInfo};
use std::path::{Path, PathBuf};

const ASSET_DIRS: &[&str] = &[
    "D:/git-clone/future_lab/fgui_lab/assets/Basic",
    "C:/Temp/fgui-oracle/assets/Basic",
];

fn image_path(pkg_dir: &Path, path: &str, name: &str) -> PathBuf {
    pkg_dir.join(path.trim_start_matches('/')).join(name)
}

#[test]
fn basic_png_trim_and_layout_match_official() {
    let Some(pkg_dir) = ASSET_DIRS
        .iter()
        .map(PathBuf::from)
        .find(|p| p.join("package.xml").is_file())
    else {
        eprintln!("SKIP: 找不到 Basic assets");
        return;
    };
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/il2cpp-atlas/ida/basic-sprites.json");
    let entries: Vec<serde_json::Value> =
        serde_json::from_str(&std::fs::read_to_string(&fixture).expect("fixture"))
            .expect("parse fixture");
    let xml = std::fs::read_to_string(pkg_dir.join("package.xml")).expect("package.xml");
    let doc = fgui_xml::parse(&xml).expect("parse package.xml");
    let mut images = std::collections::HashMap::new();
    for e in doc.root.elems().flat_map(|e| e.elems()) {
        if e.name != "image" {
            continue;
        }
        let Some(id) = e.attr("id") else { continue };
        let name = e.attr("name").unwrap_or_default();
        let path = e.attr("path").unwrap_or_default();
        let width = e
            .attr("width")
            .and_then(|s| s.parse::<i32>().ok())
            .unwrap_or(0);
        let height = e
            .attr("height")
            .and_then(|s| s.parse::<i32>().ok())
            .unwrap_or(0);
        let scale = e.attr("scale").unwrap_or("");
        let disable_trim = e.attr("disableTrim") == Some("true");
        let trim = scale != "9grid" && !disable_trim;
        images.insert(
            id.to_string(),
            (name.to_string(), path.to_string(), width, height, trim),
        );
    }

    let mut sources = Vec::with_capacity(entries.len());
    for e in &entries {
        let id = e["sprite"].as_str().expect("sprite id");
        let (name, path, w, h, trim) = images.get(id).unwrap_or_else(|| panic!("no image {id}"));
        let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
        let kind = if ext == "png" {
            SourceKind::Png
        } else {
            SourceKind::Other
        };
        let trim_override = if kind == SourceKind::Png {
            None
        } else {
            let t = e["trimmed"].as_array().expect("trimmed");
            let o = e["offset"].as_array().expect("offset");
            Some(TrimInfo {
                width: t[0].as_i64().unwrap() as i32,
                height: t[1].as_i64().unwrap() as i32,
                offset: [
                    o[0].as_i64().unwrap() as i32,
                    o[1].as_i64().unwrap() as i32,
                    o[2].as_i64().unwrap() as i32,
                    o[3].as_i64().unwrap() as i32,
                ],
            })
        };
        sources.push(AtlasSource {
            id: id.to_string(),
            path: image_path(&pkg_dir, path, name),
            width: *w,
            height: *h,
            kind,
            trim: *trim,
            trim_override,
        });
    }

    let layout = build_layout(&sources, 1024, 512, &PackSettings::default()).expect("build layout");
    assert_eq!(layout.sprites.len(), 87);
    assert_eq!(layout.atlases.len(), 1);
    assert_eq!(
        (layout.atlases[0].width, layout.atlases[0].height),
        (1024, 512)
    );

    for (i, (sp, e)) in layout.sprites.iter().zip(entries.iter()).enumerate() {
        let rect = e["rect"].as_array().expect("rect");
        let want_rect = [
            rect[0].as_i64().unwrap() as i32,
            rect[1].as_i64().unwrap() as i32,
            rect[2].as_i64().unwrap() as i32,
            rect[3].as_i64().unwrap() as i32,
        ];
        let want_rot = e["rotated"].as_bool().unwrap();
        let off = e["offset"].as_array().expect("offset");
        let want_off = [
            off[0].as_i64().unwrap() as i32,
            off[1].as_i64().unwrap() as i32,
            off[2].as_i64().unwrap() as i32,
            off[3].as_i64().unwrap() as i32,
        ];
        assert_eq!(sp.sprite_id.as_deref(), e["sprite"].as_str());
        assert_eq!(
            (sp.rect, sp.rotated),
            (want_rect, want_rot),
            "sprite {i} rect"
        );
        assert_eq!(sp.offset, Some(want_off), "sprite {i} offset");
    }
    eprintln!("Basic trim+layout 87/87: {} sources", sources.len());
}
