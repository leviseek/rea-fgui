//! 官方 MaxRectsPacker 移植的回归：Basic 87/87。
//!
//! 输入是 `_sprites` 的官方发布顺序与 trimmed 尺寸；页 1024x512，
//! padding=2，method 2（BestAreaFit），prune 不移回索引。

use fgui_publish::atlas::{pack_page, AtlasInput, PackSettings};
use std::path::PathBuf;

#[test]
fn basic_pack_matches_official_87_of_87() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/il2cpp-atlas/ida/basic-sprites.json");
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("read {} failed: {e}", path.display()));
    let entries: Vec<serde_json::Value> = serde_json::from_str(&text).expect("parse fixture");

    let mut inputs = Vec::with_capacity(entries.len());
    for e in &entries {
        let rect = e["rect"].as_array().expect("rect");
        let w = rect[2].as_i64().expect("rect w") as i32;
        let h = rect[3].as_i64().expect("rect h") as i32;
        let rotated = e["rotated"].as_bool().expect("rotated");
        let (tw, th) = if rotated { (h, w) } else { (w, h) };
        inputs.push(AtlasInput {
            id: e["sprite"].as_str().unwrap_or("?").to_string(),
            width: tw,
            height: th,
            rotation_forbidden: false,
            duplicate_padding: true,
        });
    }

    let page = pack_page(&inputs, 1024, 512, &PackSettings::default()).expect("pack Basic");
    assert_eq!(page.placements.len(), 87, "should place every sprite");
    assert_eq!(page.placements.len(), entries.len());

    for (i, (p, e)) in page.placements.iter().zip(entries.iter()).enumerate() {
        let rect = e["rect"].as_array().expect("rect");
        let want = [
            rect[0].as_i64().expect("x") as i32,
            rect[1].as_i64().expect("y") as i32,
            rect[2].as_i64().expect("w") as i32,
            rect[3].as_i64().expect("h") as i32,
        ];
        let want_rotated = e["rotated"].as_bool().expect("rotated");
        assert_eq!(
            (p.rect, p.rotated),
            (want, want_rotated),
            "sprite {i} {} mismatch",
            p.id
        );
    }

    eprintln!(
        "Basic 87/87: page {}x{}, placements {}, free {}",
        page.width,
        page.height,
        page.placements.len(),
        page.free.len()
    );
}
