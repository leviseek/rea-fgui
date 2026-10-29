use fgui_model::Project;
use std::collections::BTreeMap;
use std::path::PathBuf;

fn fixture() -> PathBuf {
    let root = std::env::temp_dir().join(format!("fgui-pages-{}", std::process::id()));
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
        r#"<component size="100,100">
  <controller name="state" pages="0,a,1,b" selected="0"/>
  <displayList>
    <text id="n0_a" name="a" xy="0,0" size="50,20" text="A">
      <gearDisplay controller="state" pages="0"/>
    </text>
    <text id="n1_b" name="b" xy="0,20" size="50,20" text="B">
      <gearDisplay controller="state" pages="1"/>
    </text>
  </displayList>
</component>
"#,
    )
    .unwrap();
    root
}

#[test]
fn gear_visibility_follows_requested_page() {
    let root = fixture();
    let p = Project::open(&root).unwrap();
    let pkg = p.package("P").unwrap();
    let comp = p.load_component(pkg, "Main.xml").unwrap();

    // 缺省 = XML selected="0"
    assert_eq!(
        comp.gear_hidden(),
        ["n1_b".to_string()].into_iter().collect()
    );

    let mut pages = BTreeMap::new();
    pages.insert("state".to_string(), "1".to_string());
    assert_eq!(
        comp.gear_hidden_with(&pages),
        ["n0_a".to_string()].into_iter().collect()
    );

    let json = p.component_json_with_pages(pkg, &comp, &pages);
    assert_eq!(json["pages"]["state"], "1");
    let hidden: Vec<&str> = json["elements"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["depth"] == 1)
        .map(|e| {
            if e["gear_hidden"].as_bool().unwrap() {
                "hidden"
            } else {
                "shown"
            }
        })
        .collect();
    assert_eq!(hidden, vec!["hidden", "shown"]);

    // 不传 page 的旧接口保持 XML selected 语义
    let json = p.component_json(pkg, &comp);
    assert_eq!(json["pages"]["state"], "0");
    let hidden: Vec<&str> = json["elements"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["depth"] == 1)
        .map(|e| {
            if e["gear_hidden"].as_bool().unwrap() {
                "hidden"
            } else {
                "shown"
            }
        })
        .collect();
    assert_eq!(hidden, vec!["shown", "hidden"]);
}
