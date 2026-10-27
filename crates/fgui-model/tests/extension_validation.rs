use fgui_model::Project;
use std::path::PathBuf;

fn project(tag: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!(
        "fgui-model-{tag}-{}-{}",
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
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<packageDescription id=\"testpkg\">\n  <resources>\n    <component id=\"c1\" name=\"Dialog.xml\" path=\"/\"/>\n  </resources>\n</packageDescription>\n",
    )
    .unwrap();
    root
}

#[test]
fn validate_rejects_unknown_component_extension() {
    let root = project("ext");
    let file = root.join("assets/Test/Dialog.xml");

    std::fs::write(
        &file,
        "<component size=\"10,10\" extention=\"Dialog\"><displayList/></component>\n",
    )
    .unwrap();
    let issues = Project::open(&root).unwrap().validate();
    assert!(
        issues
            .iter()
            .any(|i| i.kind == "unknown_extension" && i.component == "Dialog.xml"),
        "{issues:?}"
    );

    std::fs::write(
        &file,
        "<component size=\"10,10\" extention=\"Button\"><displayList/></component>\n",
    )
    .unwrap();
    let issues = Project::open(&root).unwrap().validate();
    assert!(
        !issues.iter().any(|i| i.kind == "unknown_extension"),
        "已知扩展不应报错：{issues:?}"
    );
}
