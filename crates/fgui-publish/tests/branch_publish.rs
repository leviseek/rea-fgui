use fgui_publish::branch::BranchMode;
use fgui_publish::publish::{self, Request};
use std::path::{Path, PathBuf};

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/branch")
}

fn publish_at(root: PathBuf, mode: BranchMode, active: Option<&str>) -> Result<Vec<u8>, String> {
    let out = std::env::temp_dir().join(format!(
        "rea-branch-{}-{}.bytes",
        mode.as_str(),
        std::process::id()
    ));
    let req = Request {
        project: &root,
        package: "Branch",
        baseline: None,
        from_scratch: true,
        out: &out,
        atlas_png: None,
        branches: None,
        branch_mode: Some(mode),
        branch: active,
        id_map: None,
        rotated_wh: false,
    };
    let result = publish::from_xml(&req).map_err(|e| e.to_string());
    let bytes = std::fs::read(&out).ok();
    let _ = std::fs::remove_file(&out);
    result?;
    bytes.ok_or_else(|| "发布没有写出文件".into())
}

fn publish_fixture(mode: BranchMode, active: Option<&str>) -> Result<Vec<u8>, String> {
    publish_at(fixture().join("project"), mode, active)
}

#[test]
fn two_branch_separate_matches_official_bytes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/branch2");
    let got = publish_at(root.clone(), BranchMode::Separate, None)
        .unwrap_or_else(|e| panic!("两分支 separate 发布失败：{e}"));
    // branch2 fixture 直接以工程根为目录（没有 project/ 层）。
    let want = std::fs::read(root.join("golden/separate.bytes")).expect("golden");
    assert_eq!(got.len(), want.len(), "两分支 separate 字节数");
    assert_eq!(got, want, "两分支 separate 应与官方发布逐字节一致");
}

#[test]
fn branch_modes_match_official_bytes() {
    let root = fixture();
    for (name, mode, active) in [
        ("merged", BranchMode::Merged, Some("dev")),
        ("separate", BranchMode::Separate, None),
    ] {
        let got = publish_fixture(mode, active).unwrap_or_else(|e| panic!("{name} 发布失败：{e}"));
        let want =
            std::fs::read(root.join("golden").join(format!("{name}.bytes"))).expect("golden");
        assert_eq!(got.len(), want.len(), "{name} 字节数");
        assert_eq!(got, want, "{name} 应与官方发布逐字节一致");
    }
}

#[test]
fn merged_requires_active_branch() {
    let err = publish_fixture(BranchMode::Merged, None).expect_err("merged 缺活跃分支应失败");
    assert!(err.contains("活跃分支"), "错误信息不对：{err}");
}
