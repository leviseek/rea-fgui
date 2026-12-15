use fgui_model::Project;
use fgui_render::Renderer;
use std::fs;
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
