use fgui_model::Project;
use std::path::{Path, PathBuf};

fn fixture(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("fgui-bundle-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let pkg = root.join("assets/P");
    std::fs::create_dir_all(&pkg).unwrap();
    std::fs::write(
        pkg.join("package.xml"),
        r#"<?xml version="1.0" encoding="utf-8"?>
<packageDescription id="abcdefgh">
  <resources>
    <component id="comp1" name="Main.xml" path="/"/>
    <image id="img1" name="bg.png" path="/"/>
  </resources>
</packageDescription>
"#,
    )
    .unwrap();
    std::fs::write(
        pkg.join("Main.xml"),
        r#"<?xml version="1.0" encoding="utf-8"?>
<component size="200,100">
  <displayList>
    <image id="n0" name="bg" src="img1" xy="0,0" size="200,100"/>
    <loader id="n1" name="icon" url="ui://abcdefghimg1"/>
  </displayList>
</component>
"#,
    )
    .unwrap();
    std::fs::write(pkg.join("bg.png"), b"not-a-real-png").unwrap();
    root
}

fn open(root: &Path) -> Project {
    Project::open(root).unwrap()
}

#[test]
fn export_import_new_package_roundtrip() {
    let root = fixture("new");
    let p = open(&root);
    let out = root.join("out/P.fairypackage");
    let exp = p.export_package_bundle("P", &out).unwrap();
    assert_eq!(exp.package, "P");
    assert!(out.is_file());
    let bytes = std::fs::read(&out).unwrap();
    let info = p.inspect_package_bundle(&bytes).unwrap();
    assert_eq!(info.resources.len(), 2);
    assert!(info.missing.is_empty());
    assert_eq!(info.files, 3);

    let p2 = open(&root);
    let rep = p2
        .import_package_bundle(&bytes, "new", Some("P2"), None, false)
        .unwrap();
    assert_eq!(rep.package, "P2");
    assert_ne!(rep.id, "abcdefgh", "同 id 的包导入新包时必须换 id");
    let dir = root.join("assets/P2");
    assert!(dir.join("package.xml").is_file());
    assert!(dir.join("Main.xml").is_file());
    assert!(dir.join("bg.png").is_file());
    let xml = std::fs::read_to_string(dir.join("Main.xml")).unwrap();
    assert!(xml.contains(&format!("ui://{}", rep.id)));
    assert!(!xml.contains("ui://abcdefgh"));
    let pkg = std::fs::read_to_string(dir.join("package.xml")).unwrap();
    assert!(pkg.contains(&format!("id=\"{}\"", rep.id)));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn import_into_existing_package_adds_resources() {
    let root = fixture("existing");
    let p = open(&root);
    let out = root.join("out/P.fairypackage");
    p.export_package_bundle("P", &out).unwrap();
    let bytes = std::fs::read(&out).unwrap();

    let rep = p
        .import_package_bundle(&bytes, "existing", Some("P"), Some("/sub/"), false)
        .unwrap();
    assert_eq!(rep.mode, "existing");
    assert_eq!(rep.resources, 2);
    assert!(root.join("assets/P/sub/Main.xml").is_file());
    assert!(root.join("assets/P/sub/bg.png").is_file());
    let pkg = std::fs::read_to_string(root.join("assets/P/package.xml")).unwrap();
    assert!(pkg.contains(r#"path="/sub/""#));
    assert!(pkg.contains(r#"name="Main.xml""#));
    // 导入到已有包会重新分配资源 id；组件里的 src 必须跟着改写。
    let sub_start = pkg.find(r#"path="/sub/""#).unwrap();
    let at = sub_start + pkg[sub_start..].find(r#"name="bg.png""#).unwrap();
    let before = &pkg[..at];
    let id_at = before.rfind(r#"id=""#).unwrap() + 4;
    let img_id = before[id_at..].split('"').next().unwrap();
    assert!(
        !img_id.is_empty() && img_id != "img1",
        "资源 id 没有重映射：{img_id}"
    );
    let imported_xml = std::fs::read_to_string(root.join("assets/P/sub/Main.xml")).unwrap();
    assert!(
        imported_xml.contains(&format!(r#"src="{img_id}""#)),
        "src 没有改写：{imported_xml}"
    );
    let p2 = open(&root);
    assert_eq!(p2.package("P").unwrap().info.resources.len(), 4);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn rejects_zip_slip() {
    let root = fixture("slip");
    let p = open(&root);
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let opt = zip::write::SimpleFileOptions::default();
    use std::io::Write;
    zip.start_file("../evil.xml", opt).unwrap();
    zip.write_all(b"<packageDescription id=\"x\"><resources/></packageDescription>")
        .unwrap();
    let bytes = zip.finish().unwrap().into_inner();
    let err = p.inspect_package_bundle(&bytes).unwrap_err().to_string();
    assert!(err.contains("非法"), "{err}");
    let _ = std::fs::remove_dir_all(&root);
}
