//! `publish-dump`：把一个 `*_fui.bytes` 的结构完整打印出来。
//!
//! 用途：
//! - 逆向/核对格式时看「每一块从第几字节开始、每一项多少字节、字符串表长什么样」；
//! - 与 `docs/publish-write.md` 的布局表逐条对照；
//! - `--raw` 打印组件子缓冲的十六进制，方便继续拆 GComponent 序列化。
//!
//! ```text
//! cargo run -p fgui-publish --bin publish-dump -- <pkg>_fui.bytes [选项]
//!   --json             以 JSON 输出（便于脚本消费）
//!   --strings N        额外打印字符串表前 N 条（默认全打）
//!   --raw N            打印前 N 个资源项的子缓冲十六进制（默认 0）
//!   --items-from M     资源项从第 M 条开始打印（默认 0）
//! ```

use fgui_publish::decode::{decode, Package, Scale};
use fgui_publish::type_name;

fn hex(data: &[u8], limit: usize) -> String {
    let mut s = String::new();
    for (i, b) in data.iter().take(limit).enumerate() {
        if i % 16 == 0 {
            if i > 0 {
                s.push('\n');
            }
            s.push_str(&format!("    {i:04x}  "));
        } else if i % 8 == 0 {
            s.push(' ');
        }
        s.push_str(&format!("{b:02x} "));
    }
    if data.len() > limit {
        s.push_str(&format!("\n    … 共 {} 字节", data.len()));
    }
    s
}

fn scale_label(s: &Scale) -> String {
    match s {
        Scale::None => "none".into(),
        Scale::Grid { rect, tile } => format!("9grid {rect:?} tile={tile}"),
        Scale::Tile => "tile".into(),
    }
}

fn opt(s: &Option<String>) -> &str {
    s.as_deref()
        .map(|v| if v.is_empty() { "\"\"" } else { v })
        .unwrap_or("null")
}

fn dump_text(
    pkg: &Package,
    bytes: &[u8],
    strings_limit: usize,
    raw: usize,
    items_from: usize,
    dump_marks: bool,
) {
    println!("== {}_fui.bytes ==", pkg.name);
    println!("文件大小   {} 字节", bytes.len());
    println!("magic      FGUI");
    println!("version    {}", pkg.version);
    println!("compressed {}", pkg.compressed);
    println!("id         {}", pkg.id);
    println!("name       {}", pkg.name);
    println!(
        "reserved   {} 字节（{:02x?}）",
        pkg.reserved.len(),
        pkg.reserved
    );
    println!(
        "索引表     segCount={} useShort={} 块偏移={:?}（相对索引表起点）",
        pkg.seg_count, pkg.use_short_offsets, pkg.block_offsets
    );
    let names = ["deps", "items", "sprites", "hitTest", "strings", "custom"];
    for (i, off) in pkg.block_offsets.iter().enumerate() {
        if *off != 0 {
            let label = names.get(i).copied().unwrap_or("?");
            println!("   block{i} {label:8} @ {}", off);
        }
    }

    println!("\n-- 依赖 {} 条 --", pkg.dependencies.len());
    for (i, d) in pkg.dependencies.iter().enumerate() {
        println!("  [{i}] {} -> {}", opt(&d.id), opt(&d.name));
    }
    if !pkg.branches.is_empty() {
        println!("  分支: {:?}", pkg.branches);
    }

    println!("\n-- 资源项 {} 条 --", pkg.items.len());
    for (i, it) in pkg.items.iter().enumerate() {
        if i < items_from {
            continue;
        }
        let mut extra = String::new();
        match it.type_id {
            0 => extra = scale_label(&it.scale),
            3 => extra = format!("extension={}", it.extension),
            1 => extra = format!("smoothing={}", it.smoothing),
            _ => {}
        }
        println!(
            "  [{i:3}] {:<10} id={:<9} name={:<28} path={:<12} file={:<12} exp={} {}x{} {}",
            type_name(it.type_id),
            opt(&it.id),
            opt(&it.name),
            opt(&it.path),
            opt(&it.file),
            it.exported as u8,
            it.width,
            it.height,
            extra
        );
        if it.branch.is_some() && it.branch.is_some() {
            println!("        branch={}", opt(&it.branch));
        }
        if !it.branches.is_empty() {
            println!("        branches={:?}", it.branches);
        }
        if !it.high_res.is_empty() {
            println!("        highRes={:?}", it.high_res);
        }
        if it.raw_data.is_empty() && matches!(it.type_id, 1 | 3 | 5) {
            println!("        raw=0");
        } else if matches!(it.type_id, 1 | 3 | 5) {
            println!("        raw={} 字节", it.raw_data.len());
            if i < raw {
                println!("{}", hex(&it.raw_data, 128));
            }
        }
    }

    println!("\n-- 图集切片 {} 条 --", pkg.sprites.len());
    for (i, sp) in pkg.sprites.iter().enumerate() {
        println!(
            "  [{i:3}] {:<10} @{:<10} rect=({},{},{},{}) rot={} offset={:?}",
            opt(&sp.sprite_id),
            opt(&sp.atlas_id),
            sp.rect[0],
            sp.rect[1],
            sp.rect[2],
            sp.rect[3],
            sp.rotated as u8,
            sp.offset
        );
    }

    println!("\n-- 字符串表 {} 条 --", pkg.strings.len());
    for (i, s) in pkg.strings.iter().take(strings_limit).enumerate() {
        println!("  [{i:3}] {s:?}");
    }
    if !pkg.custom_strings.is_empty() {
        println!("\n-- 自定义字符串 {} 条 --", pkg.custom_strings.len());
        for (i, s) in pkg.custom_strings.iter().enumerate() {
            println!("  [{i}] @{} {:?}", s.0, s.1);
        }
    }

    if let Some(h) = &pkg.hit_test_raw {
        println!("\n-- 像素命中块 {} 字节（原样保留）--", h.len());
    }

    // 结构自检：块是否首尾相接、字符串表是否写到 EOF
    println!("\n-- 自检 --");
    let mut present: Vec<(usize, usize)> = pkg
        .block_offsets
        .iter()
        .enumerate()
        .filter(|(_, o)| **o > 0)
        .map(|(i, o)| (i, *o as usize))
        .collect();
    present.sort_by_key(|(_, o)| *o);
    for w in 0..present.len() {
        let (i, s) = present[w];
        let e = if w + 1 < present.len() {
            present[w + 1].1
        } else {
            bytes.len()
        };
        println!("   block{i} [{s}, {e}) 长 {}", e - s);
    }
    let end_of_sprites = pkg
        .marks
        .iter()
        .filter(|m| m.label.starts_with("block2") || m.label.starts_with("sprites["))
        .map(|m| m.end)
        .max();
    if let Some(e) = end_of_sprites {
        println!("   切片块结束于 {e}");
    }
    println!(
        "   结构归因条目 {} 条（供 publish-diff 使用）",
        pkg.marks.len()
    );
    if dump_marks {
        for m in &pkg.marks {
            if m.label.starts_with("items[")
                || m.label.starts_with("sprites[")
                || m.label.starts_with("block")
            {
                println!(
                    "   mark {}[{}, {}) {}",
                    m.label,
                    m.start,
                    m.end,
                    m.end - m.start
                );
            }
        }
    }
}

fn dump_json(pkg: &Package) {
    let items: Vec<serde_json::Value> = pkg
        .items
        .iter()
        .enumerate()
        .map(|(i, it)| {
            serde_json::json!({
                "index": i,
                "type": it.type_id,
                "typeName": type_name(it.type_id),
                "id": it.id,
                "name": it.name,
                "path": it.path,
                "file": it.file,
                "exported": it.exported,
                "width": it.width,
                "height": it.height,
                "scale": match &it.scale {
                    Scale::None => serde_json::json!(null),
                    Scale::Grid { rect, tile } => serde_json::json!({"grid": rect, "tile": tile}),
                    Scale::Tile => serde_json::json!("tile"),
                },
                "extension": it.extension,
                "rawLen": it.raw_data.len(),
                "branches": it.branches,
                "highRes": it.high_res,
            })
        })
        .collect();
    let sprites: Vec<serde_json::Value> = pkg
        .sprites
        .iter()
        .enumerate()
        .map(|(i, sp)| {
            serde_json::json!({
                "index": i,
                "sprite": sp.sprite_id,
                "atlas": sp.atlas_id,
                "rect": sp.rect,
                "rotated": sp.rotated,
                "offset": sp.offset,
            })
        })
        .collect();
    let out = serde_json::json!({
        "version": pkg.version,
        "compressed": pkg.compressed,
        "id": pkg.id,
        "name": pkg.name,
        "blockOffsets": pkg.block_offsets,
        "dependencies": pkg.dependencies.iter().map(|d| serde_json::json!([d.id, d.name])).collect::<Vec<_>>(),
        "items": items,
        "sprites": sprites,
        "strings": pkg.strings,
    });
    println!("{}", serde_json::to_string_pretty(&out).unwrap());
}

fn main() {
    let mut path: Option<String> = None;
    let mut json = false;
    let mut strings_limit = usize::MAX;
    let mut raw = 0usize;
    let mut items_from = 0usize;
    let mut dump_marks = false;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--json" => json = true,
            "--marks" => dump_marks = true,
            "--strings" => {
                strings_limit = args
                    .next()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(usize::MAX)
            }
            "--raw" => raw = args.next().and_then(|v| v.parse().ok()).unwrap_or(0),
            "--items-from" => items_from = args.next().and_then(|v| v.parse().ok()).unwrap_or(0),
            "-h" | "--help" => {
                println!("usage: publish-dump <pkg>_fui.bytes [--json] [--strings N] [--raw N] [--items-from M]");
                return;
            }
            other if path.is_none() => path = Some(other.to_string()),
            other => panic!("unknown argument: {other}"),
        }
    }
    let Some(path) = path else {
        eprintln!(
            "usage: publish-dump <pkg>_fui.bytes [--json] [--strings N] [--raw N] [--items-from M]"
        );
        std::process::exit(2);
    };
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("读 {path} 失败：{e}"));
    let pkg = decode(&bytes).unwrap_or_else(|e| panic!("解析 {path} 失败：{e}"));
    if json {
        dump_json(&pkg);
    } else {
        dump_text(&pkg, &bytes, strings_limit, raw, items_from, dump_marks);
    }
}
