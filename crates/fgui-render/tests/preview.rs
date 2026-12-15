use fgui_model::Project;
use fgui_render::Renderer;
use std::fs;

fn motion_preview_fixture() -> (tempfile::TempDir, Project) {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("assets/P");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("package.xml"),r#"<packageDescription id="abcdefgh"><resources><component id="a" name="Panel.xml" path="/"/></resources></packageDescription>"#).unwrap();
    fs::write(dir.join("Panel.xml"),r##"<component size="64,40"><displayList>
        <list id="empty" xy="0,0" size="64,20" touchable="false"/>
        <graph id="box" type="rect" xy="0,24" size="4,4" lineSize="0" fillColor="#ff0000"/>
    </displayList><transition name="slide"><item type="XY" target="box" time="0" tween="true" duration="4" startValue="-3,24" endValue="4,27" ease="Linear"/></transition></component>"##).unwrap();
    let project = Project::open(tmp.path()).unwrap();
    (tmp, project)
}

#[test]
fn motion_preview_snaps_fractional_xy_toward_zero() {
    let (_tmp, project) = motion_preview_fixture();
    let pkg = &project.packages[0];
    let base = project.load_component(pkg, "a").unwrap();
    let clips = fgui_render::Transition::read_linked(&project, pkg, &base);
    let mut renderer = Renderer::default();
    for (frame, x, y) in [
        (0.25, -2, 24),
        (2., 0, 25),
        (3.5, 3, 26),
        (4., 4, 27),
        (0.25, -2, 24),
    ] {
        let image = renderer
            .render_transition(&project, pkg, &base, &Default::default(), &clips[0], frame)
            .unwrap()
            .pixels;
        for py in 20..40 {
            for px in 0..10 {
                assert_eq!(
                    image[(px as u32, py as u32)].0[0] == 255,
                    (x..x + 4).contains(&px) && (y..y + 4).contains(&py),
                    "frame={frame} pixel={px},{py}"
                );
            }
        }
    }
}

#[test]
fn motion_preview_hides_design_list_marker_without_leaking_into_design() {
    let (_tmp, project) = motion_preview_fixture();
    let pkg = &project.packages[0];
    let base = project.load_component(pkg, "a").unwrap();
    let clips = fgui_render::Transition::read_linked(&project, pkg, &base);
    let mut renderer = Renderer::default();
    let marked = |frame: fgui_render::Frame| {
        frame
            .pixels
            .rows()
            .take(20)
            .flatten()
            .any(|p| p.0 != [32, 32, 32, 255])
    };
    let pages = Default::default();
    assert!(marked(
        renderer
            .render_component(&project, pkg, &base, &pages)
            .unwrap()
    ));
    assert!(!marked(
        renderer
            .render_transition(&project, pkg, &base, &pages, &clips[0], 0.)
            .unwrap()
    ));
    assert!(marked(
        renderer
            .render_component(&project, pkg, &base, &pages)
            .unwrap()
    ));
    renderer.enable_runtime_lists();
    assert!(!marked(
        renderer
            .render_motions(&project, pkg, &base, &pages, &Default::default())
            .unwrap()
    ));
}

#[test]
fn nested_motion_links_instance_clocks_and_stops() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("assets/P");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("package.xml"),r#"<packageDescription id="abcdefgh"><resources><component id="a" name="A.xml" path="/"/><component id="b" name="B.xml" path="/"/></resources></packageDescription>"#).unwrap();
    let parent = r#"<component size="24,10"><displayList><component id="active" src="b" xy="0,0"/><component id="idle" src="b" xy="0,5"/></displayList>
 <transition name="twice" frameRate="24"><item type="Transition" time="6" target="active" value="move,2"/></transition>
 <transition name="stop" frameRate="24"><item type="Transition" time="6" target="active" value="move,1"/><item type="Transition" time="18" target="active" value="move,0"/></transition>
 <transition name="loop" frameRate="24"><item type="Transition" time="6" target="active" value="move,-1"/></transition>
 <transition name="broken"><item type="Transition" time="3" target="active" value="absent,1"/></transition></component>"#;
    let child = r##"<component size="24,5"><displayList><graph id="dot" type="rect" xy="0,0" size="3,3" fillColor="#ff0000"/></displayList><transition name="move" frameRate="12"><item type="XY" target="dot" time="0" tween="true" duration="12" startValue="0,0" endValue="12,0" ease="Linear"/></transition></component>"##;
    fs::write(dir.join("A.xml"), parent).unwrap();
    fs::write(dir.join("B.xml"), child).unwrap();
    let project = Project::open(tmp.path()).unwrap();
    let pkg = &project.packages[0];
    let base = project.load_component(pkg, "a").unwrap();
    let clips = fgui_render::Transition::read_linked(&project, pkg, &base);
    assert_eq!(clips[0].skipped, 0);
    assert_eq!(clips[0].duration, 54.);
    assert!(!clips[0].looping);
    assert_eq!(clips[1].duration, 18.);
    assert!(!clips[1].looping);
    assert!(clips[2].looping);
    assert_eq!(clips[3].skipped, 1);
    let mut renderer = Renderer::default();
    for (idx, f, x) in [
        (0, 18., 6),
        (0, 30., 0),
        (0, 42., 6),
        (0, 54., 12),
        (0, 5., 0),
        (1, 90., 6),
        (2, 90., 6),
        (0, 18., 6),
    ] {
        let frame = renderer
            .render_transition(&project, pkg, &base, &Default::default(), &clips[idx], f)
            .unwrap();
        assert_eq!(
            frame.pixels[(x + 1, 1)].0,
            [255, 0, 0, 255],
            "clip {idx}, frame {f}"
        );
        assert_eq!(frame.pixels[(1, 6)].0, [255, 0, 0, 255]);
        if x > 0 {
            assert_eq!(frame.pixels[(1, 1)].0, [32, 32, 32, 255]);
        }
    }
    assert_eq!(fs::read_to_string(dir.join("A.xml")).unwrap(), parent);
    assert_eq!(fs::read_to_string(dir.join("B.xml")).unwrap(), child);
}
#[test]
fn nested_motion_cross_package_chain_and_cycle() {
    let tmp = tempfile::tempdir().unwrap();
    let assets = tmp.path().join("assets");
    for (dir, id, resources) in [
        (
            "P",
            "abcdefgh",
            r#"<component id="a" name="A.xml" path="/"/>"#,
        ),
        (
            "Q",
            "ijklmnop",
            r#"<component id="b" name="B.xml" path="/"/><component id="c" name="C.xml" path="/"/>"#,
        ),
    ] {
        fs::create_dir_all(assets.join(dir)).unwrap();
        fs::write(assets.join(dir).join("package.xml"),format!(r#"<packageDescription id="{id}"><resources>{resources}</resources></packageDescription>"#)).unwrap();
    }
    fs::write(assets.join("P/A.xml"),r#"<component size="20,6"><displayList><component id="inst" pkg="ijklmnop" src="b"/></displayList><transition name="parent" frameRate="24"><item type="Transition" time="4" target="inst" value="middle,1"/></transition></component>"#).unwrap();
    fs::write(assets.join("Q/B.xml"),r#"<component size="20,6"><displayList><component id="inst" src="c"/></displayList><transition name="middle" frameRate="12"><item type="Transition" time="3" target="inst" value="leaf,1"/></transition></component>"#).unwrap();
    fs::write(assets.join("Q/C.xml"),r##"<component size="20,6"><displayList><graph id="dot" type="rect" size="3,3" fillColor="#ff0000"/><component id="cycle" src="a" pkg="abcdefgh" visible="false"/></displayList><transition name="leaf" frameRate="6"><item type="Transition" time="0" target="cycle" value="parent,1"/><item type="XY" target="dot" time="0" tween="true" duration="6" startValue="0,0" endValue="12,0" ease="Linear"/></transition></component>"##).unwrap();
    let project = Project::open(tmp.path()).unwrap();
    let pkg = project.package_by_id("abcdefgh").unwrap();
    let base = project.load_component(pkg, "a").unwrap();
    let clip = fgui_render::Transition::read_linked(&project, pkg, &base).remove(0);
    assert_eq!(clip.skipped, 1);
    assert_eq!(clip.duration, 34.);
    assert!(!clip.looping);
    let mut renderer = Renderer::default();
    for (frame, x) in [(22., 6), (34., 12), (8., 0)] {
        let output = renderer
            .render_transition(&project, pkg, &base, &Default::default(), &clip, frame)
            .unwrap();
        assert_eq!(
            output.pixels[(x + 1, 1)].0,
            [255, 0, 0, 255],
            "frame {frame}"
        );
    }
}
#[test]
fn nested_sound_clock() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("assets/P");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("package.xml"),r#"<packageDescription id="abcdefgh"><resources><component id="a" name="A.xml" path="/"/><component id="b" name="B.xml" path="/"/></resources></packageDescription>"#).unwrap();
    fs::write(dir.join("A.xml"),r#"<component size="20,10"><displayList><component id="left" src="b"/><component id="right" src="b"/></displayList>
 <transition name="mix" frameRate="24"><item type="Transition" time="6" target="left" value="pulse,2"/><item type="Transition" time="8" target="right" value="pulse,2"/><item type="Transition" time="12" target="left" value="pulse,0"/><item type="Sound" time="4" value="ui://abcdefghroot,70"/></transition>
 <transition name="loop" frameRate="24"><item type="Transition" time="6" target="left" value="pulse,-1"/></transition></component>"#).unwrap();
    fs::write(dir.join("B.xml"),r#"<component size="10,10"><displayList><graph id="dot" size="2,2"/></displayList><transition name="pulse" frameRate="12"><item type="Sound" time="0" value="ui://abcdefghhit,45"/><item type="Sound" time="2" value="ui://abcdefghhit,30"/><item type="Visible" target="dot" time="4" value="true"/></transition></component>"#).unwrap();
    let project = Project::open(tmp.path()).unwrap();
    let pkg = &project.packages[0];
    let base = project.load_component(pkg, "a").unwrap();
    let clips = fgui_render::Transition::read_linked(&project, pkg, &base);
    let mix = &clips[0];
    assert!(mix.has_audio());
    let hits = |lo, hi| {
        mix.audio_events(lo, hi)
            .into_iter()
            .filter_map(|e| e.sound.map(|(_, vol)| (e.frame as i32, vol as i32)))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        mix.audio_events(11., 12.)
            .iter()
            .map(|e| e.sound.is_some())
            .collect::<Vec<_>>(),
        [false, true, true]
    );
    assert_eq!(
        hits(-1., 30.),
        [
            (4, 70),
            (6, 45),
            (8, 45),
            (10, 30),
            (12, 45),
            (12, 30),
            (16, 30),
            (16, 45),
            (20, 30)
        ]
    );
    assert_eq!(hits(10., 14.), [(12, 45), (12, 30)]);
    assert!(hits(15., 3.).is_empty());
    let stop = mix.audio_events(17., 18.);
    assert_eq!(stop.len(), 1);
    assert!(stop[0].sound.is_none());
    let starts = mix.audio_events(5., 8.);
    assert_eq!(stop[0].scope, starts[0].scope);
    assert_ne!(stop[0].scope, starts[1].scope);
    assert!(clips[1].has_audio());
    assert_eq!(
        clips[1]
            .audio_events(800005., 800010.)
            .iter()
            .filter(|e| e.sound.is_some())
            .count(),
        2
    );
}
#[test]
fn nested_clip_gear_and_recursion() {
    let tmp = tempfile::tempdir().unwrap();
    let base = tmp.path().join("assets/P");
    fs::create_dir_all(&base).unwrap();
    fs::write(base.join("package.xml"),r#"<packageDescription id="abcdefgh"><resources><component id="a" name="A.xml" path="/"/><component id="b" name="B.xml" path="/"/><image id="img" name="Red.png" path="/"/></resources></packageDescription>"#).unwrap();
    image::RgbaImage::from_pixel(4, 4, image::Rgba([255, 0, 0, 255]))
        .save(base.join("Red.png"))
        .unwrap();
    fs::write(base.join("A.xml"),r#"<component size="10,8"><displayList><component id="n1" src="b" xy="1,1"/><component id="n2" src="a"/></displayList></component>"#).unwrap();
    fs::write(base.join("B.xml"),r##"<component size="2,2" overflow="hidden"><controller name="state" pages="0,off,1,on" selected="0"/><displayList><image id="n3" src="img"/><graph id="n4" type="rect" size="2,2" fillColor="#00ff00"><gearDisplay controller="state" pages="1"/></graph></displayList></component>"##).unwrap();
    let project = Project::open(tmp.path()).unwrap();
    let mut r = Renderer::default();
    let frame = r.render(&project, "P", "a").unwrap();
    assert_eq!(frame.pixels.dimensions(), (10, 8));
    assert_eq!(frame.pixels[(1, 1)].0, [255, 0, 0, 255]);
    assert_eq!(frame.pixels[(3, 1)].0, [32, 32, 32, 255]);
    assert!(frame.warnings.contains("cycle"));
}
#[test]
fn design_pages_list_and_borders() {
    let tmp = tempfile::tempdir().unwrap();
    let base = tmp.path().join("assets/P");
    fs::create_dir_all(&base).unwrap();
    fs::write(base.join("package.xml"),r#"<packageDescription id="abcdefgh"><resources><component id="a" name="A.xml" path="/"/><component id="b" name="B.xml" path="/"/></resources></packageDescription>"#).unwrap();
    fs::write(base.join("A.xml"),r#"<component size="80,60"><displayList><list id="l" xy="2,3" size="70,50" overflow="scroll" margin="1,0,2,0" defaultItem="ui://abcdefghb"><item/><item controllers="mode,1"/></list></displayList></component>"#).unwrap();
    fs::write(base.join("B.xml"),r##"<component size="16,16"><controller name="mode" pages="0,off,1,on" selected="1"/><displayList><graph id="n" type="rect" size="16,16" fillColor="#00ff00"><gearDisplay controller="mode" pages="0"/></graph></displayList></component>"##).unwrap();
    let project = Project::open(tmp.path()).unwrap();
    let frame = Renderer::default().render(&project, "P", "a").unwrap();
    assert_eq!(frame.pixels[(4, 4)].0, [0, 0, 0, 255]);
    assert_eq!(frame.pixels[(5, 5)].0, [0, 255, 0, 255]);
    assert_eq!(frame.pixels[(5, 21)].0, [32, 32, 32, 255]);
    assert_eq!(frame.pixels[(64, 6)].0, [63, 63, 63, 255]);
    assert!(frame.warnings.is_empty());
}

#[test]
fn root_scroll_is_not_instance_chrome_and_svg_uses_resource_size() {
    let tmp = tempfile::tempdir().unwrap();
    let base = tmp.path().join("assets/P");
    fs::create_dir_all(&base).unwrap();
    fs::write(base.join("package.xml"),r#"<packageDescription id="abcdefgh"><resources><component id="a" name="A.xml" path="/"/><component id="b" name="B.xml" path="/"/><image id="s" name="icon.svg" width="8" height="8" path="/"/></resources></packageDescription>"#).unwrap();
    fs::write(base.join("icon.svg"),r##"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="40" viewBox="0 0 40 40"><rect width="40" height="40" fill="#ff0000"/></svg>"##).unwrap();
    fs::write(base.join("A.xml"),r#"<component size="64,32" overflow="scroll"><displayList><component src="b" id="n1" xy="0,0"/><image src="s" id="n2" xy="34,0"/></displayList></component>"#).unwrap();
    fs::write(
        base.join("B.xml"),
        r#"<component size="30,30" overflow="scroll"><displayList/></component>"#,
    )
    .unwrap();
    let project = Project::open(tmp.path()).unwrap();
    let frame = Renderer::default().render(&project, "P", "a").unwrap();
    assert_eq!(frame.pixels[(25, 5)].0, [63, 63, 63, 255]);
    assert_eq!(frame.pixels[(41, 7)].0, [255, 0, 0, 255]);
    assert_eq!(frame.pixels[(42, 7)].0, [32, 32, 32, 255]);
    assert_eq!(frame.pixels[(63, 20)].0, [32, 32, 32, 255]);
}
#[test]
fn item_height_and_mirrored_image() {
    let tmp = tempfile::tempdir().unwrap();
    let base = tmp.path().join("assets/P");
    fs::create_dir_all(&base).unwrap();
    fs::write(base.join("package.xml"),r#"<packageDescription id="abcdefgh"><resources><component id="a" name="A.xml" path="/"/><component id="b" name="B.xml" path="/"/><image id="im" name="im.png" path="/"/></resources></packageDescription>"#).unwrap();
    image::RgbaImage::from_fn(2, 1, |x, _| image::Rgba([255 * (x as u8), 0, 0, 255]))
        .save(base.join("im.png"))
        .unwrap();
    fs::write(base.join("A.xml"),r#"<component size="90,60"><displayList><image src="im" flip="hz"/><list xy="0,2" size="80,58" lineGap="2" defaultItem="ui://abcdefghb"><item controllers="state,1"/><item controllers="state,0"/></list></displayList></component>"#).unwrap();
    fs::write(base.join("B.xml"),r##"<component size="80,10"><controller name="state" pages="0,off,1,on" selected="0"/><displayList><graph id="holder" size="80,10"><gearSize controller="state" pages="1" values="80,20,1,1"/></graph><graph id="g" type="rect" lineSize="0" fillColor="#00ff00" size="10,3"/></displayList></component>"##).unwrap();
    let frame = Renderer::default()
        .render(&Project::open(tmp.path()).unwrap(), "P", "a")
        .unwrap();
    assert_eq!(frame.pixels[(0, 0)].0, [255, 0, 0, 255]);
    assert_eq!(frame.pixels[(1, 0)].0, [0, 0, 0, 255]);
    assert_eq!(frame.pixels[(1, 24)].0, [0, 255, 0, 255]);
    assert_eq!(frame.pixels[(1, 14)].0, [32, 32, 32, 255]);
}
#[test]
fn ubb_link_is_underlined_visible_text() {
    let tmp = tempfile::tempdir().unwrap();
    let base = tmp.path().join("assets/P");
    fs::create_dir_all(&base).unwrap();
    fs::write(base.join("package.xml"),r#"<packageDescription id="abcdefgh"><resources><component id="a" name="A.xml" path="/"/></resources></packageDescription>"#).unwrap();
    let project = Project::open(tmp.path()).unwrap();
    let mut renderer = Renderer::default();
    let mut draw = |attrs: &str| {
        fs::write(base.join("A.xml"),format!(r##"<component size="180,28"><displayList><richtext id="x" size="166,24" fontSize="16" color="#68baba" {attrs}/></displayList></component>"##)).unwrap();
        renderer.render(&project, "P", "a").unwrap().pixels
    };
    let expected = draw(r#"text="FairyGUI" underline="true""#);
    assert_ne!(expected, draw(r#"text="FairyGUI""#));
    assert_eq!(
        draw(r#"ubb="true" text="[url=xx]FairyGUI[/url]""#),
        expected
    );
}
fn fixture_frame(xml: &str, item: &str) -> fgui_render::Frame {
    let tmp = tempfile::tempdir().unwrap();
    let pkg = tmp.path().join("assets/P");
    fs::create_dir_all(&pkg).unwrap();
    fs::write(pkg.join("package.xml"),r#"<packageDescription id="abcdefgh"><resources><component id="a" name="A.xml" path="/"/><component id="b" name="B.xml" path="/"/></resources></packageDescription>"#).unwrap();
    fs::write(pkg.join("A.xml"), xml).unwrap();
    fs::write(pkg.join("B.xml"), item).unwrap();
    Renderer::default()
        .render(&Project::open(tmp.path()).unwrap(), "P", "a")
        .unwrap()
}
#[test]
fn colored_text_wraps_by_glyph_and_preserves_empty_lines() {
    let frame = fixture_frame(
        r##"<component size="40,100"><displayList><text id="n" size="16,100" fontSize="12" autoSize="none" ubb="true" text="[color=#ff0000]中文[/color]

[color=#00ff00]中[/color]"/></displayList></component>"##,
        "",
    );
    let ink = |start: u32, c: usize| {
        (start..start + 17).any(|y| (0..16).any(|x| frame.pixels[(x, y)].0[c] > 80))
    };
    assert!(ink(0, 0) && ink(17, 0));
    assert!(!ink(34, 0) && !ink(34, 1));
    assert!(ink(51, 1));
}
#[test]
fn tree_level_selects_leaf_and_offsets_item_children() {
    let f = fixture_frame(
        r#"<component size="130,70"><displayList><list size="130,70" treeView="true" indent="10" defaultItem="ui://abcdefghb"><item level="0"/><item level="1"/></list></displayList></component>"#,
        r##"<component size="130,26"><controller name="leaf" pages="0,no,1,yes"/><displayList><graph name="indent" size="16,1"/><graph id="icon" xy="22,3" size="5,5" type="rect" lineSize="0" fillColor="#ff0000"/><graph id="leaf" xy="30,16" size="5,5" type="rect" lineSize="0" fillColor="#00ff00"><gearDisplay controller="leaf" pages="1"/></graph></displayList></component>"##,
    );
    assert_eq!(f.pixels[(6, 3)].0, [255, 0, 0, 255]);
    assert_eq!(f.pixels[(16, 29)].0, [255, 0, 0, 255]);
    assert_eq!(f.pixels[(14, 16)].0, [32, 32, 32, 255]);
    assert_eq!(f.pixels[(24, 42)].0, [0, 255, 0, 255]);
}
#[test]
fn capsule_corner_has_flat_top_and_transparent_tips() {
    let frame = fixture_frame(
        r##"<component size="20,10"><displayList><graph type="rect" lineSize="0" corner="5" xy="1,0" size="18,10" fillColor="#505050"/></displayList></component>"##,
        "",
    );
    assert_eq!(frame.pixels[(1, 0)].0, [32, 32, 32, 255]);
    // 对照设计态参考图的顶边覆盖区间，同时检查两侧空白。
    let top: Vec<_> = (0..20)
        .filter(|&x| frame.pixels[(x, 0)].0 == [80, 80, 80, 255])
        .collect();
    assert_eq!(top, (5..=15).collect::<Vec<_>>());
    assert_eq!(frame.pixels[(1, 5)].0, [80, 80, 80, 255]);
}
#[test]
fn earlier_sibling_tracks_auto_width_of_later_component() {
    let f = fixture_frame(
        r##"<component size="120,30"><displayList><graph id="line" type="rect" size="10,2" lineSize="0" fillColor="#ff0000"><relation target="button" sidePair="width-width"/></graph><component id="button" src="b" size="10,20"><Button title="中文"/></component></displayList></component>"##,
        r#"<component size="10,20"><displayList><text id="label" name="title" xy="0,3" size="10,18" fontSize="12"/></displayList><relation target="label" sidePair="width-width"/></component>"#,
    );
    assert_eq!(f.pixels[(27, 0)].0, [255, 0, 0, 255]);
    assert_eq!(f.pixels[(28, 0)].0, [32, 32, 32, 255]);
}
#[test]
fn selection_controller_marks_only_first_item() {
    let f = fixture_frame(
        r#"<component size="100,60"><displayList><list size="100,60" defaultItem="ui://abcdefghb" selectionController="tab"><item/><item/></list></displayList></component>"#,
        r##"<component size="100,24"><controller name="choice" pages="0,up,7,down"/><displayList><graph type="rect" size="10,10" lineSize="0" fillColor="#00ff00" id="mark"><gearDisplay controller="choice" pages="7"/></graph></displayList></component>"##,
    );
    assert_eq!(f.pixels[(3, 2)].0, [0, 255, 0, 255]);
    assert_eq!(f.pixels[(3, 26)].0, [32, 32, 32, 255]);
}
#[test]
fn slider_instance_positions_grip_from_value_and_max() {
    let slider = r##"<component size="100,10" extention="Slider"><displayList><graph id="track" name="bar" size="100,2"><relation target="" sidePair="width-width"/></graph><graph id="handle" name="grip" type="rect" lineSize="0" xy="98,0" size="2,8" fillColor="#ff0000"><relation target="track" sidePair="right-right"/></graph></displayList></component>"##;
    let frame = fixture_frame(
        r#"<component size="100,24"><displayList><component id="base" src="b" xy="2,0" size="80,10"><Slider max="5"/></component><component id="half" src="b" xy="2,12" size="80,10"><Slider max="10" value="5"/></component></displayList></component>"#,
        slider,
    );
    assert_eq!(frame.pixels[(0, 1)].0, [255, 0, 0, 255]);
    assert_eq!(frame.pixels[(40, 13)].0, [255, 0, 0, 255]);
}
