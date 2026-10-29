use fgui_model::Project;
use std::path::PathBuf;

fn project() -> PathBuf {
    let root = std::env::temp_dir().join(format!(
        "fgui-model-ctrl-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let pkg = root.join("assets/Test");
    std::fs::create_dir_all(&pkg).unwrap();
    std::fs::write(
        pkg.join("package.xml"),
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<packageDescription id=\"testpkg\">\n  <resources>\n    <component id=\"c1\" name=\"Good.xml\" path=\"/\"/>\n    <component id=\"c2\" name=\"Bad.xml\" path=\"/\"/>\n    <component id=\"c3\" name=\"BadPage.xml\" path=\"/\"/>\n    <component id=\"c4\" name=\"Child.xml\" path=\"/\"/>\n    <component id=\"c5\" name=\"Parent.xml\" path=\"/\"/>\n  </resources>\n</packageDescription>\n",
    )
    .unwrap();
    std::fs::write(
        pkg.join("Good.xml"),
        "<component size=\"100,100\">\n  <controller name=\"state\" pages=\"0,a,1,b\"/>\n  <displayList>\n    <text id=\"n1\" xy=\"0,0\" size=\"10,10\" text=\"ok\">\n      <gearColor controller=\"state\" pages=\"0,1\" values=\"#ffffff|#000000\"/>\n    </text>\n    <list id=\"n2\" xy=\"0,20\" size=\"50,50\" selectionController=\"state\"/>\n  </displayList>\n</component>\n",
    )
    .unwrap();
    std::fs::write(
        pkg.join("BadPage.xml"),
        "<component size=\"100,100\">
  <controller name=\"state\" pages=\"0,a,1,b\"/>
  <displayList>
    <text id=\"n1\" xy=\"0,0\" size=\"10,10\" text=\"bad page\">
      <gearDisplay controller=\"state\" pages=\"2\"/>
    </text>
  </displayList>
</component>
",
    )
    .unwrap();
    std::fs::write(
        pkg.join("Child.xml"),
        "<component size=\"100,100\">
  <controller name=\"state\" pages=\"0,a,1,b\"/>
  <displayList/>
</component>
",
    )
    .unwrap();
    std::fs::write(
        pkg.join("Parent.xml"),
        "<component size=\"100,100\">
  <displayList>
    <component id=\"ok\" src=\"c4\" controller=\"state,1\"/>
    <component id=\"badname\" src=\"c4\" controller=\"missing,0\"/>
    <component id=\"badpage\" src=\"c4\" controller=\"state,2\"/>
  </displayList>
</component>
",
    )
    .unwrap();
    std::fs::write(
        pkg.join("Bad.xml"),
        "<component size=\"100,100\">\n  <displayList>\n    <text id=\"n1\" xy=\"0,0\" size=\"10,10\" text=\"bad\">\n      <gearDisplay controller=\"missing\" pages=\"0\"/>\n    </text>\n    <list id=\"n2\" xy=\"0,20\" size=\"50,50\" selectionController=\"nope\"/>\n  </displayList>\n</component>\n",
    )
    .unwrap();
    root
}

#[test]
fn validate_warns_unknown_controller_refs() {
    let issues = Project::open(&project()).unwrap().validate();
    let bad: Vec<_> = issues
        .iter()
        .filter(|i| i.component == "Bad.xml" && i.kind == "unknown_controller")
        .collect();
    assert_eq!(bad.len(), 2, "{issues:?}");
    assert!(bad.iter().all(|i| i.level == "warning"), "{bad:?}");
    assert!(
        !issues
            .iter()
            .any(|i| i.component == "Good.xml" && i.kind == "unknown_controller"),
        "{issues:?}"
    );
    let bad_page: Vec<_> = issues
        .iter()
        .filter(|i| i.component == "BadPage.xml" && i.kind == "invalid_controller_page")
        .collect();
    assert_eq!(bad_page.len(), 1, "{issues:?}");
    assert_eq!(bad_page[0].level, "warning");

    let parent: Vec<_> = issues
        .iter()
        .filter(|i| i.component == "Parent.xml")
        .collect();
    assert!(
        parent
            .iter()
            .any(|i| { i.kind == "unknown_controller" && i.element == "badname" }),
        "{parent:?}"
    );
    assert!(
        parent
            .iter()
            .any(|i| { i.kind == "invalid_controller_page" && i.element == "badpage" }),
        "{parent:?}"
    );
    assert!(
        !parent.iter().any(|i| i.element == "ok"),
        "合法实例不应报警：{parent:?}"
    );
}
