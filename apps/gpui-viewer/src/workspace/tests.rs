use super::*;
use std::fs;

fn fixture() -> (tempfile::TempDir, Workspace) {
    let dir = tempfile::tempdir().unwrap();
    let pkg = dir.path().join("assets/Basic");
    fs::create_dir_all(pkg.join("Panel")).unwrap();
    fs::write(pkg.join("package.xml"),r#"<packageDescription id="abcdefgh"><resources><component id="a1" name="A.xml" path="/Panel/"/><component id="b1" name="B.xml" path="/Panel/"/><image id="i1" name="Arrow.png" path="/"/></resources></packageDescription>"#).unwrap();
    for name in ["A", "B"] {
        fs::write(pkg.join(format!("Panel/{name}.xml")),r#"<component size="100,60"><displayList><text id="n1" name="label" xy="1,2" text="原文"/><graph name="anonymous"/></displayList></component>"#).unwrap();
    }
    let project = Project::open(dir.path())
        .unwrap()
        .with_journal_dir(dir.path().join("logs"));
    (dir, Workspace::new(project))
}
fn open(ws: &mut Workspace, id: &str) {
    let i = ws.entries.iter().position(|e| e.id == id).unwrap();
    ws.open(i).unwrap();
}
fn value(ws: &Workspace) -> &str {
    &ws.doc().unwrap().elements[0].attrs["text"]
}
#[test]
fn canvas_tracks_topmost_visible_instance_and_saves_one_drag() {
    let (dir, mut ws) = fixture();
    let path = dir.path().join("assets/Basic/Panel/A.xml");
    let xml = r##"<component size="100,60"><displayList><graph id="bg" xy="0,0" size="100,60" type="rect"/><component id="front" xy="10,5" src="b1"/><graph id="hidden" visible="false" xy="10,5" size="30,20" type="rect"/></displayList></component>"##;
    fs::write(&path, xml).unwrap();
    open(&mut ws, "a1");
    let mut renderer = fgui_render::Renderer::default();
    let frame = renderer.render(&ws.project, "Basic", "a1").unwrap();
    assert_eq!(frame.hits.hit_test(10., 5.), Some(1));
    assert_eq!(frame.hits.hit_test(9., 5.), Some(0));
    assert_eq!(frame.hits.hit_test(100., 5.), None);
    let drag = ws.begin_move(1).unwrap();
    assert_eq!(ws.doc().unwrap().node, 1);
    assert!(!ws.finish_move(&drag, [0, 0]).unwrap());
    assert!(ws.doc().unwrap().undo.is_empty());
    assert!(ws.finish_move(&drag, [-12, 7]).unwrap());
    assert_eq!(ws.doc().unwrap().undo.len(), 1);
    assert!(fs::read_to_string(&path).unwrap().contains("xy=\"-2,12\""));
    assert!(ws.finish_move(&drag, [5, 2]).is_err());
    ws.history(false).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), xml);
    ws.history(true).unwrap();
    assert_eq!(ws.doc().unwrap().elements[1].attrs["xy"], "-2,12");
    let drag = ws.begin_move(1).unwrap();
    open(&mut ws, "b1");
    assert!(ws.finish_move(&drag, [5, 2]).is_err());
    open(&mut ws, "a1");
    fs::write(&path, xml).unwrap();
    assert!(ws.finish_move(&drag, [5, 2]).is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), xml);
}
#[test]
fn canvas_selects_after_nested_metadata_and_blocks_unsafe_moves() {
    let (dir, mut ws) = fixture();
    let path = dir.path().join("assets/Basic/Panel/A.xml");
    let xml = r#"<component size="100,60"><displayList><graph id="first" xy="1,1" size="8,8"><relation target="" sidePair="width-width"/></graph><graph id="locked" xy="3,4" locked="true"/><graph id="controlled" xy="4,5"><gearXY controller="p"/></graph><graph id="last" xy="2.5,3.5" size="12,10"/></displayList></component>"#;
    fs::write(&path, xml).unwrap();
    open(&mut ws, "a1");
    assert!(ws.begin_move(1).is_err());
    assert_eq!(ws.doc().unwrap().node, 2);
    assert!(ws.begin_move(2).is_err());
    assert_eq!(ws.doc().unwrap().node, 3);
    let drag = ws.begin_move(3).unwrap();
    let doc = ws.doc().unwrap();
    let selected = doc.node;
    assert_eq!(doc.elements[selected].id, "last");
    assert!(ws.finish_move(&drag, [100000, 0]).is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), xml);
    assert!(ws.finish_move(&drag, [-1, 2]).unwrap());
    assert_eq!(ws.doc().unwrap().elements[selected].attrs["xy"], "1.5,5.5");
}
#[test]
fn independent_history_and_redo_invalidation() {
    let (dir, mut ws) = fixture();
    open(&mut ws, "a1");
    let path = dir.path().join("assets/Basic/Panel/A.xml");
    let original = fs::read(&path).unwrap();
    ws.save("text", "修改 & 1").unwrap();
    ws.save("text", "修改 2").unwrap();
    open(&mut ws, "b1");
    ws.save("text", "B").unwrap();
    open(&mut ws, "a1");
    assert_eq!(ws.tabs.len(), 2);
    ws.history(false).unwrap();
    assert_eq!(value(&ws), "修改 & 1");
    ws.history(false).unwrap();
    assert_eq!(fs::read(&path).unwrap(), original);
    ws.history(true).unwrap();
    assert_eq!(value(&ws), "修改 & 1");
    ws.save("text", "新值").unwrap();
    assert!(ws.history(true).is_err());
    open(&mut ws, "b1");
    assert_eq!(value(&ws), "B");
    ws.history(false).unwrap();
    assert_eq!(value(&ws), "原文");
}
#[test]
fn outside_changes_fail_closed_and_keep_undo() {
    let (dir, mut ws) = fixture();
    open(&mut ws, "a1");
    ws.save("text", "本地").unwrap();
    let path = dir.path().join("assets/Basic/Panel/A.xml");
    let data = fs::read_to_string(&path).unwrap();
    let changed = data.replace("本地", "外部");
    fs::write(&path, &changed).unwrap();
    assert!(ws.save("text", "覆盖").is_err());
    assert!(ws.history(false).is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), changed);
    fs::write(&path, data).unwrap();
    ws.history(false).unwrap();
    assert_eq!(value(&ws), "原文");
}
#[test]
fn search_includes_folders_and_non_components() {
    let (_dir, mut ws) = fixture();
    ws.filter("ARROW");
    assert_eq!(ws.rows.len(), 2);
    ws.filter("panel/a");
    assert_eq!(ws.rows.len(), 3);
    ws.filter("nothing");
    assert!(ws.rows.is_empty());
    ws.filter("");
    ws.toggle("Basic");
    assert_eq!(ws.rows.len(), 1);
}
#[test]
fn prevent_ambiguous_and_invalid_edits() {
    let (_dir, mut ws) = fixture();
    open(&mut ws, "a1");
    assert!(ws.save("id", "bad").is_err());
    assert!(ws.save("xy", "broken").is_err());
    ws.tabs[0].node = 1;
    assert!(ws.save("name", "bad").is_err());
    assert!(ws.tabs[0].undo.is_empty());
}
