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
