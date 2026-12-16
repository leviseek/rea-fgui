use fgui_model::Project;
use fgui_render::Renderer;
use std::fs;

#[test]
fn mini_spine_matches_official_testview() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("assets/Loader");
    fs::create_dir_all(&p).unwrap();
    fs::write(p.join("package.xml"), r#"<packageDescription id="hzobybbt"><resources>
    <misc id="mnisatl1" name="mini.atlas" path="/"/>
    <image id="mnisimg1" name="region.png" path="/"/>
    <spine id="mnisspn1" name="mini.json" path="/" width="16" height="16" require="mnisatl1,mnisimg1" anchor="8,8"/>
    <component id="minicmp1" name="MiniSpine.xml" path="/"/>
    </resources></packageDescription>"#).unwrap();
    fs::write(p.join("MiniSpine.xml"),r#"<component size="16,16"><displayList><loader3D id="n1" name="mini" xy="0,0" size="16,16" url="ui://hzobybbtmnisspn1" autoSize="true"/></displayList></component>"#).unwrap();
    fs::write(p.join("mini.json"),r#"{"bones":[{"name":"root"}],"slots":[{"name":"s","bone":"root","attachment":"region"}],"skins":[{"name":"default","attachments":{"s":{"region":{"type":"region","path":"region","width":16,"height":16}}}}],"animations":{}}"#).unwrap();
    fs::write(
        p.join("region.png"),
        include_bytes!("fixtures/mini-region.png"),
    )
    .unwrap();
    fs::write(p.join("mini.atlas"),"region.png\nsize: 16,16\nformat: RGBA8888\nfilter: Linear,Linear\nrepeat: none\nregion\n  bounds: 0,0,16,16\n").unwrap();
    let project = Project::open(dir.path()).unwrap();
    let mut renderer = Renderer::default();
    renderer.backdrop = Some([153; 3]);
    let rendered = renderer
        .render(&project, "Loader", "MiniSpine.xml")
        .unwrap();
    assert!(rendered.warnings.is_empty());
    let reference = image::load_from_memory(include_bytes!(
        "../../../refs/runtime-spine/ref/Loader__MiniSpine.png"
    ))
    .unwrap()
    .to_rgba8();
    assert_eq!(rendered.pixels.dimensions(), reference.dimensions());
    assert_eq!(
        rendered
            .pixels
            .pixels()
            .zip(reference.pixels())
            .filter(|(a, b)| a != b)
            .count(),
        0
    );
}

fn sample(kind: &str, data: &str, atlas: &str, options: &str, ms: u64) -> (Vec<u32>, Option<u64>) {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("assets/Test");
    fs::create_dir_all(&p).unwrap();
    fs::write(
        p.join("package.xml"),
        format!(
            r#"<packageDescription id="abcdefgh"><resources>
 <component id="doc" name="Probe.xml" path="/"/>
 <{kind} id="skel" name="rig.json" path="/" width="16" height="8" anchor="4,4" require="atlas,img"/>
 <misc id="atlas" name="data.atlas" path="/"/><image id="img" name="part.png" path="/"/>
 </resources></packageDescription>"#
        ),
    )
    .unwrap();
    fs::write(p.join("Probe.xml"),format!(r#"<component size="16,8"><displayList><loader3D id="s" xy="0,0" size="16,8" url="ui://abcdefghskel" animationName="move" {options}/></displayList></component>"#)).unwrap();
    fs::write(p.join("rig.json"), data).unwrap();
    fs::write(p.join("data.atlas"), atlas).unwrap();
    image::RgbaImage::from_pixel(2, 2, image::Rgba([255, 0, 0, 255]))
        .save(p.join("part.png"))
        .unwrap();
    let project = Project::open(dir.path()).unwrap();
    let pkg = &project.packages[0];
    let base = project.load_component(pkg, "doc").unwrap();
    let mut r = Renderer::default();
    let f = r
        .render_at(
            &project,
            pkg,
            &base,
            &Default::default(),
            &Default::default(),
            ms,
        )
        .unwrap();
    assert!(f.warnings.is_empty(), "{:?}", f.warnings);
    (
        (0..16)
            .filter(|x| f.pixels.get_pixel(*x, 4).0[0] == 255)
            .collect(),
        r.next_movieclip_ms(),
    )
}

#[test]
fn spine_skin_clock_loop_and_pause() {
    let data = r#"{"bones":[{"name":"root"},{"name":"child","parent":"root"}],"slots":[{"name":"s","bone":"child","attachment":"p"}],"skins":[{"name":"default","attachments":{"s":{"p":{"width":2,"height":2}}}},{"name":"alt","attachments":{"s":{"p":{"x":2,"width":2,"height":2}}}}],"animations":{"move":{"bones":{"root":{"translate":[{"x":0},{"time":1,"x":8}]}}}}}"#;
    let atlas = "part.png\nsize: 2,2\np\n  bounds: 0,0,2,2\n";
    let at = |opt, t| sample("spine", data, atlas, opt, t);
    assert_eq!(at(r#"playing="true" loop="true""#, 1500).0, [7, 8]);
    assert_eq!(
        at(r#"playing="false" skinName="alt" frame="0""#, 500),
        (vec![5, 6], None)
    );
    assert_eq!(
        at(r#"playing="true" loop="false""#, 1100),
        (vec![11, 12], None)
    );
    assert!(at(r#"playing="true""#, 500).1.is_some());
}
#[test]
fn dragon_frame_and_runtime() {
    let data = r#"{"frameRate":10,"armature":[{"bone":[{"name":"root"}],"slot":[{"name":"s","parent":"root"}],"skin":[{"slot":[{"name":"s","display":[{"name":"p"}]}]}],"animation":[{"name":"move","duration":10,"bone":[{"name":"root","translateFrame":[{"duration":5,"x":0},{"duration":5,"x":8}]}]}]}]}"#;
    let atlas = r#"{"SubTexture":[{"name":"p","x":0,"y":0,"width":2,"height":2}]}"#;
    assert_eq!(
        sample(
            "dragonbones",
            data,
            atlas,
            r#"playing="false" frame="5""#,
            0
        ),
        (vec![11, 12], None)
    );
    assert_eq!(
        sample(
            "dragonbones",
            data,
            atlas,
            r#"playing="true" loop="true""#,
            1500
        )
        .0,
        [11, 12]
    );
}
