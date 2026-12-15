use fgui_model::Project;
use std::path::PathBuf;

fn fixture() -> PathBuf {
    let root = std::env::temp_dir().join(format!("fgui-transitions-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let pkg = root.join("assets/P");
    std::fs::create_dir_all(&pkg).unwrap();
    std::fs::write(
        pkg.join("package.xml"),
        "<packageDescription id=\"abcdefgh\">\n  <resources>\n    <component id=\"c1\" name=\"Main.xml\" path=\"/\"/>\n  </resources>\n</packageDescription>\n",
    )
    .unwrap();
    std::fs::write(
        pkg.join("Main.xml"),
        r#"<component size="22,22">
  <displayList>
    <image id="n4" name="icon" xy="0,0" size="22,22" src="x"/>
  </displayList>
  <transition name="t0" options="2" autoPlayRepeat="-1" fps="12" frameRate="30">
    <item time="0" type="Rotation" target="n4" tween="true" startValue="0" endValue="360" duration="24" ease="Linear" repeat="-1"/>
  </transition>
  <transition name="t1" autoPlay="true"/>
</component>
"#,
    )
    .unwrap();
    root
}

#[test]
fn transition_json_carries_fps_and_item_attrs() {
    let root = fixture();
    let p = Project::open(&root).unwrap();
    let pkg = p.package("P").unwrap();
    let comp = p.load_component(pkg, "Main.xml").unwrap();
    let json = p.component_json_with_pages(pkg, &comp, &comp.controller_pages());

    let transitions = json["transitions"].as_array().unwrap();
    assert_eq!(transitions.len(), 2);

    let t0 = &transitions[0];
    assert_eq!(t0["name"], "t0");
    assert_eq!(t0["fps"], 30.0);
    assert_eq!(t0["autoPlay"], false);
    // autoPlayRepeat 的 -1 = 无限；autoPlayTimes 缺省回退到它。
    assert_eq!(t0["autoPlayRepeat"], -1);
    assert_eq!(t0["autoPlayTimes"], -1);
    let items = t0["items"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["type"], "Rotation");
    assert_eq!(items[0]["duration"], "24");
    assert_eq!(items[0]["repeat"], "-1");

    // 只写 autoPlay、没有次数字段 → 官方语义是播 1 次。
    let t1 = &transitions[1];
    assert_eq!(t1["autoPlay"], true);
    assert_eq!(t1["autoPlayTimes"], 1);
    // 没有 fps 的过渡按官方发布缺省 24 折算。
    assert_eq!(t1["fps"], 24.0);
}
