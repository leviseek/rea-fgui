use fgui_publish::{
    branch::{discover, BranchContext, BranchMode},
    decode::decode,
    encode::encode,
    xmlpkg::{self, Options},
};
use std::fs;

#[test]
fn published_movie_settings_and_branch_pixels() {
    let root = &std::env::temp_dir().join(format!("rea-publish-settings-{}", std::process::id()));
    fs::create_dir(root).unwrap();
    let main = root.join("assets/P");
    let dev = root.join("assets_dev/P");
    fs::create_dir_all(&main).unwrap();
    fs::create_dir_all(&dev).unwrap();
    fs::write(main.join("package.xml"),r#"<packageDescription id="abcdefgh"><resources><movieclip id="mc" name="clip.jta" path="/" exported="true" smoothing="false" atlas="alone_npot"/><movieclip id="b" name="b.jta" path="/" exported="true" atlas="effects"/><movieclip id="c" name="c.jta" path="/" exported="true" atlas="effects"/></resources></packageDescription>"#).unwrap();
    fs::write(dev.join("package_branch.xml"),r#"<branchDescription><resources><movieclip id="alt" name="clip.jta" path="/" exported="true"/></resources></branchDescription>"#).unwrap();
    for (dir, name, color) in [
        (&main, "clip.jta", 45),
        (&dev, "clip.jta", 99),
        (&main, "b.jta", 22),
        (&main, "c.jta", 31),
    ] {
        let mut jta = b"\0\x05yytou\0\0\0f".to_vec();
        jta.extend([10, 0, 0, 0, 0, 0, 0, 0, 0, 9, 0, 7, 1, 0, 0, 0, 2]);
        for row in [[0i16, 0, 0, 9, 7, 0], [0, 0, 0, 9, 7, 0]] {
            jta.extend(row.into_iter().flat_map(i16::to_be_bytes));
        }
        let mut png = std::io::Cursor::new(Vec::new());
        image::RgbaImage::from_pixel(9, 7, image::Rgba([color, 0, 0, 255]))
            .write_to(&mut png, image::ImageFormat::Png)
            .unwrap();
        jta.extend([0, 1]);
        jta.extend((png.get_ref().len() as i32).to_be_bytes());
        jta.extend(png.into_inner());
        fs::write(dir.join(name), jta).unwrap();
    }
    let opts = Options {
        project: root,
        package: "P",
        layout: None,
        atlas_page: None,
        atlas_order: None,
        atlas_png: Some(&root.join("P_atlas0.png")),
        atlas_auto: true,
        generate_raw: true,
        constructs: None,
        exclude: &Default::default(),
        branches: None,
    };
    let plan = discover(root, "P").unwrap();
    for mode in [None, Some(BranchMode::Merged), Some(BranchMode::Separate)] {
        let pkg = match mode {
            None => xmlpkg::build(&opts),
            Some(mode) => xmlpkg::build_branch(
                &opts,
                &BranchContext {
                    mode,
                    plan: &plan,
                    active: Some("dev"),
                },
            ),
        }
        .unwrap();
        let pkg = decode(&encode(&pkg).unwrap()).unwrap();
        let merged = mode == Some(BranchMode::Merged);
        assert_eq!(pkg.item("mc").unwrap().smoothing, merged);
        assert!(pkg.item("b").unwrap().smoothing);
        let sprite = |id: &str| {
            pkg.sprites
                .iter()
                .find(|s| s.sprite_id.as_deref() == Some(id))
                .unwrap()
        };
        let pixel = |id: &str| {
            let s = sprite(id);
            let atlas = pkg.item(s.atlas_id.as_ref().unwrap()).unwrap();
            let img = image::open(root.join(format!("P_{}", atlas.file.as_ref().unwrap())))
                .unwrap()
                .to_rgba8();
            img.get_pixel(s.rect[0] as u32, s.rect[1] as u32)[0]
        };
        assert_eq!(sprite("b_0").atlas_id, sprite("c_0").atlas_id);
        assert_ne!(sprite("b_0").atlas_id, sprite("mc_0").atlas_id);
        assert_eq!(pixel("b_0"), 22);
        assert_eq!(pixel("mc_0"), if merged { 99 } else { 45 });
        if !merged {
            assert_eq!(sprite("mc_0").atlas_id.as_deref(), Some("atlas_mc_0"));
            assert_eq!(sprite("mc_0").rect, [0, 0, 9, 7]);
        }
        if mode == Some(BranchMode::Separate) {
            assert!(pkg.item("alt").unwrap().smoothing);
            assert_eq!(pixel("alt_0"), 99);
        }
    }
    fs::remove_dir_all(root).unwrap();
}
