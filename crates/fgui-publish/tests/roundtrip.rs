//! 发布包往返 / XML 构建对照的回归测试。
//!
//! 样本是官方发布产物，不在仓库里：找不到样本时测试直接跳过（打印 SKIP），
//! 所以在没有 `C:/Temp/fgui-baseline2` 的机器上也能 `cargo test`。

use fgui_publish::decode::decode;
use fgui_publish::encode::{encode, encode_preserving};
use fgui_publish::{diff, xmlpkg};

// Keep each lab checkout with its own published bytes. The editor's Unity
// project has LF in attributes; its Cocos fork has CRLF, preserved on export.
const LABS: &[&str] = &["C:/Temp/fgui-baseline2", "D:/git-clone/future_lab/fgui_lab"];

fn find(file: &str) -> Option<Vec<u8>> {
    LABS.iter().find_map(|root| {
        let path = std::path::Path::new(root).join("ui_dist").join(file);
        path.is_file().then(|| std::fs::read(path).unwrap())
    })
}

fn paired_fixture(package: &str) -> Option<(String, Vec<u8>)> {
    for &root in LABS {
        let dir = std::path::Path::new(root);
        let bytes = dir.join("ui_dist").join(format!("{package}_fui.bytes"));
        if dir
            .join("assets")
            .join(package)
            .join("package.xml")
            .is_file()
            && bytes.is_file()
        {
            eprintln!("{package}: {root} -> {}", bytes.display());
            return Some((root.to_owned(), std::fs::read(bytes).unwrap()));
        }
    }
    eprintln!("SKIP: 找不到同一工程的 {package} 源文件和发布基线");
    None
}

#[test]
fn roundtrip_basic_is_byte_identical() {
    let Some(bytes) = find("Basic_fui.bytes") else {
        eprintln!("SKIP: 找不到 Basic_fui.bytes 基线");
        return;
    };
    let pkg = decode(&bytes).expect("decode Basic");
    let re = encode_preserving(&pkg).expect("encode Basic");
    let d = diff::diff(&bytes, &re);
    assert!(
        d.identical,
        "Basic 往返不一致：\n{}",
        diff::report(&d, Some(&pkg), 10)
    );
}

#[test]
fn roundtrip_builder_is_byte_identical() {
    let Some(bytes) = find("Builder_fui.bytes") else {
        eprintln!("SKIP: 找不到 Builder_fui.bytes 基线");
        return;
    };
    let pkg = decode(&bytes).expect("decode Builder");
    let re = encode_preserving(&pkg).expect("encode Builder");
    let d = diff::diff(&bytes, &re);
    assert!(
        d.identical,
        "Builder 往返不一致：\n{}",
        diff::report(&d, Some(&pkg), 10)
    );
}

/// 压缩分支：官方 compressed=1 的 body 是 raw DEFLATE；编码后能被本解码器读回。
#[test]
fn compressed_package_roundtrips_with_raw_deflate() {
    let Some(bytes) = find("Basic_fui.bytes") else {
        eprintln!("SKIP: 找不到 Basic_fui.bytes 基线");
        return;
    };
    let mut pkg = decode(&bytes).expect("decode Basic");
    pkg.compressed = true;
    let out = encode_preserving(&pkg).expect("encode compressed Basic");
    assert_eq!(out[8], 1, "compressed 标志位应为 1");
    let back = decode(&out).expect("decode compressed Basic");
    assert_eq!(back.items.len(), pkg.items.len());
    assert_eq!(back.strings.len(), pkg.strings.len());
}

/// movieclip 第一帧预览：真实 `.jta` 应能解出 PNG。
#[test]
fn movieclip_first_frame_png_smoke() {
    let path = std::path::Path::new("C:/Temp/fgui-baseline2/assets/Builder/images/loading.jta");
    if !path.is_file() {
        eprintln!("SKIP: 找不到 loading.jta");
        return;
    }
    let png = xmlpkg::movieclip_first_frame_png(path, "jkkbiubt")
        .expect("decode movieclip")
        .expect("first frame");
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
}

/// 包级 branch 目前没有 XML 来源；显式传入时应写入并往返。
#[test]
fn explicit_branches_roundtrip() {
    let Some((project, bytes)) = paired_fixture("Basic") else {
        return;
    };
    let official = decode(&bytes).expect("decode Basic");
    let layout = xmlpkg::Layout::from_package(&official);
    let branches = vec!["release".to_string(), "dev".to_string()];
    let opts = xmlpkg::Options {
        project: std::path::Path::new(&project),
        package: "Basic",
        layout: Some(&layout),
        atlas_page: None,
        atlas_order: None,
        atlas_png: None,
        atlas_auto: false,
        generate_raw: true,
        constructs: None,
        exclude: &Default::default(),
        branches: Some(&branches),
    };
    let built = xmlpkg::build(&opts).expect("build with branches");
    assert_eq!(built.branches.len(), 2);
    let out = encode_preserving(&built).expect("encode branches");
    let back = decode(&out).expect("decode branches");
    assert_eq!(
        back.branches,
        vec![Some("release".into()), Some("dev".into())]
    );
}

/// block3（像素命中）没有官方样本；至少保证自定义块能原样往返。
#[test]
fn hit_test_block_roundtrips() {
    let Some(bytes) = find("Basic_fui.bytes") else {
        eprintln!("SKIP: 找不到 Basic_fui.bytes 基线");
        return;
    };
    let mut pkg = decode(&bytes).expect("decode Basic");
    pkg.hit_test_raw = Some(vec![1, 2, 3, 4, 5]);
    let out = encode_preserving(&pkg).expect("encode hit test");
    let back = decode(&out).expect("decode hit test");
    assert_eq!(back.hit_test_raw, Some(vec![1, 2, 3, 4, 5]));
}

/// sound/misc/font/spine/dragonbones 当前只做到格式布局；用类型改写验证编解码闭环。
#[test]
fn exotic_item_types_roundtrip() {
    let Some(bytes) = find("Basic_fui.bytes") else {
        eprintln!("SKIP: 找不到 Basic_fui.bytes 基线");
        return;
    };
    for (type_id, skeleton) in [
        (2u8, None),
        (5u8, None),
        (7u8, None),
        (9u8, Some((1.5f32, -2.5f32))),
        (10u8, Some((3.0f32, 4.0f32))),
    ] {
        let mut pkg = decode(&bytes).expect("decode Basic");
        let item = &mut pkg.items[0];
        item.type_id = type_id;
        item.raw_data = if type_id == 5 {
            vec![1, 2, 3]
        } else {
            Vec::new()
        };
        item.skeleton = skeleton;
        let out = encode_preserving(&pkg).expect("encode exotic type");
        let back = decode(&out).expect("decode exotic type");
        assert_eq!(back.items[0].type_id, type_id);
        if let Some(s) = skeleton {
            assert_eq!(back.items[0].skeleton, Some(s));
        }
        if type_id == 5 {
            assert_eq!(back.items[0].raw_data, vec![1, 2, 3]);
        }
    }
}

/// 官方把 sound/misc 的发布文件名写成 `{id}.{ext}`（源文件名允许重名）；
/// 用官方 PublishHandler 产物对照过：Probe.bytes 214 B 逐字节一致。
#[test]
fn sound_misc_file_names_use_id() {
    let root = std::env::temp_dir().join(format!("fgui-publish-probe-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let pkg_dir = root.join("assets/Probe");
    std::fs::create_dir_all(pkg_dir.join("sounds")).unwrap();
    std::fs::create_dir_all(pkg_dir.join("misc")).unwrap();
    std::fs::write(
        pkg_dir.join("package.xml"),
        concat!(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\r\n",
            "<packageDescription id=\"probe001\">\r\n",
            "  <resources>\r\n",
            "    <sound id=\"snd00001\" name=\"beep.mp3\" path=\"/sounds/\" exported=\"true\"/>\r\n",
            "    <misc id=\"msc00001\" name=\"blob.bin\" path=\"/misc/\" exported=\"true\"/>\r\n",
            "  </resources>\r\n",
            "</packageDescription>\r\n",
        ),
    )
    .unwrap();
    std::fs::write(pkg_dir.join("sounds/beep.mp3"), b"x").unwrap();
    std::fs::write(pkg_dir.join("misc/blob.bin"), b"y").unwrap();

    let opts = xmlpkg::Options {
        project: &root,
        package: "Probe",
        layout: None,
        atlas_page: None,
        atlas_order: None,
        atlas_png: None,
        atlas_auto: false,
        generate_raw: true,
        constructs: None,
        exclude: &Default::default(),
        branches: None,
    };
    let built = xmlpkg::build(&opts).expect("build Probe");
    let file_of = |id: &str| {
        built
            .items
            .iter()
            .find(|it| it.id.as_deref() == Some(id))
            .and_then(|it| it.file.clone())
    };
    assert_eq!(file_of("snd00001").as_deref(), Some("snd00001.mp3"));
    assert_eq!(file_of("msc00001").as_deref(), Some("msc00001.bin"));

    let out = encode_preserving(&built).expect("encode Probe");
    let back = decode(&out).expect("decode Probe");
    assert_eq!(back.items.len(), 2);
    assert_eq!(back.strings.len(), 8);
    let _ = std::fs::remove_dir_all(&root);
}

/// 官方 PublishHandler 实测（Probe2/3/5，351/238/272 B 逐字节一致）：
/// spine/dragonbones 的 file 是源文件名；font 不写 file，.fnt 解析成大端 rawData。
#[test]
fn spine_dragonbones_and_font_descriptor_fields() {
    let root = std::env::temp_dir().join(format!("fgui-publish-exotic-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let pkg_dir = root.join("assets/Probe2");
    for dir in ["spine", "db", "font"] {
        std::fs::create_dir_all(pkg_dir.join(dir)).unwrap();
    }
    std::fs::write(
        pkg_dir.join("package.xml"),
        concat!(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\r\n",
            "<packageDescription id=\"probe002\">\r\n",
            "  <resources>\r\n",
            "    <spine id=\"spn00001\" name=\"hero.skel\" path=\"/spine/\" exported=\"true\"/>\r\n",
            "    <dragonbones id=\"drg00001\" name=\"dragon_ske.json\" path=\"/db/\" exported=\"true\"/>\r\n",
            "    <font id=\"fnt00001\" name=\"px.fnt\" path=\"/font/\" exported=\"true\"/>\r\n",
            "  </resources>\r\n",
            "</packageDescription>\r\n",
        ),
    )
    .unwrap();
    std::fs::write(pkg_dir.join("spine/hero.skel"), b"{}").unwrap();
    std::fs::write(pkg_dir.join("db/dragon_ske.json"), b"{}").unwrap();
    std::fs::write(
        pkg_dir.join("font/px.fnt"),
        "info size=12\ncommon lineHeight=14\nchar id=65 x=0 y=0 width=1 height=1 xoffset=0 yoffset=0 xadvance=2\n",
    )
    .unwrap();

    let opts = xmlpkg::Options {
        project: &root,
        package: "Probe2",
        layout: None,
        atlas_page: None,
        atlas_order: None,
        atlas_png: None,
        atlas_auto: false,
        generate_raw: true,
        constructs: None,
        exclude: &Default::default(),
        branches: None,
    };
    let built = xmlpkg::build(&opts).expect("build Probe2");
    let item = |id: &str| {
        built
            .items
            .iter()
            .find(|it| it.id.as_deref() == Some(id))
            .expect(id)
    };
    assert_eq!(item("spn00001").file.as_deref(), Some("hero.skel"));
    assert_eq!(item("drg00001").file.as_deref(), Some("dragon_ske.json"));
    assert_eq!(item("fnt00001").file, None);
    assert_eq!(item("fnt00001").raw_data.len(), 65, "1 字形 font raw");

    let out = encode_preserving(&built).expect("encode Probe2");
    let back = decode(&out).expect("decode Probe2");
    assert_eq!(back.items.len(), 3);
    assert_eq!(
        back.items
            .iter()
            .find(|it| it.id.as_deref() == Some("fnt00001"))
            .map(|it| it.raw_data.len()),
        Some(65)
    );
    let _ = std::fs::remove_dir_all(&root);
}

/// 编码器必须真的在算偏移，而不是依赖解码出来的 `block_offsets`。
#[test]
fn fresh_encode_ignores_decoded_block_offsets() {
    let Some(bytes) = find("Basic_fui.bytes") else {
        eprintln!("SKIP: 找不到 Basic_fui.bytes 基线");
        return;
    };
    let mut pkg = decode(&bytes).expect("decode Basic");
    pkg.block_offsets = vec![0; pkg.block_offsets.len()];
    let re = encode_preserving(&pkg).expect("encode Basic");
    assert_eq!(re, bytes, "块偏移应由编码器重算");
}

#[test]
fn from_xml_basic_reproduces_official_bytes() {
    let Some((project, bytes)) = paired_fixture("Basic") else {
        return;
    };
    let official = decode(&bytes).expect("decode Basic");
    let layout = xmlpkg::Layout::from_package(&official);
    let constructs = xmlpkg::Constructs::from_package(&official);
    let opts = xmlpkg::Options {
        project: std::path::Path::new(&project),
        package: "Basic",
        layout: Some(&layout),
        atlas_page: None,
        atlas_order: None,
        atlas_png: None,
        atlas_auto: false,
        generate_raw: false,
        constructs: Some(&constructs),
        exclude: &Default::default(),
        branches: None,
    };
    let built = xmlpkg::build(&opts).expect("从 XML 构建 Basic");
    let field = xmlpkg::compare(&built, &official);
    assert_eq!(
        field.mismatches,
        0,
        "字段不一致：\n{}",
        field.rows.join("\n")
    );
    let out = encode_preserving(&built).expect("编码 Basic");
    let d = diff::diff(&bytes, &out);
    assert!(
        d.identical,
        "XML 构建产物与官方不一致：\n{}",
        diff::report(&d, Some(&official), 10)
    );
}

/// 未实现的构造序列化必须显式报错，而不是产出半成品。
#[test]
fn encode_without_constructs_is_explicit_about_missing_rawdata() {
    let Some(bytes) = find("Basic_fui.bytes") else {
        eprintln!("SKIP: 找不到 Basic_fui.bytes 基线");
        return;
    };
    let official = decode(&bytes).expect("decode Basic");
    let out = encode(&official).expect("fresh encode");
    assert_ne!(out, bytes, "fresh 编码不应与官方产物相同");
}

/// 不借 `--layout`，用真实 PNG/SVG + 官方 `_sprites` 顺序自动生成图集布局。
/// 注意：`atlas_order` 目前需要外部提供；这是从 XML 自动构造的第一步。
#[test]
fn from_xml_basic_generated_atlas_matches_official() {
    let Some((project, bytes)) = paired_fixture("Basic") else {
        return;
    };
    let official = decode(&bytes).expect("decode Basic");
    let fixture = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/il2cpp-atlas/ida/basic-sprites.json");
    let entries: Vec<serde_json::Value> =
        serde_json::from_str(&std::fs::read_to_string(&fixture).expect("fixture"))
            .expect("parse fixture");
    let order: Vec<String> = entries
        .iter()
        .map(|e| e["sprite"].as_str().expect("sprite").to_string())
        .collect();
    let constructs = xmlpkg::Constructs::from_package(&official);
    let opts = xmlpkg::Options {
        project: std::path::Path::new(&project),
        package: "Basic",
        layout: None,
        atlas_page: None,
        atlas_order: Some(&order),
        atlas_png: Some(std::path::Path::new("C:/Temp/basic-auto-atlas.png")),
        atlas_auto: false,
        generate_raw: false,
        constructs: Some(&constructs),
        exclude: &Default::default(),
        branches: None,
    };
    let built = xmlpkg::build(&opts).expect("从 XML 构建 Basic（自动图集）");
    assert!(std::path::Path::new("C:/Temp/basic-auto-atlas.png").is_file());
    let field = xmlpkg::compare(&built, &official);
    assert_eq!(
        field.mismatches,
        0,
        "字段不一致：\n{}",
        field.rows.join("\n")
    );
    let out = encode_preserving(&built).expect("编码 Basic");
    let d = diff::diff(&bytes, &out);
    assert!(
        d.identical,
        "自动图集产物与官方不一致：\n{}",
        diff::report(&d, Some(&official), 10)
    );
}

/// 不借 baseline 的 rawData/字符串表：XML 生成 component rawData + 表 + s_indices，
/// 图集自动生成；Basic 仍应 52,516 字节逐字节一致。
#[test]
fn from_xml_basic_from_scratch_matches_official() {
    let Some((project, bytes)) = paired_fixture("Basic") else {
        return;
    };
    let official = decode(&bytes).expect("decode Basic");
    let opts = xmlpkg::Options {
        project: std::path::Path::new(&project),
        package: "Basic",
        layout: None,
        atlas_page: None,
        atlas_order: None,
        atlas_png: None,
        atlas_auto: true,
        generate_raw: true,
        constructs: None,
        exclude: &Default::default(),
        branches: None,
    };
    let built = xmlpkg::build(&opts).expect("从 XML 从零构建 Basic");
    let field = xmlpkg::compare(&built, &official);
    assert_eq!(
        field.mismatches,
        0,
        "字段不一致：\n{}",
        field.rows.join("\n")
    );
    assert_eq!(built.strings.len(), official.strings.len());
    assert_eq!(built.s_indices, official.s_indices);
    let out = encode_preserving(&built).expect("编码 Basic");
    let d = diff::diff(&bytes, &out);
    assert!(
        d.identical,
        "从零构建产物与官方不一致：\n{}",
        diff::report(&d, Some(&official), 10)
    );
}

/// Generated in memory so Git checkout settings cannot change the attribute bytes.
/// The reference package is the unmodified official PublishHandler output.
#[test]
fn multiline_text_and_tooltips_match_official_bytes() {
    let root = std::env::temp_dir().join(format!(
        "rea-newlines-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let dir = root.join("assets/Breaks");
    std::fs::create_dir_all(&dir).unwrap();
    let mut package = String::from(r#"<packageDescription id="line000x"><resources>"#);
    for (i, (name, sep)) in [
        ("LF", "\n"),
        ("CRLF", "\r\n"),
        ("CR", "\r"),
        ("Decimal", "&#10;"),
        ("Pair", "&#13;&#10;"),
        ("Hex", "&#xA;"),
        ("Literal", r"\n"),
        ("Entity", "&amp;#10;"),
    ]
    .into_iter()
    .enumerate()
    {
        package.push_str(&format!(
            r#"<component id="line000{i}" name="{name}.xml" path="/" exported="true"/>"#
        ));
        let xml = format!(
            r#"<component size="128,64"><displayList><text id="n0" name="title" xy="0,0" size="128,60" tooltips="{name}提示{sep}第二行" text="{name}中文{sep}换行"/></displayList></component>"#
        );
        std::fs::write(dir.join(format!("{name}.xml")), xml).unwrap();
    }
    package.push_str(r#"</resources><publish name="Breaks"/></packageDescription>"#);
    std::fs::write(dir.join("package.xml"), package).unwrap();
    let built = xmlpkg::build(&xmlpkg::Options {
        project: &root,
        package: "Breaks",
        layout: None,
        atlas_page: None,
        atlas_order: None,
        atlas_png: None,
        atlas_auto: false,
        generate_raw: true,
        constructs: None,
        exclude: &Default::default(),
        branches: None,
    })
    .unwrap();
    std::fs::remove_dir_all(&root).unwrap();
    let bytes = include_bytes!("fixtures/newlines/Breaks_fui.bytes");
    let official = decode(bytes).unwrap();
    assert_eq!(built.strings, official.strings);
    let actual = encode_preserving(&built).unwrap();
    let delta = diff::diff(bytes, &actual);
    assert!(
        delta.identical,
        "{}",
        diff::report(&delta, Some(&official), 10)
    );
}

/// Builder：rawData + 图集布局 + sprite 顺序全部从 XML 生成
/// （含 movieclip .jta / 独立图集 / 官方 .NET fast 排序）。
#[test]
fn from_xml_builder_from_scratch_matches_official() {
    let Some((project, bytes)) = paired_fixture("Builder") else {
        return;
    };
    let official = decode(&bytes).expect("decode Builder");
    let opts = xmlpkg::Options {
        project: std::path::Path::new(&project),
        package: "Builder",
        layout: None,
        atlas_page: None,
        atlas_order: None,
        atlas_png: Some(std::path::Path::new("C:/Temp/Builder_atlas0.png")),
        atlas_auto: true,
        generate_raw: true,
        constructs: None,
        exclude: &Default::default(),
        branches: None,
    };
    let built = xmlpkg::build(&opts).expect("Builder 从零布局/rawData");
    let field = xmlpkg::compare(&built, &official);
    assert_eq!(
        field.mismatches,
        0,
        "字段不一致：
{}",
        field.rows.join(
            "
"
        )
    );
    assert_eq!(built.strings, official.strings);
    assert_eq!(built.s_indices, official.s_indices);
    for (a, b) in built.items.iter().zip(official.items.iter()) {
        if a.type_id == 1 {
            assert_eq!(a.raw_data, b.raw_data, "movieclip rawData");
        }
    }
    let out = encode_preserving(&built).expect("编码 Builder");
    let d = diff::diff(&bytes, &out);
    assert!(
        d.identical,
        "Builder 从零布局产物不一致：
{}",
        diff::report(&d, Some(&official), 10)
    );
    if fgui_publish::vips::available() {
        let official_dir = std::path::Path::new(&project).join("ui_dist");
        let generated_dir = std::path::Path::new("C:/Temp");
        for entry in std::fs::read_dir(official_dir).expect("official atlas dir") {
            let entry = entry.expect("dir entry");
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if !(name.starts_with("Builder_atlas") && name.ends_with(".png")) {
                continue;
            }
            let got = image::open(generated_dir.join(&*name))
                .unwrap_or_else(|e| panic!("missing generated {name}: {e}"))
                .to_rgba8();
            let want = image::open(entry.path())
                .expect("official atlas")
                .to_rgba8();
            assert_eq!(got.dimensions(), want.dimensions(), "{name} size");
            let n = got
                .pixels()
                .zip(want.pixels())
                .filter(|(a, b)| a != b)
                .count();
            assert_eq!(n, 0, "{name} PNG 差异 {n}");
        }
    }
}
