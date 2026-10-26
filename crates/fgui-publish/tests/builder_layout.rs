//! Builder 主图集 + 独立纹理集的布局回归。
//!
//! 输入顺序使用官方 `builder-sprites.json`（与 Basic 的 `basic-sprites.json` 同约定）；
//! 本测试只验证布局生成，不依赖官方 `Builder_fui.bytes` 的 rawData。

use fgui_publish::atlas::{
    build_layout, build_layout_with_standalones, standalone_layout, AtlasLayout, AtlasSource,
    PackSettings, SourceKind,
};
use std::path::{Path, PathBuf};

const ASSET_DIRS: &[&str] = &[
    "D:/git-clone/future_lab/fgui_lab/assets/Builder",
    "C:/Temp/fgui-oracle/assets/Builder",
];

fn image_path(pkg_dir: &Path, path: &str, name: &str) -> PathBuf {
    pkg_dir.join(path.trim_start_matches('/')).join(name)
}

fn read_u16(d: &[u8], p: &mut usize) -> u16 {
    let v = u16::from_be_bytes([d[*p], d[*p + 1]]);
    *p += 2;
    v
}
fn read_i16(d: &[u8], p: &mut usize) -> i16 {
    read_u16(d, p) as i16
}
fn read_i32(d: &[u8], p: &mut usize) -> i32 {
    let v = i32::from_be_bytes([d[*p], d[*p + 1], d[*p + 2], d[*p + 3]]);
    *p += 4;
    v
}

/// 仅取 `.jta` 内嵌纹理字节（帧元数据由 xmlpkg 的 rawData 生成覆盖）。
fn jta_textures(data: &[u8]) -> Vec<Vec<u8>> {
    let mut p = 0;
    let mark = read_u16(data, &mut p) as usize;
    p += mark;
    let version = read_i32(data, &mut p);
    p += 1; // fps
    p += 3;
    if version >= 102 {
        p += 4;
        p += 2;
        p += 2;
    }
    p += 1; // speed
    p += 1; // repeat
    p += 1; // swing
    let frame_count = read_i16(data, &mut p) as usize;
    p += frame_count * 12;
    let tex_count = read_i16(data, &mut p) as usize;
    let mut out = Vec::with_capacity(tex_count);
    for _ in 0..tex_count {
        let len = read_i32(data, &mut p) as usize;
        out.push(data[p..p + len].to_vec());
        p += len;
    }
    out
}

fn source_for(
    pkg_dir: &Path,
    id: &str,
    images: &std::collections::HashMap<String, (String, String, i32, i32, bool, bool)>,
    jta: &Path,
    textures: &mut Option<Vec<Vec<u8>>>,
    rect: &[i64],
    rotated: bool,
) -> AtlasSource {
    if let Some((name, path, w, h, trim, duplicate)) = images.get(id) {
        let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
        let kind = match ext.as_str() {
            "png" => SourceKind::Png,
            "svg" => SourceKind::Svg,
            _ => SourceKind::Other,
        };
        return AtlasSource {
            id: id.to_string(),
            path: image_path(pkg_dir, path, name),
            width: *w,
            height: *h,
            kind,
            trim: *trim,
            trim_override: None,
            duplicate_padding: *duplicate,
            publish_offset: true,
        };
    }
    // movieclip 帧：`<mcId>_<textureIndex>`，源纹理来自 .jta。
    let tex_index: usize = id.rsplit('_').next().unwrap().parse().expect("frame index");
    let texs =
        textures.get_or_insert_with(|| jta_textures(&std::fs::read(jta).expect("read .jta")));
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("jta");
    std::fs::create_dir_all(&dir).expect("tmp jta");
    let p = dir.join(format!("{id}.jpg"));
    std::fs::write(&p, &texs[tex_index]).expect("write jta tex");
    let (w, h) = if rotated {
        (rect[3] as i32, rect[2] as i32)
    } else {
        (rect[2] as i32, rect[3] as i32)
    };
    AtlasSource {
        id: id.to_string(),
        path: p,
        width: w,
        height: h,
        kind: SourceKind::Other,
        trim: false,
        trim_override: None,
        duplicate_padding: false,
        publish_offset: false,
    }
}

#[test]
fn builder_main_and_standalone_layout_match_official() {
    let Some(pkg_dir) = ASSET_DIRS
        .iter()
        .map(PathBuf::from)
        .find(|p| p.join("package.xml").is_file())
    else {
        eprintln!("SKIP: 找不到 Builder assets");
        return;
    };
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/il2cpp-atlas/ida/builder-sprites.json");
    let entries: Vec<serde_json::Value> =
        serde_json::from_str(&std::fs::read_to_string(&fixture).expect("fixture"))
            .expect("parse fixture");
    let xml = std::fs::read_to_string(pkg_dir.join("package.xml")).expect("package.xml");
    let doc = fgui_xml::parse(&xml).expect("parse package.xml");
    let mut images = std::collections::HashMap::new();
    let mut mc_path = None;
    for e in doc.root.elems().flat_map(|e| e.elems()) {
        if e.name == "image" {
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
        } else if e.name == "movieclip" {
            let name = e.attr("name").unwrap_or_default();
            let path = e.attr("path").unwrap_or_default();
            mc_path = Some(image_path(&pkg_dir, path, name));
        }
    }
    let jta = mc_path.expect("movieclip .jta");
    let mut textures = None;
    let main_entries: Vec<&serde_json::Value> =
        entries.iter().filter(|e| e["atlas"] == "atlas0").collect();
    let mut main_sources = Vec::new();
    for e in &main_entries {
        let id = e["sprite"].as_str().unwrap();
        let rect = e["rect"].as_array().unwrap();
        let rect: Vec<i64> = rect.iter().map(|x| x.as_i64().unwrap()).collect();
        let rotated = e["rotated"].as_bool().unwrap();
        let mut src = source_for(&pkg_dir, id, &images, &jta, &mut textures, &rect, rotated);
        // 布局回归先借官方 trim 结果，单独隔离 packer/顺序；真实 trim 另有测试。
        if let Some(off) = e["offset"].as_array() {
            let iw = if rotated { rect[3] } else { rect[2] } as i32;
            let ih = if rotated { rect[2] } else { rect[3] } as i32;
            src.trim = false;
            src.trim_override = Some(fgui_publish::atlas::TrimInfo {
                width: iw,
                height: ih,
                offset: [
                    off[0].as_i64().unwrap() as i32,
                    off[1].as_i64().unwrap() as i32,
                    off[2].as_i64().unwrap() as i32,
                    off[3].as_i64().unwrap() as i32,
                ],
            });
        }
        main_sources.push(src);
    }
    let main = build_layout(&main_sources, 1024, 512, &PackSettings::default()).expect("pack main");
    assert_eq!(main.sprites.len(), main_entries.len());
    for (got, want) in main.sprites.iter().zip(main_entries.iter()) {
        assert_eq!(got.sprite_id.as_deref(), want["sprite"].as_str());
        let r = want["rect"].as_array().unwrap();
        let wr = [
            r[0].as_i64().unwrap() as i32,
            r[1].as_i64().unwrap() as i32,
            r[2].as_i64().unwrap() as i32,
            r[3].as_i64().unwrap() as i32,
        ];
        assert_eq!(
            got.rect,
            wr,
            "sprite {} rect",
            got.sprite_id.as_deref().unwrap()
        );
        assert_eq!(
            got.rotated,
            want["rotated"].as_bool().unwrap(),
            "sprite {} rotated",
            got.sprite_id.as_deref().unwrap()
        );
        let off = want["offset"].as_array();
        if let Some(off) = off {
            let wo = [
                off[0].as_i64().unwrap() as i32,
                off[1].as_i64().unwrap() as i32,
                off[2].as_i64().unwrap() as i32,
                off[3].as_i64().unwrap() as i32,
            ];
            assert_eq!(
                got.offset,
                Some(wo),
                "sprite {} offset",
                got.sprite_id.as_deref().unwrap()
            );
        } else {
            assert_eq!(
                got.offset,
                None,
                "sprite {} offset",
                got.sprite_id.as_deref().unwrap()
            );
        }
    }
    assert_eq!((main.atlases[0].width, main.atlases[0].height), (1024, 512));

    // 独立纹理集：每个 atlas_<id> 一图一页。
    let standalone: Vec<&serde_json::Value> =
        entries.iter().filter(|e| e["atlas"] != "atlas0").collect();
    let mut standalone_specs = Vec::new();
    for e in &standalone {
        let id = e["sprite"].as_str().unwrap();
        let (_, _, w, h, _, _) = images.get(id).expect("standalone image");
        let got: AtlasLayout = standalone_layout(id, *w, *h);
        assert_eq!(got.atlases[0].id.as_deref(), e["atlas"].as_str());
        assert_eq!(got.sprites[0].rect, [0, 0, *w, *h]);
        assert_eq!(got.sprites[0].offset, None);
        standalone_specs.push((id.to_string(), *w, *h));
    }
    let full = build_layout_with_standalones(
        &main_sources,
        1024,
        512,
        &PackSettings::default(),
        &standalone_specs,
    )
    .expect("build full layout");
    assert_eq!(full.sprites.len(), entries.len());
    assert_eq!(full.atlases.len(), 7);
    for (got, want) in full.sprites.iter().zip(entries.iter()) {
        assert_eq!(got.sprite_id.as_deref(), want["sprite"].as_str());
    }
}
