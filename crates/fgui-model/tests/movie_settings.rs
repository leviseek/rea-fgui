use fgui_model::Project;
use std::fs;
#[test]
fn movie_settings_conflicts_and_branch_isolation() {
    let root = &std::env::temp_dir().join(format!("rea-model-settings-{}", std::process::id()));
    fs::create_dir(root).unwrap();
    let main = root.join("assets/P");
    let branch = root.join("assets_dev/P");
    fs::create_dir_all(&main).unwrap();
    fs::create_dir_all(&branch).unwrap();
    let file = main.join("package.xml");
    let other = branch.join("package_branch.xml");
    let xml = r#"<packageDescription id="abcdefgh"><resources><!--keep--><movieclip id="mc" name="clip.jta" path="/" exported="true"/><movieclip id="inherited" name="b.jta" path="/"/></resources></packageDescription>"#;
    fs::write(&file, xml).unwrap();
    fs::write(&other,r#"<branchDescription><resources><movieclip id="alt" name="clip.jta" path="/"/></resources></branchDescription>"#).unwrap();
    let project = Project::open(root).unwrap();
    let mut settings = project.movie_settings("P", "mc").unwrap();
    assert!(settings.smoothing);
    assert!(settings.atlas.is_empty());
    settings.smoothing = false;
    settings.atlas = "alone_npot".into();
    project.save_movie_settings(&settings).unwrap();
    let edited = fs::read_to_string(&file).unwrap();
    assert!(edited.contains("<!--keep-->"));
    assert!(edited.contains(r#"smoothing="false""#));
    assert!(project.save_movie_settings(&settings).is_err());
    let mut settings = project.movie_settings("P", "mc").unwrap();
    assert!(!settings.smoothing);
    assert_eq!(settings.atlas, "alone_npot");
    settings.smoothing = true;
    settings.atlas.clear();
    project.save_movie_settings(&settings).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), xml);
    let dev = Project::open_branch(root, Some("dev")).unwrap();
    let mut alt = dev.movie_settings("P", "mc").unwrap();
    alt.smoothing = false;
    dev.save_movie_settings(&alt).unwrap();
    assert!(fs::read_to_string(other)
        .unwrap()
        .contains(r#"smoothing="false""#));
    assert_eq!(fs::read_to_string(&file).unwrap(), xml);
    assert!(dev.movie_settings("P", "inherited").is_err());
    let mut invalid = project.movie_settings("P", "mc").unwrap();
    invalid.atlas = "../bad".into();
    assert!(project.save_movie_settings(&invalid).is_err());
    assert_eq!(fs::read_to_string(&file).unwrap(), xml);
    fs::remove_dir_all(root).unwrap();
}
