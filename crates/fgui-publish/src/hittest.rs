//! block3（像素命中）生成：组件根 `hitTest="<子图片>"` → 掩码图降采样位图。
//!
//! 格式来自官方 PublishHandler 的合成样本（Probe6/7/9/11..16）逐字节核对：
//!
//! ```text
//! u16 count
//! ×count {
//!   u32 dataLen
//!   data:
//!     u16 掩码图片在字符串表里的下标
//!     i16 offsetX = 0
//!     i16 offsetY = 0
//!     u32 pixelWidth = 掩码图宽 / 2
//!     u8  scale = 2
//!     u32 bitmapLen
//!     u8[bitmapLen] 位图（按行，LSB-first）
//! }
//! ```
//!
//! 采样规则（实测）：取源图 (2x+1, 2y+1) 的 alpha，`alpha > 10` 记为命中；
//! 组件尺寸/显示位置不影响数据；同一掩码被多个组件引用只写一条。
//! 阈值来源：alpha 10 不命中、11 命中（Probe15）；单像素与位序见 Probe12/13。

use crate::Error;
use fgui_model::ResourceInfo;
use std::collections::{HashMap, HashSet};
use std::path::Path;

fn stem(name: &str) -> &str {
    match name.rfind('.') {
        Some(i) if i > 0 => &name[..i],
        _ => name,
    }
}

fn res_path(pkg_dir: &Path, r: &ResourceInfo) -> std::path::PathBuf {
    pkg_dir.join(r.path.trim_start_matches('/')).join(&r.name)
}

fn find_elem<'a>(root: &'a fgui_xml::Element, key: &str) -> Option<&'a fgui_xml::Element> {
    let mut stack: Vec<&fgui_xml::Element> = root.elems().collect();
    while let Some(e) = stack.pop() {
        if e.attr("id") == Some(key) || e.attr("name") == Some(key) {
            return Some(e);
        }
        stack.extend(e.elems());
    }
    None
}

fn resolve_mask<'a>(
    resources: &'a [ResourceInfo],
    src: &str,
    pkg_id: &str,
) -> Option<&'a ResourceInfo> {
    let wanted = match src.strip_prefix("ui://") {
        Some(rest) if rest.len() >= 8 => {
            let (pid, item) = rest.split_at(8);
            if pid != pkg_id {
                return None;
            }
            item.chars()
                .take_while(|c| c.is_ascii_alphanumeric())
                .collect::<String>()
        }
        _ => src.to_string(),
    };
    resources.iter().find(|r| {
        r.kind == "image" && (r.id == wanted || r.name == wanted || stem(&r.name) == wanted)
    })
}

/// 生成掩码位图；返回 `None` 表示包内没有 hitTest 组件。
pub fn build_block(
    pkg_dir: &Path,
    resources: &[ResourceInfo],
    keep: &HashSet<String>,
    strings: &[String],
    pkg_id: &str,
) -> Result<Option<Vec<u8>>, Error> {
    let index_of: HashMap<&str, u16> = strings
        .iter()
        .enumerate()
        .map(|(i, s)| (s.as_str(), i as u16))
        .collect();
    let mut seen: HashSet<String> = HashSet::new();
    let mut entries: Vec<Vec<u8>> = Vec::new();
    for r in resources {
        if r.kind != "component" || !keep.contains(&r.id) {
            continue;
        }
        let text = std::fs::read_to_string(res_path(pkg_dir, r)).map_err(|e| {
            Error::Io(format!(
                "读 {} 失败：{e}",
                r.file.as_deref().unwrap_or(&r.name)
            ))
        })?;
        let doc =
            fgui_xml::parse(&text).map_err(|e| Error::Format(format!("{}: {e:?}", r.name)))?;
        let Some(hit) = doc.root.attr("hitTest").map(str::to_string) else {
            continue;
        };
        let Some(target) = find_elem(&doc.root, &hit) else {
            continue;
        };
        let Some(src) = target.attr("src") else {
            continue;
        };
        let Some(mask) = resolve_mask(resources, src, pkg_id) else {
            continue;
        };
        if !keep.contains(&mask.id) || !seen.insert(mask.id.clone()) {
            continue;
        }
        let Some(idx) = index_of.get(mask.id.as_str()).copied() else {
            return Err(Error::Format(format!(
                "命中掩码 {} 不在字符串表（发布集合？）",
                mask.id
            )));
        };
        let path = res_path(pkg_dir, mask);
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let img = if ext == "svg" {
            let w = mask.width.unwrap_or(0);
            let h = mask.height.unwrap_or(0);
            if w <= 0 || h <= 0 {
                return Err(Error::Format(format!(
                    "SVG 命中掩码 {} 缺少 package.xml 宽高",
                    path.display()
                )));
            }
            crate::atlas::render_svg_rgba(&path, w, h)?
        } else {
            image::open(&path)
                .map_err(|e| Error::Io(format!("读掩码图 {} 失败：{e}", path.display())))?
                .to_rgba8()
        };
        let (w, h) = img.dimensions();
        let pw = w / 2;
        let ph = h / 2;
        if pw == 0 || ph == 0 {
            return Err(Error::Format(format!(
                "命中掩码 {} 小于 2×2：{w}×{h}",
                mask.name
            )));
        }
        let bitmap_len = (pw * ph).div_ceil(8);
        let mut bits = vec![0u8; bitmap_len as usize];
        for sy in 0..ph {
            for sx in 0..pw {
                let px = img.get_pixel(2 * sx + 1, 2 * sy + 1);
                if px[3] > 10 {
                    let i = (sy * pw + sx) as usize;
                    bits[i / 8] |= 1 << (i % 8);
                }
            }
        }
        let mut data = Vec::with_capacity(15 + bits.len());
        data.extend(idx.to_be_bytes());
        data.extend(0i16.to_be_bytes());
        data.extend(0i16.to_be_bytes());
        data.extend(pw.to_be_bytes());
        data.push(2);
        data.extend(bitmap_len.to_be_bytes());
        data.extend_from_slice(&bits);
        entries.push(data);
    }
    if entries.is_empty() {
        return Ok(None);
    }
    let mut out = Vec::new();
    out.extend((entries.len() as u16).to_be_bytes());
    for data in entries {
        out.extend((data.len() as u32).to_be_bytes());
        out.extend(data);
    }
    Ok(Some(out))
}
#[cfg(test)]
mod tests {
    use super::*;

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    fn res(id: &str, name: &str, kind: &str) -> ResourceInfo {
        ResourceInfo {
            id: id.into(),
            name: name.into(),
            kind: kind.into(),
            path: "/".into(),
            exported: true,
            scale: None,
            scale9: None,
            width: None,
            height: None,
            require: Vec::new(),
            atlas_names: None,
            anchor: None,
            file: Some(name.into()),
            file_exists: true,
            branch_owned: false,
            branch_id: None,
            file_override: None,
        }
    }

    fn write_mask(root: &Path, name: &str, w: u32, h: u32, f: impl Fn(u32, u32) -> u8) {
        let mut img = image::RgbaImage::new(w, h);
        for y in 0..h {
            for x in 0..w {
                img.put_pixel(x, y, image::Rgba([255, 255, 255, f(x, y)]));
            }
        }
        img.save(root.join(name)).unwrap();
    }

    fn write_comp(root: &Path, name: &str, mask_src: &str, w: u32, h: u32) {
        std::fs::write(
            root.join(name),
            format!(
                "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<component size=\"{w},{h}\" hitTest=\"n0_mask\">\n  <displayList>\n    <image id=\"n0_mask\" name=\"mask\" xy=\"0,0\" size=\"{w},{h}\" src=\"{mask_src}\"/>\n  </displayList>\n</component>\n"
            ),
        )
        .unwrap();
    }

    /// 官方 Probe11：两张 16×16 掩码（全透明/左半不透明），两条 block3 记录共 56 字节。
    #[test]
    fn matches_official_two_masks() {
        let root = std::env::temp_dir().join(format!("fgui-hit-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        write_mask(&root, "maskA.png", 16, 16, |_, _| 255);
        write_mask(
            &root,
            "maskB.png",
            16,
            16,
            |x, _| if x < 8 { 255 } else { 0 },
        );
        write_comp(&root, "HitA.xml", "msk00011", 16, 16);
        write_comp(&root, "HitB.xml", "msk00012", 16, 16);
        let resources = vec![
            res("msk00011", "maskA.png", "image"),
            res("msk00012", "maskB.png", "image"),
            res("hit00011", "HitA.xml", "component"),
            res("hit00012", "HitB.xml", "component"),
        ];
        let strings: Vec<String> = [
            "msk00011", "maskA", "/", "msk00012", "maskB", "hit00011", "HitA", "n0_mask", "mask",
            "hit00012", "HitB",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        let keep: HashSet<String> = resources.iter().map(|r| r.id.clone()).collect();
        let block = build_block(&root, &resources, &keep, &strings, "probe011")
            .expect("build")
            .expect("hit test");
        let mut want = Vec::new();
        want.extend(2u16.to_be_bytes());
        for (id, bits) in [(0u16, [0xffu8; 8]), (3u16, [0x0fu8; 8])] {
            let mut data = Vec::new();
            data.extend(id.to_be_bytes());
            data.extend([0u8; 4]);
            data.extend(8u32.to_be_bytes());
            data.push(2);
            data.extend(8u32.to_be_bytes());
            data.extend(bits);
            want.extend((data.len() as u32).to_be_bytes());
            want.extend(data);
        }
        assert_eq!(hex(&block), hex(&want));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// 官方 Probe13：alpha 1/64/127/128/129/254/255 的采样结果（阈值 >10）。
    #[test]
    fn alpha_threshold_matches_official() {
        let root = std::env::temp_dir().join(format!("fgui-hit-alpha-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let vals = [
            (1u32, 1u32, 1u8),
            (3, 1, 64),
            (5, 1, 127),
            (7, 1, 128),
            (1, 3, 129),
            (3, 3, 254),
            (5, 3, 255),
            (7, 3, 0),
        ];
        write_mask(&root, "mask.png", 16, 16, |x, y| {
            vals.iter()
                .find(|(vx, vy, _)| *vx == x && *vy == y)
                .map(|(_, _, a)| *a)
                .unwrap_or(0)
        });
        write_comp(&root, "Hit.xml", "msk00031", 16, 16);
        let resources = vec![
            res("msk00031", "mask.png", "image"),
            res("hit00031", "Hit.xml", "component"),
        ];
        let strings: Vec<String> = ["msk00031", "mask", "/", "hit00031", "Hit", "n0_mask"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let keep: HashSet<String> = resources.iter().map(|r| r.id.clone()).collect();
        let block = build_block(&root, &resources, &keep, &strings, "probe013")
            .expect("build")
            .expect("hit test");
        let want = "0001000000170000000000000000000802000000080e07000000000000";
        assert_eq!(hex(&block), want);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// SVG 掩码：按 package.xml 宽高光栅化后采样，硬边矩形应与同形 PNG 位图一致。
    #[test]
    fn svg_mask_matches_equivalent_png() {
        let root = std::env::temp_dir().join(format!("fgui-hit-svg-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        write_mask(&root, "mask.png", 16, 16, |x, y| {
            if (2..8).contains(&x) && (2..8).contains(&y) {
                255
            } else {
                0
            }
        });
        std::fs::write(
            root.join("mask.svg"),
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"16\" height=\"16\">             <rect x=\"2\" y=\"2\" width=\"6\" height=\"6\" fill=\"#ffffff\"/></svg>
",
        )
        .unwrap();
        write_comp(&root, "Hit.xml", "msk00090", 16, 16);
        let strings: Vec<String> = ["msk00090", "mask", "/", "hit00090", "Hit", "n0_mask"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let build = |name: &str, w: Option<i32>| {
            let mut svg = res("msk00090", name, "image");
            svg.width = w;
            svg.height = w;
            let resources = vec![svg, res("hit00090", "Hit.xml", "component")];
            let keep: HashSet<String> = resources.iter().map(|r| r.id.clone()).collect();
            build_block(&root, &resources, &keep, &strings, "probe018")
        };
        let svg = build("mask.svg", Some(16))
            .expect("build svg")
            .expect("svg hit");
        let png = build("mask.png", None)
            .expect("build png")
            .expect("png hit");
        assert_eq!(hex(&svg), hex(&png));
        assert_eq!(
            hex(&svg),
            "000100000017000000000000000000080200000008000e0e0e00000000"
        );
        assert!(build("mask.svg", None).is_err(), "SVG 缺少声明宽高应报错");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn no_hit_test_means_no_block() {
        let root = std::env::temp_dir().join(format!("fgui-hit-none-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(
            root.join("Hit.xml"),
            "<component size=\"10,10\"><displayList/></component>",
        )
        .unwrap();
        let resources = vec![res("hit00001", "Hit.xml", "component")];
        let keep: HashSet<String> = resources.iter().map(|r| r.id.clone()).collect();
        assert!(build_block(&root, &resources, &keep, &[], "p")
            .unwrap()
            .is_none());
        let _ = std::fs::remove_dir_all(&root);
    }
}
