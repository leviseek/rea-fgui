use fgui_model::{Command, Project, ProjectLock, SetOp, StructOp};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn crlf(lines: &[&str]) -> String {
    let mut out = String::new();
    for (i, l) in lines.iter().enumerate() {
        if i > 0 {
            out.push('\r');
            out.push('\n');
        }
        out.push_str(l);
    }
    out
}

fn fixture(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("fgui-commands-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let pkg = root.join("assets/P");
    std::fs::create_dir_all(&pkg).unwrap();
    std::fs::write(
        pkg.join("package.xml"),
        crlf(&[
            r#"<?xml version="1.0" encoding="utf-8"?>"#,
            r#"<packageDescription id="abcdefgh">"#,
            "  <resources>",
            r#"    <component id="comp1" name="Main.xml" path="/"/>"#,
            r#"    <image id="img1" name="bg.png" path="/"/>"#,
            "  </resources>",
            "</packageDescription>",
        ]),
    )
    .unwrap();
    std::fs::write(
        pkg.join("Main.xml"),
        crlf(&[
            r#"<?xml version="1.0" encoding="utf-8"?>"#,
            r#"<component size="200,100">"#,
            "  <displayList>",
            r#"    <image id="n0_abcd" name="bg" xy="0,0" size="200,100" src="img1"/>"#,
            r#"    <list id="n1_list" name="items" xy="0,0" size="100,50">"#,
            r#"      <item title="A"/>"#,
            r#"      <item title="B"/>"#,
            "    </list>",
            "  </displayList>",
            "</component>",
        ]),
    )
    .unwrap();
    std::fs::write(pkg.join("bg.png"), b"not-a-real-png").unwrap();
    root
}

fn open(root: &Path) -> Project {
    Project::open(root)
        .unwrap()
        .with_journal_dir(root.join(".journal"))
}

fn main_xml(root: &Path) -> String {
    std::fs::read_to_string(root.join("assets/P/Main.xml")).unwrap()
}

fn set_op(element: &str, attr: &str, value: &str) -> Command {
    let mut attrs = BTreeMap::new();
    attrs.insert(attr.to_string(), value.to_string());
    Command::Set(SetOp {
        package: "P".into(),
        component: "Main.xml".into(),
        element: element.into(),
        attrs,
        remove: Vec::new(),
    })
}

fn struct_op(verb: &str, element: &str) -> StructOp {
    StructOp {
        op: verb.into(),
        package: "P".into(),
        component: "Main.xml".into(),
        element: element.into(),
        ..Default::default()
    }
}

#[test]
fn set_undo_redo_restores_bytes() {
    let root = fixture("set");
    let before = main_xml(&root);
    let p = open(&root);

    let r = p
        .apply_commands(&[set_op("n0_abcd", "xy", "10,20")], false)
        .unwrap();
    assert!(r.written && !r.rolled_back, "{r:?}");
    assert!(r.journal_id.is_some());
    assert_eq!(r.inverse.len(), 1);
    let after = main_xml(&root);
    assert_ne!(before, after);
    assert!(after.contains(r#"xy="10,20""#));

    let undo = p.undo_last().unwrap().expect("有可撤销记录");
    assert!(undo.written, "{undo:?}");
    assert_eq!(main_xml(&root), before, "撤销没有回到原字节");

    let redo = p.undo_last().unwrap().expect("撤销本身也可撤销");
    assert!(redo.written, "{redo:?}");
    assert_eq!(main_xml(&root), after, "重做没有回到编辑后的字节");
}

#[test]
fn add_clone_move_undo() {
    let root = fixture("struct");
    let before = main_xml(&root);

    // add
    let add = StructOp {
        op: "add".into(),
        package: "P".into(),
        component: "Main.xml".into(),
        kind: Some("text".into()),
        name: Some("title".into()),
        ..Default::default()
    };
    let r = open(&root)
        .apply_commands(&[Command::Struct(add)], false)
        .unwrap();
    assert!(r.written, "{r:?}");
    let added = r.changes[0].element.clone();
    assert!(main_xml(&root).contains(&format!(r#"id="{added}""#)));

    let u = open(&root).undo_last().unwrap().unwrap();
    assert!(u.written, "{u:?}");
    assert_eq!(main_xml(&root), before, "add 的撤销没有回到原字节");

    // clone + move（两条命令）：undo_last 是 toggle —— 再调一次就是重做
    let clone = StructOp {
        op: "clone".into(),
        ..struct_op("clone", "n0_abcd")
    };
    let r = open(&root)
        .apply_commands(&[Command::Struct(clone)], false)
        .unwrap();
    let cloned = r.changes[0].element.clone();
    let after_clone = main_xml(&root);
    let moved = StructOp {
        index: Some(0),
        ..struct_op("move", &cloned)
    };
    open(&root)
        .apply_commands(&[Command::Struct(moved)], false)
        .unwrap();
    let after_move = main_xml(&root);
    assert!(after_move.find(&cloned).unwrap() < after_move.find("n0_abcd").unwrap());

    let u = open(&root).undo_last().unwrap().unwrap();
    assert!(u.written, "{u:?}");
    assert_eq!(main_xml(&root), after_clone, "move 没有撤销回克隆后的状态");

    let r = open(&root).undo_last().unwrap().unwrap();
    assert!(r.written, "{r:?}");
    assert_eq!(main_xml(&root), after_move, "toggle 第二次应重做 move");
}

#[test]
fn clone_undo_removes_copy() {
    let root = fixture("clone");
    let before = main_xml(&root);
    let clone = StructOp {
        op: "clone".into(),
        ..struct_op("clone", "n0_abcd")
    };
    let r = open(&root)
        .apply_commands(&[Command::Struct(clone)], false)
        .unwrap();
    assert!(r.written, "{r:?}");
    let u = open(&root).undo_last().unwrap().unwrap();
    assert!(u.written, "{u:?}");
    assert_eq!(main_xml(&root), before, "clone 的撤销没有删掉副本");
}

#[test]
fn remove_element_with_children_restores_exactly() {
    let root = fixture("remove");
    let before = main_xml(&root);
    let p = open(&root);

    // list 带两个 <item> 子节点：撤销必须连子节点一起原样放回
    let remove = struct_op("remove", "n1_list");
    let r = p.apply_commands(&[Command::Struct(remove)], false).unwrap();
    assert!(r.written, "{r:?}");
    assert!(!main_xml(&root).contains("<item"));

    let u = p.undo_last().unwrap().unwrap();
    assert!(u.written, "{u:?}");
    assert_eq!(main_xml(&root), before, "restore 没有还原子节点/缩进");
}

#[test]
fn failed_batch_rolls_back_earlier_commands() {
    let root = fixture("batch");
    let before = main_xml(&root);
    let p = open(&root);

    let add = StructOp {
        op: "add".into(),
        package: "P".into(),
        component: "Main.xml".into(),
        kind: Some("text".into()),
        ..Default::default()
    };
    let bad = set_op("missing-element", "xy", "1,2");
    let err = p
        .apply_commands(&[Command::Struct(add), bad], false)
        .unwrap_err();
    assert!(format!("{err}").contains("missing-element"), "{err}");
    assert_eq!(main_xml(&root), before, "批次失败后没有回滚已写入的命令");
}

#[test]
fn lock_blocks_second_writer() {
    let root = fixture("lock");
    let _held = ProjectLock::acquire(&root).unwrap();
    let err = ProjectLock::acquire(&root).unwrap_err();
    assert!(format!("{err}").contains("正被其他进程写入"), "{err}");
    drop(_held);
    assert!(ProjectLock::acquire(&root).is_ok(), "释放后应能重新拿到锁");
}

#[test]
fn undo_refuses_after_external_change() {
    let root = fixture("changed");
    let p = open(&root);
    p.apply_commands(&[set_op("n0_abcd", "xy", "1,1")], false)
        .unwrap();

    let path = root.join("assets/P/Main.xml");
    let mut text = std::fs::read_to_string(&path).unwrap();
    text = text.replace(r#"xy="1,1""#, r#"xy="2,2""#);
    std::fs::write(&path, text).unwrap();

    let err = p.undo_last().unwrap_err();
    assert!(format!("{err}").contains("又被改过"), "{err}");
}

#[test]
fn checked_commands_refuse_stale_expect() {
    let root = fixture("expect");
    let p = open(&root);
    let first = p
        .apply_commands(&[set_op("n0_abcd", "xy", "1,1")], false)
        .unwrap();
    assert!(first.files.contains_key("assets/P/Main.xml"), "{first:?}");

    // 外部改动后再撤销：expect 与当前文件不一致，必须拒绝，不能覆盖。
    let path = root.join("assets/P/Main.xml");
    let mut text = std::fs::read_to_string(&path).unwrap();
    text = text.replace(r#"xy="1,1""#, r#"xy="2,2""#);
    std::fs::write(&path, &text).unwrap();

    let err = p
        .apply_commands_checked(&first.inverse, false, Some(&first.files))
        .unwrap_err();
    assert!(format!("{err}").contains("拒绝覆盖"), "{err}");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
}

#[test]
fn checked_commands_accept_current_expect() {
    let root = fixture("expect-ok");
    let p = open(&root);
    let first = p
        .apply_commands(&[set_op("n0_abcd", "xy", "1,1")], false)
        .unwrap();
    let undo = p
        .apply_commands_checked(&first.inverse, false, Some(&first.files))
        .unwrap();
    assert!(undo.written, "{undo:?}");
    assert!(undo.files.contains_key("assets/P/Main.xml"), "{undo:?}");
}

#[test]
fn command_json_roundtrip() {
    let json = r#"{"type":"set","package":"P","component":"Main.xml","element":"n0","attrs":{"xy":"1,2"},"remove":[]}"#;
    let cmd: Command = serde_json::from_str(json).unwrap();
    match cmd {
        Command::Set(ref op) => assert_eq!(op.attrs.get("xy").unwrap(), "1,2"),
        _ => panic!("应解析为 set"),
    }
    let back = serde_json::to_string(&cmd).unwrap();
    assert!(back.contains("\"type\":\"set\""), "{back}");
}
