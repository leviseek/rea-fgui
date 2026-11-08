use fgui_model::{Command, ListItemOp, Project};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn fixture(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("fgui-list-items-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let pkg = root.join("assets/P");
    std::fs::create_dir_all(&pkg).unwrap();
    std::fs::write(
        pkg.join("package.xml"),
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<packageDescription id=\"abcdefgh\">\n  <resources>\n    <component id=\"comp1\" name=\"Main.xml\" path=\"/\"/>\n  </resources>\n</packageDescription>\n",
    )
    .unwrap();
    std::fs::write(
        pkg.join("Main.xml"),
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<component size=\"200,100\">\n  <displayList>\n    <list id=\"n1_list\" name=\"items\" xy=\"0,0\" size=\"100,50\">\n      <item title=\"A\"/>\n      <item title=\"B\" level=\"1\"/>\n    </list>\n    <list id=\"n2_list\" name=\"empty\" xy=\"0,60\" size=\"100,40\" treeView=\"true\"/>\n  </displayList>\n</component>\n",
    )
    .unwrap();
    root
}

fn open(root: &Path) -> Project {
    Project::open(root)
        .unwrap()
        .with_journal_dir(root.join(".journal"))
}

fn xml(root: &Path) -> String {
    std::fs::read_to_string(root.join("assets/P/Main.xml")).unwrap()
}

fn op(verb: &str, index: Option<usize>) -> ListItemOp {
    ListItemOp {
        op: verb.into(),
        package: "P".into(),
        component: "Main.xml".into(),
        element: "n1_list".into(),
        index,
        ..Default::default()
    }
}

#[test]
fn insert_set_move_remove_undo_restores_bytes() {
    let root = fixture("ops");
    let before = xml(&root);
    let p = open(&root);

    let mut insert = op("insert", Some(1));
    insert.attrs.insert("title".to_string(), "X".to_string());
    let mut set = op("set", Some(0));
    set.attrs.insert("title".to_string(), "A2".to_string());
    let mut move_op = op("move", Some(2));
    move_op.to = Some(0);
    let remove = op("remove", Some(0));

    let report = p
        .apply_commands(
            &[
                Command::ListItem(insert),
                Command::ListItem(set),
                Command::ListItem(move_op),
                Command::ListItem(remove),
            ],
            false,
        )
        .unwrap();
    assert!(report.written && !report.rolled_back, "{report:?}");
    let after = xml(&root);
    assert!(!after.contains(r#"title="B""#), "{after}");
    assert!(after.contains(r#"title="A2""#), "{after}");
    assert!(after.contains(r#"title="X""#), "{after}");
    assert!(
        after.find(r#"title="A2""#).unwrap() < after.find(r#"title="X""#).unwrap(),
        "move 后顺序不对：{after}"
    );

    let undo = p.undo_last().unwrap().expect("有可撤销记录");
    assert!(undo.written, "{undo:?}");
    assert_eq!(xml(&root), before, "撤销没有回到原字节");
}

#[test]
fn insert_into_self_closing_list_and_undo() {
    let root = fixture("empty");
    let before = xml(&root);
    let p = open(&root);
    let mut insert = op("insert", None);
    insert.element = "n2_list".into();
    insert.attrs = BTreeMap::from([("title".to_string(), "root".to_string())]);
    let report = p
        .apply_commands(&[Command::ListItem(insert)], false)
        .unwrap();
    assert!(report.written, "{report:?}");
    let after = xml(&root);
    assert!(after.contains("<item title=\"root\"/>"), "{after}");
    assert!(after.contains("</list>"), "自闭合 list 没有展开：{after}");

    let undo = p.undo_last().unwrap().expect("有可撤销记录");
    assert!(undo.written, "{undo:?}");
    assert_eq!(xml(&root), before, "撤销没有恢复自闭合 list");
}

#[test]
fn set_can_remove_item_attrs() {
    let root = fixture("remove-attr");
    let p = open(&root);
    let mut set = op("set", Some(1));
    set.remove.push("level".to_string());
    let report = p.apply_commands(&[Command::ListItem(set)], false).unwrap();
    assert!(report.written, "{report:?}");
    let after = xml(&root);
    assert!(!after.contains("level="), "{after}");
}
