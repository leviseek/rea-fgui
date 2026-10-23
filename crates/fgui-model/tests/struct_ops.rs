use fgui_model::{Project, StructOp};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// 不写字面量换行，避免转义错误。
fn crlf(lines: &[&str]) -> String {
    let mut out = String::new();
    for (i, l) in lines.iter().enumerate() {
        if i > 0 {
            out.push(char::from(13));
            out.push(char::from(10));
        }
        out.push_str(l);
    }
    out
}

fn fixture(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("fgui-model-test-{name}"));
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
            r#"<component size="100,100">"#,
            "  <displayList>",
            r#"    <image id="n0_abcd" name="bg" xy="0,0" size="100,100" src="img1"/>"#,
            "  </displayList>",
            "</component>",
        ]),
    )
    .unwrap();
    std::fs::write(pkg.join("bg.png"), b"not-a-real-png").unwrap();
    root
}

fn ids(root: &Path) -> Vec<String> {
    let p = Project::open(root).unwrap();
    let pkg = p.package("P").unwrap();
    let c = p.load_component(pkg, "Main.xml").unwrap();
    c.display_elements().into_iter().map(|e| e.id).collect()
}

fn run(root: &Path, ops: Vec<StructOp>) -> fgui_model::StructReport {
    let p = Project::open(root).unwrap();
    p.apply_struct(&ops, false).unwrap()
}

fn op(verb: &str, element: &str) -> StructOp {
    StructOp {
        op: verb.into(),
        package: "P".into(),
        component: "Main.xml".into(),
        element: element.into(),
        ..Default::default()
    }
}

#[test]
fn add_clone_move_remove() {
    let root = fixture("crud");
    let mut attrs = BTreeMap::new();
    attrs.insert("text".to_string(), "hello".to_string());

    let add = StructOp {
        op: "add".into(),
        package: "P".into(),
        component: "Main.xml".into(),
        kind: Some("text".into()),
        name: Some("title".into()),
        attrs: Some(attrs),
        ..Default::default()
    };
    let r = run(&root, vec![add]);
    assert!(r.written && !r.rolled_back, "{r:?}");
    assert_eq!(r.created_ids.len(), 1);
    let new_id = r.created_ids[0].clone();
    assert_eq!(ids(&root), vec!["n0_abcd".to_string(), new_id.clone()]);

    // 缩进与行尾必须与文件原风格一致
    let text = std::fs::read_to_string(root.join("assets/P/Main.xml")).unwrap();
    assert!(text.contains("\r\n    <text id=\""), "缩进错误：{text}");
    assert!(!text.contains("\n\n"), "出现空行：{text}");

    // clone
    let clone = StructOp {
        op: "clone".into(),
        ..op("clone", "n0_abcd")
    };
    let r = run(&root, vec![clone]);
    assert!(r.written);
    let cloned = r.created_ids[0].clone();
    assert_eq!(ids(&root).len(), 3);

    // move 到最前
    let mv = StructOp {
        op: "move".into(),
        index: Some(0),
        ..op("move", &cloned)
    };
    let r = run(&root, vec![mv]);
    assert!(r.written);
    assert_eq!(ids(&root)[0], cloned);

    // remove
    let rm = op("remove", &cloned);
    let r = run(&root, vec![rm]);
    assert!(r.written);
    assert_eq!(ids(&root), vec!["n0_abcd".to_string(), new_id]);
}

#[test]
fn invalid_reference_rolls_back() {
    let root = fixture("rollback");
    let before = std::fs::read_to_string(root.join("assets/P/Main.xml")).unwrap();

    let mut attrs = BTreeMap::new();
    attrs.insert("src".to_string(), "nope".to_string());
    let bad = StructOp {
        op: "add".into(),
        kind: Some("image".into()),
        attrs: Some(attrs),
        ..op("add", "")
    };
    let r = run(&root, vec![bad]);
    assert!(r.rolled_back, "应回滚：{r:?}");
    assert!(!r.written);
    let after = std::fs::read_to_string(root.join("assets/P/Main.xml")).unwrap();
    assert_eq!(before, after, "回滚后文件必须完全一致");
}

#[test]
fn lock_is_exclusive() {
    let root = fixture("lock");
    let a = fgui_model::ProjectLock::acquire(&root).unwrap();
    let b = fgui_model::ProjectLock::acquire(&root);
    assert!(b.is_err(), "第二次加锁必须失败");
    drop(a);
    assert!(fgui_model::ProjectLock::acquire(&root).is_ok());
}
