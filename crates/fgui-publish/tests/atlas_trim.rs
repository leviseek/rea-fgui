//! PNG/SVG trim + 布局生成的回归：官方 Basic 的 87 张图逐项。
//!
//! 依赖工程资源目录；找不到时跳过（和 roundtrip 测试同样的约定）。

use fgui_publish::atlas::{
    build_layout, write_atlas_png, write_png_canonical, AtlasSource, PackSettings, SourceKind,
};
use std::path::{Path, PathBuf};

use image::{Rgba, RgbaImage};

const ASSET_DIRS: &[&str] = &[
    "D:/git-clone/future_lab/fgui_lab/assets/Basic",
    "C:/Temp/fgui-oracle/assets/Basic",
];

fn image_path(pkg_dir: &Path, path: &str, name: &str) -> PathBuf {
    pkg_dir.join(path.trim_start_matches('/')).join(name)
}

#[test]
fn basic_trim_and_layout_match_official() {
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
        let trim = scale != "9grid" && scale != "tile" && !disable_trim;
        let duplicate = e.attr("duplicatePadding") == Some("true");
        images.insert(
            id.to_string(),
            (
                name.to_string(),
                path.to_string(),
                width,
                height,
                trim,
                duplicate,
            ),
        );
    }

    let mut sources = Vec::with_capacity(entries.len());
    for e in &entries {
        let id = e["sprite"].as_str().expect("sprite id");
        let (name, path, w, h, trim, duplicate) =
            images.get(id).unwrap_or_else(|| panic!("no image {id}"));
        let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
        let kind = match ext.as_str() {
            "png" => SourceKind::Png,
            "svg" => SourceKind::Svg,
            _ => SourceKind::Other,
        };
        let trim_override = None;
        sources.push(AtlasSource {
            id: id.to_string(),
            path: image_path(&pkg_dir, path, name),
            width: *w,
            height: *h,
            kind,
            trim: *trim,
            trim_override,
            duplicate_padding: *duplicate,
            data: None,
            publish_offset: true,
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
    let out_png = std::path::PathBuf::from("C:/Temp/basic-generated-atlas.png");
    write_atlas_png(&sources, &layout, &out_png).expect("write atlas png");
    let official_png = std::path::PathBuf::from("C:/Temp/fgui-baseline2/ui_dist/Basic_atlas0.png");
    if official_png.is_file() {
        let got = image::open(&out_png).expect("open generated").to_rgba8();
        let want = image::open(&official_png)
            .expect("open official")
            .to_rgba8();
        assert_eq!(got.dimensions(), want.dimensions());
        let mut diff = 0u64;
        for (a, b) in got.pixels().zip(want.pixels()) {
            if a != b {
                diff += 1;
            }
        }
        eprintln!("atlas png pixels: {} diff / {}", diff, got.pixels().count());
        // 官方用 libvips 光栅化 SVG；能动态加载编辑器 DLL 时必须 0 差异。
        // 找不到 libvips 时回退 resvg，允许 SVG 边缘 903 像素抗锯齿差。
        if fgui_publish::vips::available() {
            assert_eq!(diff, 0, "libvips 可用时 atlas PNG 应逐像素一致");
        } else {
            assert!(diff < 5000, "atlas PNG diff too large: {diff}");
        }
    }
    eprintln!("Basic trim+layout 87/87: {} sources", sources.len());
}

#[test]
fn standalone_atlas_matches_official_shape() {
    use fgui_publish::atlas::standalone_layout;
    let layout = standalone_layout("kpzgiua3", 512, 512);
    assert_eq!(layout.atlases.len(), 1);
    assert_eq!(layout.atlases[0].id.as_deref(), Some("atlas_kpzgiua3"));
    assert_eq!(
        layout.atlases[0].file.as_deref(),
        Some("atlas_kpzgiua3.png")
    );
    assert_eq!(
        (layout.atlases[0].width, layout.atlases[0].height),
        (512, 512)
    );
    let sp = &layout.sprites[0];
    assert_eq!(sp.sprite_id.as_deref(), Some("kpzgiua3"));
    assert_eq!(sp.atlas_id.as_deref(), Some("atlas_kpzgiua3"));
    assert_eq!(sp.rect, [0, 0, 512, 512]);
    assert_eq!(sp.offset, None);
    assert!(!sp.rotated);
}

#[test]
fn canonical_png_is_deterministic() {
    let mut img = RgbaImage::new(4, 3);
    for (x, y, p) in img.enumerate_pixels_mut() {
        *p = Rgba([x as u8 * 30, y as u8 * 50, 7, 255]);
    }
    let a = std::env::temp_dir().join("fgui-canonical-a.png");
    let b = std::env::temp_dir().join("fgui-canonical-b.png");
    write_png_canonical(&img, &a).expect("write a");
    write_png_canonical(&img, &b).expect("write b");
    let da = std::fs::read(&a).expect("read a");
    let db = std::fs::read(&b).expect("read b");
    assert_eq!(da, db, "canonical PNG 必须可复现");
    assert_eq!(&da[..8], &[0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);
    assert_eq!(&da[12..16], b"IHDR");
    // 只允许 IHDR / IDAT / IEND 三个 chunk。
    let mut i = 8;
    let mut chunks = Vec::new();
    while i < da.len() {
        let len = u32::from_be_bytes(da[i..i + 4].try_into().unwrap()) as usize;
        chunks.push(&da[i + 4..i + 8]);
        i += 12 + len;
    }
    assert_eq!(chunks, vec![b"IHDR", b"IDAT", b"IEND"]);
    let _ = std::fs::remove_file(a);
    let _ = std::fs::remove_file(b);
}
