use fgui_model::{Command, Project, SetOp, StructOp};
use std::collections::BTreeMap;
use std::path::PathBuf;

fn fixture(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("fgui-empty-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let pkg = root.join("assets/P");
    std::fs::create_dir_all(&pkg).unwrap();
    std::fs::write(
        pkg.join("package.xml"),
        "<packageDescription id=\"abcdefgh\">\n  <resources>\n    <component id=\"c1\" name=\"Empty.xml\" path=\"/\"/>\n  </resources>\n</packageDescription>\n",
    )
    .unwrap();
    std::fs::write(
        pkg.join("Empty.xml"),
        "<component size=\"200,120\">\n  <displayList/>\n</component>\n",
    )
    .unwrap();
    root
}

#[test]
fn add_into_self_closing_display_list() {
    let root = fixture("add");
    let p = Project::open(&root).unwrap();
    let cmd = Command::Struct(StructOp {
        op: "add".into(),
        package: "P".into(),
        component: "Empty.xml".into(),
        kind: Some("text".into()),
        name: Some("text".into()),
        attrs: Some(BTreeMap::from([("text".to_string(), "Hi".to_string())])),
        ..Default::default()
    });
    let r = p.apply_commands(&[cmd], false).unwrap();
    assert!(r.written, "{r:?}");
    let text = std::fs::read_to_string(root.join("assets/P/Empty.xml")).unwrap();
    assert!(
        text.contains("<text"),
        "自闭合 displayList 没有展开：{text}"
    );
    assert!(text.contains("</displayList>"), "{text}");

    // 撤销后回到自闭合原样
    let u = p.undo_last().unwrap().unwrap();
    assert!(u.written, "{u:?}");
    assert_eq!(
        std::fs::read_to_string(root.join("assets/P/Empty.xml")).unwrap(),
        "<component size=\"200,120\">\n  <displayList/>\n</component>\n"
    );
}

#[test]
fn add_into_empty_display_list_with_set_first() {
    let root = fixture("set");
    let p = Project::open(&root).unwrap();
    let add = Command::Struct(StructOp {
        op: "add".into(),
        package: "P".into(),
        component: "Empty.xml".into(),
        kind: Some("text".into()),
        ..Default::default()
    });
    let r = p.apply_commands(&[add], false).unwrap();
    let id = r.changes[0].element.clone();
    let set = Command::Set(SetOp {
        package: "P".into(),
        component: "Empty.xml".into(),
        element: id,
        attrs: BTreeMap::from([("xy".to_string(), "5,6".to_string())]),
        remove: Vec::new(),
    });
    let r = p.apply_commands(&[set], false).unwrap();
    assert!(r.written, "{r:?}");
    assert!(std::fs::read_to_string(root.join("assets/P/Empty.xml"))
        .unwrap()
        .contains("xy=\"5,6\""));
}
