use super::*;
use std::fs;

const P0_PANEL: &str = r#"<component size="200,100">
  <controller name="mode" pages="0,One,1,Two" selected="0"/>
  <displayList>
    <graph id="n1" name="badge" xy="20,35" size="10,10" type="rect">
      <gearXY controller="mode" positionsInPercent="true" pages="0,1" values="20,35,0.25,0.3|40,45,0.5,0.75"/>
    </graph>
    <graph id="n2" name="tilted" xy="10,12" size="16,12" rotation="30" type="rect"/>
    <graph id="n3" name="leaf" xy="42,21" size="15,10" type="rect" group="n4"/>
    <group id="n4" name="inner" xy="42,21" size="15,10" group="n6"/>
    <graph id="n5" name="sibling" xy="70,20" size="10,10" type="rect" group="n6"/>
    <group id="n6" name="outer" xy="42,20" size="38,11"/>
  </displayList>
</component>"#;

fn p0_panel(xml: &str) -> (tempfile::TempDir, Workspace) {
    let (dir, ws) = fixture();
    let mut ws = Workspace::editor(ws.project);
    fs::write(dir.path().join("assets/Basic/Panel/A.xml"), xml).unwrap();
    open(&mut ws, "a1");
    (dir, ws)
}

#[test]
fn mixed_lock_commands_preserve_selection_and_clipboard() {
    let (_dir, mut ws) = p0_panel(
        r##"<component size="200,120"><displayList>
<graph id="base" name="base" xy="10,10" size="70,60" type="rect" fillColor="#ffffff"/>
<graph id="cover" name="cover" xy="40,20" size="70,60" type="rect" fillColor="#ff0000"/>
<graph id="other" name="other" xy="150,70" size="20,20" type="rect" fillColor="#ffffff"/>
</displayList></component>"##,
    );
    let path = ws.doc().unwrap().path.clone();
    let before = fs::read(&path).unwrap();
    ws.toggle_layer(1, "locked").unwrap();
    ws.select_only(2);
    ws.copy_selection().unwrap();
    ws.select_only(0);
    ws.toggle_selection(1);
    let draft = ws.project.draft_text(&path).unwrap().to_string();
    let undo = ws.doc().unwrap().undo.len();
    for key in ["copy", "cut", "delete"] {
        let rejected = match key {
            "copy" => ws.copy_selection().is_err(),
            "cut" => ws.cut_selection().is_err(),
            _ => ws.remove_selected().is_err(),
        };
        assert!(rejected, "{key}");
        let doc = ws.doc().unwrap();
        assert_eq!(doc.selection(), [0, 1]);
        assert_eq!(doc.undo.len(), undo);
        assert_eq!(ws.project.draft_text(&path).unwrap(), draft);
        assert_eq!(fs::read(&path).unwrap(), before);
        assert!(ws.has_clipboard());
        println!("mixed\t{key}\trejected\tselection=0,1\tunchanged");
    }
    ws.paste().unwrap();
    let doc = ws.doc().unwrap();
    assert_eq!(doc.elements.len(), 4);
    let copy = doc.row(doc.selection()[0]).unwrap();
    assert_eq!(doc.elements[copy].attrs["size"], "20,20");
    ws.history(false).unwrap();
    assert_eq!(ws.doc().unwrap().elements.len(), 3);
    assert!(locked(&ws.doc().unwrap().elements[1]));
    assert_eq!(fs::read(path).unwrap(), before);
    println!("mixed\tpaste-undo\tprior=other\tlocked=true");
}
fn layout_state(ws: &Workspace) -> String {
    ws.doc()
        .unwrap()
        .elements
        .iter()
        .filter(|el| el.depth == 1)
        .map(|el| format!("{}:{}:{}", el.id, el.attrs["xy"], locked(el)))
        .collect::<Vec<_>>()
        .join(";")
}
fn run_layout(ws: &mut Workspace, key: &str) -> Result<(), String> {
    let frame = ws.layout_preview([200, 120]).unwrap();
    match key {
        "move" => ws.nudge([7, 3]),
        "left" => ws.arrange(&frame.hits, Layout::Align(0, 0)),
        "center" => ws.arrange(&frame.hits, Layout::Align(0, 1)),
        "right" => ws.arrange(&frame.hits, Layout::Align(0, 2)),
        "top" => ws.arrange(&frame.hits, Layout::Align(1, 0)),
        "middle" => ws.arrange(&frame.hits, Layout::Align(1, 1)),
        "bottom" => ws.arrange(&frame.hits, Layout::Align(1, 2)),
        _ => ws.move_layer(
            matches!(key, "moveUp" | "moveTop"),
            matches!(key, "moveTop" | "moveBottom"),
        ),
    }
}

const BOUNDS_XML: &str = r#"<component size="200,120"><displayList>
<graph id="a" name="a" restrictSize="20,28,14,18" xy="9,6" size="23,16" type="rect"/>
<graph id="b" name="b" restrictSize="25,0,0,20" xy="152,94" size="27,19" type="rect"/>
<graph id="c" name="c" xy="85,28" size="35,21" type="rect"/>
<graph id="d" name="d" xy="47,63" size="12,12" type="rect"/>
</displayList></component>"#;

#[test]
fn history_reselection_and_groups() {
    let xml = r#"<component size="320,180"><displayList>
<graph id="a" name="a" xy="9,6" size="23,16" type="rect"/>
<graph id="b" name="b" xy="152,94" size="27,19" type="rect"/>
<graph id="c" name="c" xy="85,28" size="35,21" type="rect"/>
<graph id="x" name="x" group="g" xy="200,10" size="20,16" type="rect"/>
<graph id="y" name="y" group="g" xy="230,40" size="14,19" type="rect"/>
<graph id="z" name="z" group="g" xy="260,70" size="12,10" type="rect"/>
<group id="g" name="g" xy="200,10" size="72,70"/>
</displayList></component>"#;
    let proof = include_str!("../../../../docs/parity/evidence/history-official.tsv");
    let rows = replay_group_history(xml, proof, "abcxyzg", "sequence");
    assert_eq!(rows.len(), 49);
    for (expected, actual) in rows {
        // The native document updates auto group bounds immediately. The editor
        // exposes the previous bounds while the group is open, up to CloseGroup.
        let expected = if expected.ends_with("\tg")
            && (expected.starts_with("11-")
                || expected.starts_with("12-")
                || expected.starts_with("14-"))
        {
            expected.replace("g:200,10:72,70", "g:200,10:80,70")
        } else {
            expected.to_owned()
        };
        assert_eq!(actual, expected);
    }
}
pub(crate) const NESTED_XML: &str = r#"<component size="320,180"><displayList>
<graph id="a" name="a" group="i" xy="40,20" size="30,24" type="rect"/>
<graph id="b" name="b" group="i" xy="80,50" size="16,15" type="rect"/>
<graph id="c" name="c" group="i" xy="110,80" size="10,12" type="rect"/>
<group id="i" name="inner" group="o" xy="40,20" size="80,72"/>
<graph id="p" name="p" group="o" xy="10,10" size="12,12" type="rect"/>
<group id="o" name="outer" xy="10,10" size="110,82"/>
<graph id="x" name="x" group="s" xy="180,20" size="28,30" type="rect"/>
<graph id="y" name="y" group="s" xy="220,60" size="20,14" type="rect"/>
<group id="s" name="sibling" xy="180,20" size="60,54"/>
<graph id="r" name="r" xy="260,120" size="30,20" type="rect"/>
</displayList></component>"#;

fn nested_snapshot(ws: &Workspace, step: &str) -> String {
    let d = ws.doc().unwrap();
    let ids: String = d
        .selection_order
        .iter()
        .map(|&row| d.elements[row].id.as_str())
        .collect();
    let geometry = d
        .elements
        .iter()
        .map(|n| format!("{}:{}:{}", n.id, n.attrs["xy"], n.attrs["size"]))
        .collect::<Vec<_>>()
        .join(";");
    format!(
        "{step}\t{geometry}\t{}\t{}\t{}\t{}\t{}",
        ws.any_dirty(),
        !d.undo.is_empty(),
        !d.redo.is_empty(),
        if ids.is_empty() { "-" } else { &ids },
        d.opened_group().unwrap_or("-")
    )
}
fn nested_disk_geometry(raw: &str) -> String {
    let disk = fgui_xml::parse(raw).unwrap();
    let geometry = disk
        .root
        .elems()
        .find(|n| n.name == "displayList")
        .unwrap()
        .elems()
        .map(|n| {
            format!(
                "{}:{}:{}",
                n.attr("id").unwrap(),
                n.attr("xy").unwrap(),
                n.attr("size").unwrap()
            )
        })
        .collect::<Vec<_>>()
        .join(";");
    geometry
}
fn apply_savepoint_action(ws: &mut Workspace, dir: &std::path::Path, action: &str) {
    let index = |id: char| "abcipoxysr".find(id).unwrap();
    match action {
        "save" => ws.flush_tabs(&[ws.active]).unwrap(),
        "reopen" => {
            assert!(!ws.any_dirty());
            *ws = Workspace::editor(Project::open(dir).unwrap());
            open(ws, "a1");
        }
        "close" => {
            ws.close_group().unwrap().unwrap();
        }
        "undo" | "redo" => ws.history(action == "redo").unwrap(),
        "width" | "height" => {
            let frame = ws.layout_preview([320, 180]).unwrap();
            ws.arrange(
                &frame.hits,
                Layout::SameSize(usize::from(action == "height")),
            )
            .unwrap();
        }
        _ if action.starts_with("open-") => {
            ws.enter_group(index(action[5..].parse().unwrap())).unwrap();
        }
        _ => {
            let mut ids = action.strip_prefix("pick-").unwrap().chars().map(index);
            ws.select_only(ids.next().unwrap());
            for i in ids {
                ws.toggle_selection(i);
            }
        }
    }
}

#[cfg(feature = "desktop")]
pub(crate) fn close_point_fixture(
    case: &str,
    stop: usize,
) -> (tempfile::TempDir, Workspace, std::path::PathBuf) {
    let proof = include_str!("../../../../docs/parity/evidence/savepoints-official.tsv");
    let (dir, mut ws) = p0_panel(NESTED_XML);
    let path = ws.doc().unwrap().path.clone();
    replay_close_point(&mut ws, dir.path(), case, stop, proof);
    (dir, ws, path)
}

#[cfg(feature = "desktop")]
pub(crate) fn replay_close_point(
    ws: &mut Workspace,
    dir: &std::path::Path,
    case: &str,
    stop: usize,
    proof: &str,
) {
    let path = ws.doc().unwrap().path.clone();
    let steps = proof.split_once(&format!("case\t{case}\n")).unwrap().1;
    let mut last = String::new();
    for line in steps.lines().skip(1).take(stop) {
        let label = line.split_once('\t').unwrap().0;
        apply_savepoint_action(ws, dir, label.split_once('-').unwrap().1);
        last = nested_snapshot(ws, label);
    }
    let disk = nested_disk_geometry(&fs::read_to_string(&path).unwrap());
    let (label, payload) = last.split_once('\t').unwrap();
    assert_eq!(label.split_once('-').unwrap().0, stop.to_string());
    let (geom, flags) = payload.split_once('\t').unwrap();
    let expected = format!("savepoint\t{case}\t{label}\t{geom}|{disk}\t{flags}");
    assert!(
        include_str!("../../../../docs/parity/evidence/savepoints-native.tsv")
            .lines()
            .any(|s| s == expected)
    );
}
#[test]
fn savepoint_sequences() {
    let proof = include_str!("../../../../docs/parity/evidence/savepoints-official.tsv");
    let mut native = include_str!("../../../../docs/parity/evidence/savepoints-native.tsv").lines();
    let mut count = 0;
    for case in proof.split("case\t").skip(1) {
        let (number, steps) = case.split_once('\n').unwrap();
        let (dir, mut ws) = p0_panel(NESTED_XML);
        let path = ws.doc().unwrap().path.clone();
        let mut previous = fs::read_to_string(&path).unwrap();
        for line in steps.lines().skip(1).take_while(|s| *s != "PASS") {
            let label = line.split_once('\t').unwrap().0;
            let action = label.split_once('-').unwrap().1;
            apply_savepoint_action(&mut ws, dir.path(), action);
            let raw = fs::read_to_string(&path).unwrap();
            if action != "save" {
                assert_eq!(raw, previous);
            }
            let disk = nested_disk_geometry(&raw);
            previous = raw;
            let snap = nested_snapshot(&ws, label);
            let (geometry, flags) = snap.split_once('\t').unwrap().1.split_once('\t').unwrap();
            let row = format!("{number}\t{label}\t{geometry}|{disk}\t{flags}");
            println!("savepoint\t{row}");
            assert_eq!(native.next().unwrap(), format!("savepoint\t{row}"));
            assert_eq!(ws.any_dirty(), geometry != disk, "{number}: {label}");
            assert_eq!(
                disk,
                line.split_once('|').unwrap().1.split_once('\t').unwrap().0
            );
            if action == "save" || action == "reopen" {
                assert_eq!(geometry, disk);
            }
            count += 1;
        }
    }
    assert_eq!(count, 108);
    assert!(native.next().is_none());
}
#[test]
fn nested_save_round_trip() {
    let proof = include_str!("../../../../docs/parity/evidence/nested-save-official.tsv");
    for (closes, mode) in ["inner", "outer", "closed"].into_iter().enumerate() {
        let (dir, mut ws) = p0_panel(NESTED_XML);
        let path = ws.doc().unwrap().path.clone();
        ws.enter_group(5).unwrap();
        ws.enter_group(3).unwrap();
        ws.select_only(0);
        ws.toggle_selection(1);
        ws.toggle_selection(2);
        for axis in 0..2 {
            let frame = ws.layout_preview([320, 180]).unwrap();
            ws.arrange(&frame.hits, Layout::SameSize(axis)).unwrap();
        }
        for _ in 0..closes {
            assert!(ws.close_group().unwrap().is_some());
        }
        assert!(ws.any_dirty());
        assert_eq!(fs::read_to_string(&path).unwrap(), NESTED_XML);
        ws.flush_tabs(&[ws.active]).unwrap();
        let saved = nested_snapshot(&ws, &format!("{}-save", 6 + closes));
        let expected_selection = [vec![0, 1, 2], vec![3], vec![5]];
        assert_eq!(ws.doc().unwrap().selection(), expected_selection[closes]);
        let raw = fs::read_to_string(&path).unwrap();
        let geometry = nested_disk_geometry(&raw);
        let mut fresh = Workspace::editor(Project::open(dir.path()).unwrap());
        open(&mut fresh, "a1");
        assert!(fresh.doc().unwrap().selection().is_empty());
        let reopened = nested_snapshot(&fresh, &format!("{}-reopen", 7 + closes));
        let sample = format!("{saved}\ndisk\t{geometry}\n{reopened}");
        for row in sample.lines() {
            println!("nested-save\t{mode}\t{row}");
        }
        let case = proof
            .split_once(&format!("case\t{mode}\n"))
            .unwrap()
            .1
            .split_once("\nPASS")
            .unwrap()
            .0;
        assert!(case.ends_with(&sample), "{sample}");
    }
}
#[test]
fn nested_group_history() {
    let proof = include_str!("../../../../docs/parity/evidence/nested-official.tsv");
    let rows = replay_group_history(NESTED_XML, proof, "abcipoxysr", "nested");
    let native = include_str!("../../../../docs/parity/evidence/nested-native.tsv");
    assert_eq!(rows.len(), 46);
    assert_eq!(native.lines().count(), rows.len());
    for ((official, actual), captured) in rows.into_iter().zip(native.lines()) {
        // Only open group rectangles differ. The audit independently checks
        // their live bounds and the editor's frozen bounds at each level.
        assert_eq!(format!("nested\t{actual}"), captured);
        assert_eq!(
            actual.splitn(3, '\t').nth(2),
            official.splitn(3, '\t').nth(2)
        );
    }
}
fn replay_group_history<'a>(
    xml: &str,
    proof: &'a str,
    ids: &str,
    tag: &str,
) -> Vec<(&'a str, String)> {
    let (_dir, mut ws) = p0_panel(xml);
    let mut rows = vec![];
    for line in proof.lines().skip(1).take_while(|s| *s != "PASS") {
        let label = line.split_once('\t').unwrap().0;
        let action = label.split_once('-').unwrap().1;
        let index = |id: char| ids.find(id).unwrap();
        match action {
            "wait" => {} // Synchronous workspace: sample again without another edit.
            "open" | "open-o" | "open-i" | "open-s" => {
                let id = action.strip_prefix("open-").unwrap_or("g");
                ws.enter_group(index(id.parse().unwrap())).unwrap();
            }
            "close" => {
                assert!(ws.close_group().unwrap().is_some());
            }
            "undo" | "redo" => ws.history(action == "redo").unwrap(),
            "width" | "height" => {
                let frame = ws.layout_preview([320, 180]).unwrap();
                ws.arrange(
                    &frame.hits,
                    Layout::SameSize(usize::from(action == "height")),
                )
                .unwrap();
            }
            _ => {
                let mut ids = action.strip_prefix("pick-").unwrap().chars().map(index);
                ws.select_only(ids.next().unwrap());
                for i in ids {
                    ws.toggle_selection(i);
                }
            }
        }
        let doc = ws.doc().unwrap();
        let ids: String = doc
            .selection_order
            .iter()
            .map(|&row| doc.elements[row].id.as_str())
            .collect();
        let geometry = doc
            .elements
            .iter()
            .map(|n| format!("{}:{}:{}", n.id, n.attrs["xy"], n.attrs["size"]))
            .collect::<Vec<_>>()
            .join(";");
        let result = format!(
            "{label}\t{geometry}\t{}\t{}\t{}\t{}\t{}",
            ws.any_dirty(),
            !doc.undo.is_empty(),
            !doc.redo.is_empty(),
            if ids.is_empty() { "-" } else { &ids },
            doc.opened_group().unwrap_or("-")
        );
        println!("{tag}\t{result}");
        rows.push((line, result));
    }
    assert_eq!(fs::read_to_string(&ws.doc().unwrap().path).unwrap(), xml);
    rows
}
#[test]
fn follow_up_after_layout_history() {
    let proof = include_str!("../../../../docs/parity/evidence/follow-up-official.tsv");
    let mut count = 0;
    for case in proof.lines().filter_map(|s| s.strip_prefix("before-")) {
        let label = case.split_once('\t').unwrap().0;
        let (order, action) = label.split_once('-').unwrap();
        let (_dir, mut ws) = p0_panel(BOUNDS_XML);
        let mut indices = order.bytes().map(|ch| usize::from(ch - b'a'));
        ws.select_only(indices.next().unwrap());
        for i in indices {
            ws.toggle_selection(i);
        }
        let snapshot = |ws: &Workspace, phase: &str| {
            let doc = ws.doc().unwrap();
            let ids: String = doc
                .selection_order
                .iter()
                .map(|&row| doc.elements[row].id.as_str())
                .collect();
            let geometry = doc
                .elements
                .iter()
                .map(|n| format!("{}:{}:{}", n.id, n.attrs["xy"], n.attrs["size"]))
                .collect::<Vec<_>>()
                .join(";");
            let row = format!(
                "{phase}{label}\t{geometry}\t{}\t{}\t{ids}",
                ws.any_dirty(),
                !doc.undo.is_empty()
            );
            assert!(proof.lines().any(|s| s == row), "{row}");
            println!("follow\t{row}");
        };
        let equalize = |ws: &mut Workspace, axis| {
            let frame = ws.layout_preview([200, 120]).unwrap();
            ws.arrange(&frame.hits, Layout::SameSize(axis)).unwrap();
        };
        snapshot(&ws, "before-");
        match action {
            "exchange" => ws.exchange_positions().unwrap(),
            "width" => equalize(&mut ws, 0),
            "height" => equalize(&mut ws, 1),
            _ => panic!("{action}"),
        }
        snapshot(&ws, "");
        for (redo, phase) in [(false, "after-"), (true, "redo-"), (false, "undo2-")] {
            ws.history(redo).unwrap();
            snapshot(&ws, phase);
        }
        equalize(&mut ws, usize::from(action == "width"));
        snapshot(&ws, "next-");
        assert!(ws.doc().unwrap().redo.is_empty());
        ws.history(false).unwrap();
        snapshot(&ws, "end-");
        assert_eq!(
            fs::read_to_string(&ws.doc().unwrap().path).unwrap(),
            BOUNDS_XML
        );
        count += 1;
    }
    assert_eq!(count, 8);
}
#[test]
fn restricted_size_and_exchange_round_trip() {
    let xml = BOUNDS_XML;
    let proof = include_str!("../../../../docs/parity/evidence/bounds-official.tsv");
    let geometry = |ws: &Workspace| {
        ws.doc()
            .unwrap()
            .elements
            .iter()
            .map(|n| format!("{}:{}:{}", n.id, n.attrs["xy"], n.attrs["size"]))
            .collect::<Vec<_>>()
            .join(";")
    };
    let mut cases = 0;
    for line in proof.lines().filter(|s| s.starts_with("before-")) {
        let label = line[7..].split_once('\t').unwrap().0;
        let (order, action) = label.trim_start_matches("repeat-").split_once('-').unwrap();
        let (_dir, mut ws) = p0_panel(xml);
        let mut indices = order.bytes().map(|ch| usize::from(ch - b'a'));
        ws.select_only(indices.next().unwrap());
        for i in indices {
            ws.toggle_selection(i);
        }
        let selected = ws.doc().unwrap().selection();
        let before = geometry(&ws);
        assert_eq!(
            line,
            format!("before-{label}\t{before}\tfalse\tfalse\t{order}")
        );
        if action == "exchange" {
            assert_eq!(ws.can_exchange_positions(), order.len() >= 2, "{label}");
            assert_eq!(ws.exchange_positions().is_ok(), order.len() >= 2, "{label}");
        } else {
            let frame = ws.layout_preview([200, 120]).unwrap();
            let axis = usize::from(action == "height");
            ws.arrange(&frame.hits, Layout::SameSize(axis)).unwrap();
        }
        let after = geometry(&ws);
        let changed = order.len() > 1;
        assert_eq!(ws.any_dirty(), changed);
        assert_eq!(ws.doc().unwrap().undo.len(), usize::from(changed));
        assert_eq!(ws.doc().unwrap().selection(), selected);
        let row = format!("{label}\t{after}\t{changed}\t{changed}\t{order}");
        assert!(proof.lines().any(|s| s == row), "{row}");
        if changed {
            ws.history(false).unwrap();
            assert_eq!(geometry(&ws), before);
            assert!(!ws.any_dirty());
            ws.history(true).unwrap();
            assert_eq!(geometry(&ws), after);
        }
        assert_eq!(fs::read_to_string(&ws.doc().unwrap().path).unwrap(), xml);
        let history = if changed { "undo-redo" } else { "disabled" };
        println!("bounds\t{label}\t{after}\t{history}");
        cases += 1;
    }
    assert_eq!(cases, 22);
}
#[test]
fn table_toolbar_round_trip() {
    let normal = r#"<component size="200,120"><displayList>
<graph id="a" name="a" xy="9,6" size="23,16" type="rect"/>
<graph id="b" name="b" xy="152,94" size="27,19" type="rect"/>
<graph id="c" name="c" xy="85,28" size="35,21" type="rect"/>
<graph id="d" name="d" xy="47,63" size="12,12" type="rect"/>
<graph id="e" name="e" xy="125,12" size="16,26" type="rect"/>
</displayList></component>"#;
    let touching = r#"<component size="200,120"><displayList>
<graph id="a" name="a" xy="90,6" size="23,16" type="rect"/>
<graph id="b" name="b" xy="152,94" size="27,19" type="rect"/>
<graph id="c" name="c" xy="40,32" size="35,21" type="rect"/>
<graph id="d" name="d" xy="8,53" size="12,12" type="rect"/>
<graph id="e" name="e" xy="123,15" size="16,26" type="rect"/>
</displayList></component>"#;
    let normal_proof = include_str!("../../../../docs/parity/evidence/table-official.tsv");
    let touching_proof = include_str!("../../../../docs/parity/evidence/table-touching.tsv");
    let state = |ws: &Workspace| {
        ws.doc()
            .unwrap()
            .elements
            .iter()
            .filter(|n| n.depth == 1)
            .map(|n| format!("{}:{}:{}", n.id, n.attrs["xy"], n.attrs["size"]))
            .collect::<Vec<_>>()
            .join(";")
    };
    for (xml, proof, order, cols, gaps) in [
        (normal, normal_proof, "cadbe", 3, [15, 14]),
        (normal, normal_proof, "ebdac", 3, [15, 14]),
        (touching, touching_proof, "cadbe", 4, [20, 29]),
        (touching, touching_proof, "cadb", 1, [20, 10]),
    ] {
        for (action, columns) in [("default", 3), ("custom", 3), ("pair", 2), ("single", 1)] {
            let (_dir, mut ws) = p0_panel(xml);
            let mut indices = order.bytes().map(|ch| usize::from(ch - b'a'));
            ws.select_only(indices.next().unwrap());
            for i in indices {
                ws.toggle_selection(i);
            }
            let frame = ws.layout_preview([200, 120]).unwrap();
            let before = state(&ws);
            let start = ws.begin_matrix(&frame.hits).unwrap();
            let mut spec = start.table_defaults(&frame.hits).unwrap();
            assert_eq!(spec.counts, [cols, order.len().div_ceil(cols)]);
            assert_eq!(spec.gaps, gaps);
            let initial = format!("{},{},{}", spec.counts[0], spec.gaps[0], spec.gaps[1]);
            if action != "default" {
                spec.counts = [columns, order.len().div_ceil(columns)];
                spec.gaps = [7, 4];
            }
            start.matrix_changes(&frame.hits, spec).unwrap();
            assert_eq!(state(&ws), before);
            assert!(!ws.any_dirty());
            ws.finish_matrix(&start, &frame.hits, spec).unwrap();
            let after = state(&ws);
            let label = format!("{order}-{action}");
            assert!(
                proof
                    .lines()
                    .any(|line| line == format!("{label}\t{after}\ttrue\ttrue")),
                "{label}: {after}"
            );
            assert_eq!(ws.doc().unwrap().undo.len(), 1);
            assert!(ws.any_dirty());
            ws.history(false).unwrap();
            assert_eq!(state(&ws), before);
            assert!(!ws.any_dirty());
            ws.history(true).unwrap();
            assert_eq!(state(&ws), after);
            assert_eq!(fs::read_to_string(&ws.doc().unwrap().path).unwrap(), xml);
            println!("table\t{label}\t{initial}\t{after}\tundo-redo");
        }
    }
}
#[test]
fn spacing_toolbar_round_trip() {
    let xml = r#"<component size="200,120"><displayList>
<graph id="a" name="a" xy="9,6" size="23,16" type="rect"/>
<graph id="b" name="b" xy="152,94" size="27,19" type="rect"/>
<graph id="c" name="c" xy="85,28" size="35,21" type="rect"/>
<graph id="d" name="d" xy="47,63" size="12,12" type="rect"/>
</displayList></component>"#;
    let proof = include_str!("../../../../docs/parity/evidence/spacing-official.tsv");
    let state = |ws: &Workspace| {
        ws.doc()
            .unwrap()
            .elements
            .iter()
            .filter(|n| n.depth == 1)
            .map(|n| format!("{}:{}:{}", n.id, n.attrs["xy"], n.attrs["size"]))
            .collect::<Vec<_>>()
            .join(";")
    };
    for order in ["cadb", "dbac"] {
        for (action, layout) in [
            ("width", Layout::SameSize(0)),
            ("height", Layout::SameSize(1)),
            ("columns", Layout::Gap(0, 15)),
            ("rows", Layout::Gap(1, 6)),
        ] {
            let (_dir, mut ws) = p0_panel(xml);
            let mut indices = order.bytes().map(|ch| usize::from(ch - b'a'));
            ws.select_only(indices.next().unwrap());
            for i in indices {
                ws.toggle_selection(i);
            }
            let frame = ws.layout_preview([200, 120]).unwrap();
            let before = state(&ws);
            let layout = if let Layout::Gap(axis, expected) = layout {
                let initial = ws.initial_gap(&frame.hits, axis).unwrap();
                assert_eq!(initial, expected);
                assert!(!ws.any_dirty());
                Layout::Gap(axis, if order == "dbac" { 7 } else { initial })
            } else {
                layout
            };
            ws.arrange(&frame.hits, layout).unwrap();
            let after = state(&ws);
            let label = format!("{order}-{action}");
            assert!(
                proof
                    .lines()
                    .any(|x| x == format!("{label}\t{after}\ttrue\ttrue")),
                "{label}: {after}"
            );
            assert_eq!(ws.doc().unwrap().undo.len(), 1);
            assert!(ws.any_dirty());
            ws.history(false).unwrap();
            assert_eq!(state(&ws), before);
            assert!(!ws.any_dirty());
            ws.history(true).unwrap();
            assert_eq!(state(&ws), after);
            assert_eq!(fs::read_to_string(&ws.doc().unwrap().path).unwrap(), xml);
            println!("spacing\t{label}\t{after}\tundo-redo");
        }
    }
}
#[test]
fn triple_layout_boundaries() {
    let xml = r##"<component size="200,120"><displayList>
<graph id="floor" name="floor" xy="0,100" size="10,10" type="rect"/>
<graph id="low" name="low" xy="18,100" size="10,10" type="rect"/>
<graph id="base" name="base" xy="10,10" size="43,33" type="rect" fillColor="#ffffff"/>
<graph id="gap" name="gap" xy="34,100" size="10,10" type="rect"/>
<graph id="cover" name="cover" xy="80,54" size="20,14" type="rect" fillColor="#ff0000"/>
<graph id="high" name="high" xy="50,100" size="10,10" type="rect"/>
<graph id="other" name="other" xy="114,66" size="66,46" type="rect"/>
</displayList></component>"##;
    let proof = include_str!("../../../../docs/parity/evidence/triple-layout-official.tsv");
    let cases = [
        ("base-left", [2, 6, 4]),
        ("base-center", [2, 6, 4]),
        ("base-right", [2, 6, 4]),
        ("base-top", [2, 6, 4]),
        ("base-middle", [2, 6, 4]),
        ("base-bottom", [2, 6, 4]),
        ("cover-center", [4, 6, 2]),
        ("cover-middle", [4, 6, 2]),
        ("other-moveTop", [6, 2, 0]),
        ("other-moveUp", [6, 2, 0]),
        ("other-moveBottom", [6, 2, 0]),
        ("other-moveDown", [6, 2, 0]),
        ("high-moveUp", [5, 2, 6]),
        ("high-moveDown", [5, 2, 6]),
        ("floor-moveUp", [0, 2, 3]),
        ("floor-moveDown", [0, 2, 3]),
    ];
    for (label, [first, second, third]) in cases {
        let (_dir, mut ws) = p0_panel(xml);
        ws.select_only(first);
        ws.toggle_selection(second);
        ws.toggle_selection(third);
        let before = layout_state(&ws);
        let (_, key) = label.split_once('-').unwrap();
        let expected = proof
            .lines()
            .find(|line| line.split_once('\t').unwrap_or_default().0 == label)
            .unwrap();
        let changed = expected.ends_with("\ttrue\ttrue");
        let result = run_layout(&mut ws, key);
        let after = layout_state(&ws);
        assert_eq!(
            format!(
                "{label}\t{after}\t{}\t{}",
                ws.any_dirty(),
                !ws.doc().unwrap().undo.is_empty()
            ),
            expected
        );
        let doc = ws.doc().unwrap();
        assert_eq!(doc.selection_order.len(), 3);
        assert_eq!(
            doc.elements[doc.selection_order[0]].id,
            label.split_once('-').unwrap().0
        );
        if changed {
            result.unwrap();
            assert_eq!(doc.undo.len(), 1);
            ws.history(false).unwrap();
            assert_eq!(layout_state(&ws), before);
            assert!(!ws.any_dirty());
            ws.history(true).unwrap();
            assert_eq!(layout_state(&ws), after);
        } else {
            assert_eq!(result.unwrap_err(), "已到图层边界");
            assert_eq!(after, before);
            assert_eq!(doc.selection_order, vec![first, second, third]);
        }
        assert_eq!(fs::read_to_string(&ws.doc().unwrap().path).unwrap(), xml);
        println!(
            "triple\t{label}\t{after}\t{}",
            if changed { "undo-redo" } else { "boundary" }
        );
    }
}

#[test]
fn plain_layout_round_trip() {
    let xml = r##"<component size="200,120"><displayList>
<graph id="floor" name="floor" xy="0,100" size="10,10" type="rect"/>
<graph id="low" name="low" xy="18,100" size="10,10" type="rect"/>
<graph id="base" name="base" xy="10,10" size="42,32" type="rect" fillColor="#ffffff"/>
<graph id="gap" name="gap" xy="34,100" size="10,10" type="rect"/>
<graph id="cover" name="cover" xy="80,54" size="20,14" type="rect" fillColor="#ff0000"/>
<graph id="high" name="high" xy="50,100" size="10,10" type="rect"/>
<graph id="other" name="other" xy="150,70" size="20,20" type="rect"/>
</displayList></component>"##;
    for (direction, first, second) in [("forward", 2, 4), ("reverse", 4, 2)] {
        for key in [
            "move",
            "left",
            "center",
            "right",
            "top",
            "middle",
            "bottom",
            "moveTop",
            "moveUp",
            "moveBottom",
            "moveDown",
        ] {
            let (_dir, mut ws) = p0_panel(xml);
            ws.select_only(first);
            ws.toggle_selection(second);
            let before = layout_state(&ws);
            run_layout(&mut ws, key).unwrap_or_else(|err| panic!("{key}: {err}"));
            let after = layout_state(&ws);
            assert_ne!(before, after, "{key}");
            let doc = ws.doc().unwrap();
            assert_eq!(
                doc.elements[doc.selection_order[0]].id,
                if direction == "forward" {
                    "base"
                } else {
                    "cover"
                }
            );
            let proof = if direction == "forward" {
                include_str!("../../../../docs/parity/evidence/layout-forward.tsv")
            } else {
                include_str!("../../../../docs/parity/evidence/layout-reverse.tsv")
            };
            assert!(
                proof
                    .lines()
                    .any(|line| line == format!("{key}\t{after}\ttrue\ttrue")),
                "{direction} {key}: {after}"
            );
            assert!(ws.any_dirty());
            assert_eq!(ws.doc().unwrap().undo.len(), 1);
            ws.history(false).unwrap();
            assert_eq!(layout_state(&ws), before);
            assert!(!ws.any_dirty(), "{direction} {key} left a draft after undo");
            ws.history(true).unwrap();
            assert_eq!(layout_state(&ws), after);
            assert_eq!(fs::read_to_string(&ws.doc().unwrap().path).unwrap(), xml);
            println!("layout\t{direction}\t{key}\t{after}\tundo-redo");
        }
    }
}
#[test]
fn mixed_lock_layout_protection() {
    let (_dir, mut ws) = p0_panel(
        r##"<component size="200,120"><displayList>
<graph id="floor" name="floor" xy="0,90" size="10,10" type="rect"/>
<graph id="base" name="base" xy="10,10" size="70,60" type="rect" fillColor="#ffffff"/>
<graph id="cover" name="cover" xy="40,20" size="70,60" type="rect" fillColor="#ff0000"/>
<graph id="other" name="other" xy="150,70" size="20,20" type="rect" fillColor="#ffffff"/>
</displayList></component>"##,
    );
    let path = ws.doc().unwrap().path.clone();
    let before = fs::read(&path).unwrap();
    ws.toggle_layer(2, "locked").unwrap();
    ws.select_only(1);
    ws.toggle_selection(2);
    let draft = ws.project.draft_text(&path).unwrap().to_string();
    let undo = ws.doc().unwrap().undo.len();
    let frame = ws.layout_preview([200, 120]).unwrap();
    assert!(frame.hits.rect(1).is_some() && frame.hits.rect(2).is_some());
    for key in [
        "move",
        "left",
        "center",
        "right",
        "top",
        "middle",
        "bottom",
        "moveTop",
        "moveUp",
        "moveBottom",
        "moveDown",
    ] {
        let result = match key {
            "move" => ws.nudge([7, 3]),
            "left" => ws.arrange(&frame.hits, Layout::Align(0, 0)),
            "center" => ws.arrange(&frame.hits, Layout::Align(0, 1)),
            "right" => ws.arrange(&frame.hits, Layout::Align(0, 2)),
            "top" => ws.arrange(&frame.hits, Layout::Align(1, 0)),
            "middle" => ws.arrange(&frame.hits, Layout::Align(1, 1)),
            "bottom" => ws.arrange(&frame.hits, Layout::Align(1, 2)),
            _ => ws.move_layer(
                matches!(key, "moveUp" | "moveTop"),
                matches!(key, "moveTop" | "moveBottom"),
            ),
        };
        assert!(result.is_err(), "{key}: {result:?}");
        let doc = ws.doc().unwrap();
        assert_eq!(doc.selection(), [1, 2]);
        assert_eq!(doc.undo.len(), undo);
        assert_eq!(ws.project.draft_text(&path).unwrap(), draft);
        assert_eq!(fs::read(&path).unwrap(), before);
        println!("mixed-layout\t{key}\trejected\tunchanged");
    }
}
#[test]
fn p0_percent_page_drag_preserves_sibling_and_disk() {
    let (_dir, mut ws) = p0_panel(P0_PANEL);
    let path = ws.doc().unwrap().path.clone();
    let render = |ws: &Workspace| {
        fgui_render::Renderer::default()
            .render_pages(&ws.project, "Basic", "a1", &[], &ws.doc().unwrap().pages)
            .unwrap()
            .hits
            .rect(0)
            .unwrap()
    };
    assert_eq!(render(&ws), [50, 30, 10, 10]);
    ws.switch_page("mode", "1").unwrap();
    assert_eq!(render(&ws), [100, 75, 10, 10]);
    ws.select_only(0);
    ws.nudge([10, -5]).unwrap();
    assert_eq!(render(&ws), [110, 70, 10, 10]);
    ws.history(false).unwrap();
    assert!(!ws.any_dirty());
    ws.history(true).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), P0_PANEL);
    ws.edit_resource(ws.doc().unwrap().entry, "导出标记", "导出")
        .unwrap();
    assert!(ws.any_dirty());
    ws.flush_tabs(&[0]).unwrap();
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        P0_PANEL.replace("40,45,0.5,0.75", "110,70,0.55,0.7")
    );
    ws.switch_page("mode", "0").unwrap();
    assert_eq!(render(&ws), [50, 30, 10, 10]);
}

#[test]
fn p0_nested_drag_and_rotation_translate_only() {
    let (_dir, mut ws) = p0_panel(P0_PANEL);
    let drag = ws.begin_move(2).unwrap();
    assert_eq!(ws.doc().unwrap().selection(), vec![5]);
    assert_eq!(ws.doc().unwrap().visual_selection(), vec![2, 4]);
    ws.finish_transform(&drag, [5, 3], [0, 0]).unwrap();
    let doc = ws.doc().unwrap();
    for (i, xy) in [(2, "47,24"), (3, "47,24"), (4, "75,23"), (5, "47,23")] {
        assert_eq!(doc.elements[doc.row(i).unwrap()].attrs["xy"], xy);
    }
    ws.history(false).unwrap();
    assert!(!ws.any_dirty());
    let drag = ws.begin_move(1).unwrap();
    assert!(ws.doc().unwrap().resizable().is_none());
    assert!(drag.changes([4, 2], [1, 1]).is_err());
    ws.finish_transform(&drag, [4, 2], [0, 0]).unwrap();
    assert!(ws
        .project
        .draft_text(&ws.doc().unwrap().path)
        .unwrap()
        .contains("xy=\"14,14\" size=\"16,12\" rotation=\"30\""));
}

#[test]
fn p0_invalid_drag_never_partially_writes() {
    for (from, to, i) in [
        ("id=\"n3\"", "id=\"n3\" locked=\"true\"", 4),
        ("0.5,0.75", "bad,0.75", 0),
        ("0.5,0.75", "0.5", 0),
        ("name=\"outer\"", "name=\"outer\" group=\"n4\"", 2),
    ] {
        let xml = P0_PANEL.replace(from, to);
        let (_dir, mut ws) = p0_panel(&xml);
        ws.switch_page("mode", "1").unwrap();
        assert!(ws.begin_move(i).is_err(), "{to}");
        assert!(!ws.any_dirty());
        assert_eq!(fs::read_to_string(&ws.doc().unwrap().path).unwrap(), xml);
    }
}

// Only operate on an explicitly prepared disposable copy, never the source UI.
fn p0_copy() -> std::path::PathBuf {
    let root = std::path::PathBuf::from(std::env::var_os("REA_P0_COPY").unwrap())
        .canonicalize()
        .unwrap();
    assert!(root
        .file_name()
        .unwrap()
        .to_str()
        .unwrap()
        .starts_with("gpui-p0-"));
    root
}

#[test]
#[ignore = "requires a fresh Builder/Basic copy for official reopen"]
fn p0_prepare_resources() {
    use std::io::Write;
    let root = p0_copy();
    let path = root.join("assets/Builder/basic/RefreshButton.xml");
    let xml = r#"<component size="200,100">
  <displayList>
    <component id="n1" name="sourceButton" src="au3n4b" pkg="nk9ejx23" fileName="Button/IconButton.xml" xy="8,8"/>
    <list id="n2" name="choices" xy="40,8" size="150,80"/>
  </displayList>
</component>"#;
    fs::File::create_new(&path)
        .unwrap()
        .write_all(xml.as_bytes())
        .unwrap();
    let mut ws = Workspace::editor(
        Project::open(&root)
            .unwrap()
            .with_journal_dir(root.join("logs")),
    );
    open(&mut ws, "so5uixicsd");
    ws.select_only(0);
    ws.change_button_override("icon", "ui://nk9ejx23gcza19")
        .unwrap();
    let list = ws
        .doc()
        .unwrap()
        .elements
        .iter()
        .position(|e| e.id == "n2")
        .unwrap();
    ws.select_only(list);
    ws.list_edit("defaultItem", "ui://nk9ejx23au3n6q").unwrap();
    ws.list_edit("selectionMode", "multiple").unwrap();
    ws.list_edit("autoItemSize", "false").unwrap();
    ws.list_edit("add", "").unwrap();
    ws.list_edit("title", "Sample").unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), xml);
    ws.flush_tabs(&[0]).unwrap();
}

#[test]
#[ignore = "requires a fresh Builder/Basic copy for official reopen"]
fn p0_prepare_official_reopen() {
    let root = p0_copy();
    let path = root.join("assets/Builder/basic/RefreshButton.xml");
    let xml = P0_PANEL.replace("  </displayList>", r#"    <image id="n7" name="cross" src="gcza19" fileName="background.png" pkg="nk9ejx23" xy="8,60" size="30,20"/>
  </displayList>"#);
    // The fixture slot must be absent. Refuse an existing component even in a copy.
    use std::io::Write;
    fs::File::create_new(&path)
        .unwrap()
        .write_all(xml.as_bytes())
        .unwrap();
    let mut ws = Workspace::editor(
        Project::open(&root)
            .unwrap()
            .with_journal_dir(root.join("logs")),
    );
    open(&mut ws, "so5uixicsd");
    ws.switch_page("mode", "1").unwrap();
    for (index, delta) in [(0, [10, -5]), (1, [4, 2]), (2, [5, 3])] {
        let start = ws.begin_move(index).unwrap();
        ws.finish_transform(&start, delta, [0, 0]).unwrap();
    }
    let draft = ws.project.draft_text(&path).unwrap().to_string();
    ws.history(false).unwrap();
    assert_ne!(ws.project.draft_text(&path).unwrap(), draft);
    ws.history(true).unwrap();
    assert_eq!(ws.project.draft_text(&path).unwrap(), draft);
    ws.edit_resource(ws.doc().unwrap().entry, "导出标记", "导出")
        .unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), xml);
    ws.flush_tabs(&[0]).unwrap();
    assert_eq!(fs::read_to_string(path).unwrap(), draft);
}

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
#[cfg(windows)]
#[test]
#[ignore = "requires disposable project created by gpui_parity_save.py"]
fn parity_save_probe() {
    use std::os::windows::fs::OpenOptionsExt;
    let root = std::path::PathBuf::from(std::env::var_os("REA_PARITY_SAVE").unwrap());
    let mode = fs::read_to_string(root.join("save-mode")).unwrap();
    let mut ws = Workspace::editor(Project::open(&root).unwrap());
    for (id, child) in [("au3n2s", "n17"), ("pstgu6v", "n71")] {
        open(&mut ws, id);
        let doc = ws.doc().unwrap();
        assert_eq!(doc.elements[0].id, child);
        ws.select_only(0);
        ws.save("text", &format!("local-{child}")).unwrap();
    }
    let path = ws.tabs[1].path.clone();
    let snapshot = |ws: &Workspace, step: &str| {
        for d in &ws.tabs {
            let el = &d.elements[0];
            println!(
                "SAVE {step} {} {} {} {}",
                el.id, d.dirty, el.attrs["text"], el.attrs["xy"]
            );
            fs::copy(&d.path, root.join(format!("{step}-{}.xml", el.id))).unwrap();
        }
    };
    let original = fs::read_to_string(&path).unwrap();
    let indices: &[usize] = match mode.as_str() {
        "all" | "locked" => &[0, 1],
        "same" | "split" | "delayed" => &[1],
        _ => panic!("unexpected mode"),
    };
    let lock = if mode == "locked" {
        Some(
            fs::OpenOptions::new()
                .read(true)
                .share_mode(1)
                .open(&path)
                .unwrap(),
        )
    } else {
        let disk = if mode == "split" {
            original.replacen("xy=\"4,6\"", "xy=\"14,6\"", 1)
        } else {
            original.replacen("text=\"颜色\"", "text=\"remote\"", 1)
        };
        assert_ne!(disk, original);
        fs::write(&path, disk).unwrap();
        None
    };
    snapshot(&ws, "before");
    if mode == "delayed" {
        std::thread::sleep(std::time::Duration::from_secs(3));
        assert!(ws.external_change().is_some());
        snapshot(&ws, "delayed");
    }
    let err = ws.flush_tabs(indices).unwrap_err();
    assert!(
        err.contains(if lock.is_some() {
            "替换"
        } else {
            "外部修改"
        }),
        "{err}"
    );
    drop(lock);
    snapshot(&ws, "after");
    if mode != "locked" {
        if mode != "split" {
            assert!(ws.merge_fields(&BTreeMap::new()).unwrap().is_some());
            snapshot(&ws, "cancel");
        }
        ws.merge_external(Some(true)).unwrap();
        snapshot(&ws, "merge");
    }
    ws.flush_tabs(indices).unwrap();
    snapshot(&ws, "retry");
    ws.history(false).unwrap();
    snapshot(&ws, "undo");
    ws.history(true).unwrap();
    snapshot(&ws, "redo");
    let mut reopened = Workspace::editor(Project::open(&root).unwrap());
    open(&mut reopened, "au3n2s");
    open(&mut reopened, "pstgu6v");
    snapshot(&reopened, "reopen");
}
#[test]
#[ignore = "requires isolated copy from gpui_parity_probe.py --save split"]
fn parity_cross_refs_probe() {
    let root = std::path::PathBuf::from(std::env::var_os("REA_PARITY_REFS").unwrap());
    let p = Project::open(&root).unwrap();
    let refs = p.find_refs("Basic", "p06b7x").unwrap();
    for hit in &refs {
        println!(
            "REF {} {} {} {}",
            hit.package, hit.component, hit.element_id, hit.attr
        );
    }
    assert!(refs.iter().any(|h| h.package == "Builder"
        && h.component.starts_with("ImagePropsPanel")
        && h.element_id == "n72"
        && h.attr == "src"));
    // Exercise the actual trash path only in a fresh probe copy.
    assert!(root.join("probe.tsv").is_file());
    assert!(root.canonicalize().unwrap().starts_with(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../out")
            .canonicalize()
            .unwrap()
    ));
    let error = p.trash_resource("Basic", "p06b7x").unwrap_err();
    assert!(error.to_string().contains("正在引用该资源"), "{error}");
    println!("PROTECTED {error}");
}

#[test]
#[ignore = "requires a fresh disposable UI copy under out with a move-copy marker"]
fn parity_move_probe() {
    let root = std::path::PathBuf::from(std::env::var_os("REA_PARITY_MOVE").unwrap());
    assert!(root.canonicalize().unwrap().starts_with(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../out")
            .canonicalize()
            .unwrap()
    ));
    assert!(root.join("move-copy").is_file());
    let p = Project::open(&root).unwrap();
    let refs = |p: &Project, pkg: &str| {
        let mut hits = p
            .find_refs(pkg, "p06b7x")
            .unwrap()
            .into_iter()
            .map(|h| (h.package, h.component, h.element_id, h.attr))
            .collect::<Vec<_>>();
        hits.sort();
        hits
    };
    let before = refs(&p, "Basic");
    assert_eq!(before.len(), 15);
    let transfer = |opened: &[(String, String)]| {
        p.transfer_resource("Basic", "p06b7x", "Builder", "/", false, opened)
    };
    let err = transfer(&[("2pshu6oi".into(), "pstgu6v".into())]).unwrap_err();
    assert!(err.to_string().contains("请先关闭引用文档"), "{err}");
    assert_eq!(refs(&Project::open(&root).unwrap(), "Basic"), before);
    transfer(&[]).unwrap();
    let reopened = Project::open(&root).unwrap();
    assert!(reopened
        .package("Basic")
        .unwrap()
        .resource_by_id("p06b7x")
        .is_none());
    assert_eq!(refs(&reopened, "Builder"), before);
    let err = reopened.trash_resource("Builder", "p06b7x").unwrap_err();
    assert!(err.to_string().contains("正在引用该资源"), "{err}");
    println!("MOVE refs={} protected={err}", before.len());
}

fn value(ws: &Workspace) -> &str {
    &ws.doc().unwrap().elements[0].attrs["text"]
}
#[test]
#[cfg(feature = "desktop")]
fn lua_project_and_document_transaction() {
    let (dir, ws) = fixture();
    let mut ws = Workspace::editor(ws.project);
    let file = dir.path().join("assets/Basic/Panel/A.xml");
    let before = fs::read(&file).unwrap();
    let mut init = ws.plugin_session();
    let mut p = plugin_host::Plugin::load_with(
        r#"
        local view,project=App.docView,App.project
        assert(view.activeDoc==nil and project.allPackages.Count==1)
        local m=App.menu:GetSubMenu('tool')
        local old
        m:AddItem('edit','edit',function()
            local pkg=project:GetPackageByName('Basic')
            assert(pkg==project.allPackages[0] and pkg.items.Count==3 and pkg.items[0].owner==pkg)
            local a=pkg:FindItemByName('A')
            assert(project:GetItem(pkg.id,'a1')==a and project:GetItemByURL('ui://Basic/A')==a)
            assert(not view:OpenDocument(pkg:GetItem('i1'):GetURL(),true))
            local doc=view:OpenDocument(a:GetURL(),true)
            assert(doc==view.activeDoc and doc==view:FindDocument(doc.docURL))
            local b=view:OpenDocument(pkg:GetItem('b1'):GetURL(),false)
            assert(b~=doc and doc==view.activeDoc and doc.content.width==100)
            local obj=doc.content:GetChildById('n1'); old=obj
            assert(obj==doc.content:GetChild('label') and obj==doc.content:GetChildAt(0))
            doc:SelectObject(obj,true,true)
            assert(doc:GetSelection().Count==1 and doc:GetSelection()[0]==obj)
            obj:SetProperty('text','中间'); obj:SetProperty('text','完成'); obj:SetXY(12,24)
            assert(doc.isModified and view:HasUnsavedDocuments() and obj.x==12)
        end)
        m:AddItem('fail','fail',function()
            local doc=view.activeDoc
            assert(doc.packageItem.id=='b1')
            doc.content:GetChildAt(0):SetProperty('text','回滚');error('cancel edit')
        end)
        m:AddItem('stale','stale',function() old:SetXY(3,4) end)
        m:AddItem('abort','abort',function()
            view:OpenDocument('ui://Basic/B',true)
            error('abort')
        end)
    "#,
        Some(&mut init),
    )
    .unwrap();
    init.commit().unwrap();
    let click = |ws: &mut Workspace, p: &mut plugin_host::Plugin, id: &str| -> Result<(), String> {
        let mut s = ws.plugin_session();
        p.click_with("tool", id, Some(&mut s))
            .map_err(|e| e.to_string())?;
        s.commit()
    };
    assert!(click(&mut ws, &mut p, "abort")
        .unwrap_err()
        .contains("abort"));
    assert!(ws.tabs.is_empty());
    click(&mut ws, &mut p, "edit").unwrap();
    assert_eq!(value(&ws), "完成");
    assert_eq!(ws.doc().unwrap().elements[0].attrs["xy"], "12,24");
    assert_eq!(ws.tabs.len(), 2);
    assert_eq!(fs::read(&file).unwrap(), before);
    ws.history(false).unwrap();
    assert_eq!(value(&ws), "原文");
    assert!(!ws.any_dirty());
    ws.history(true).unwrap();
    open(&mut ws, "b1");
    assert!(click(&mut ws, &mut p, "fail")
        .unwrap_err()
        .contains("cancel edit"));
    assert!(click(&mut ws, &mut p, "stale")
        .unwrap_err()
        .contains("expired"));
    assert_eq!(value(&ws), "原文");
    assert!(!ws.doc().unwrap().dirty);
    ws.flush_tabs(&[0]).unwrap();
    assert!(fs::read_to_string(file).unwrap().contains("完成"));
}

/// Read-only counterpart to scripts/gpui_parity_probe.py. Record observations, not desired parity.
#[cfg(feature = "desktop")]
#[test]
#[ignore = "requires the official editor UI source project"]
fn parity_text_props_probe() {
    let root = std::path::PathBuf::from(std::env::var_os("REA_PARITY_UI").unwrap());
    let mut ws = Workspace::editor(Project::open(&root).unwrap());
    let mut session = ws.plugin_session();
    let mut p = plugin_host::Plugin::load_with(
        r#"
        local pkg=assert(App.project:GetPackageByName('Builder'))
        local pi=assert(pkg:FindItemByName('TextPropsPanel'))
        local doc=assert(App.docView:OpenDocument(pi:GetURL(),true))
        local root=doc.content
        fprint('doc',doc.docURL,doc.isModified,root.numChildren,root.width,root.height,doc:GetSelection().Count)
        for i=0,root.numChildren-1 do
            local obj=root:GetChildAt(i)
            fprint('child',i,obj.id,obj.name,obj.x,obj.y,obj.width,obj.height)
        end
        local target=assert(root:GetChild('fontSize'))
        doc:SelectObject(target,false,false)
        local selection=doc:GetSelection()
        fprint('select',target.id,selection.Count,selection[0].id,doc.isModified)
        "#,
        Some(&mut session),
    )
    .unwrap();
    session.commit().unwrap();
    assert!(!ws.any_dirty());
    for line in p.take_log() {
        println!("OBS {line}");
    }
}

#[cfg(feature = "desktop")]
#[test]
#[ignore = "requires the isolated copy produced by gpui_parity_sweep.py"]
fn parity_component_sweep() {
    let root = std::path::PathBuf::from(std::env::var_os("REA_PARITY_SWEEP").unwrap());
    let mut ws = Workspace::editor(Project::open(&root).unwrap());
    let mut out = String::new();
    let probe = fs::read_to_string(root.join("probe.lua")).unwrap();
    // Each fresh invocation has a 64-line console cap. Re-open for the next
    // chunk instead of treating missing console rows as missing objects.
    for url in fs::read_to_string(root.join("urls.txt")).unwrap().lines() {
        assert!(url
            .strip_prefix("ui://")
            .unwrap()
            .chars()
            .all(|c| c.is_ascii_alphanumeric()));
        let mut start = 0;
        loop {
            let mut session = ws.plugin_session();
            let src = format!("local probeUrl='{url}'\nlocal first={start}\n{probe}");
            let mut plugin = plugin_host::Plugin::load_with(&src, Some(&mut session))
                .unwrap_or_else(|err| panic!("{url}: {err}"));
            let chunk = plugin.take_log();
            let count = chunk[0]
                .split('\t')
                .nth(2)
                .unwrap()
                .parse::<usize>()
                .unwrap();
            assert_eq!(chunk.len(), 1 + (count - start).min(50));
            for row in chunk.iter().skip(usize::from(start != 0)) {
                out.push_str(row);
                out.push('\n');
            }
            start += 50;
            if start >= count {
                break;
            }
        }
    }
    assert!(!ws.any_dirty());
    fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(root.join("native.tsv"))
        .and_then(|mut f| std::io::Write::write_all(&mut f, out.as_bytes()))
        .unwrap();
}

#[cfg(feature = "desktop")]
fn lua_batch(ws: &mut Workspace, source: &str, command: &str) -> Result<(), String> {
    let mut init = ws.plugin_session();
    let mut plugin =
        plugin_host::Plugin::load_with(source, Some(&mut init)).map_err(|e| e.to_string())?;
    init.commit()?;
    let mut session = ws.plugin_session();
    plugin
        .click_with("tool", command, Some(&mut session))
        .map_err(|e| e.to_string())?;
    session.commit()
}

#[cfg(feature = "desktop")]
#[test]
fn editor_open_starts_empty_and_reactivation_preserves_selection() {
    let (_dir, mut ws) = p0_panel(P0_PANEL);
    assert!(ws.doc().unwrap().selection().is_empty());
    assert!(ws.nudge([1, 0]).is_err());
    let second = ws.doc().unwrap().row(1).unwrap();
    ws.select_only(second);
    assert_eq!(ws.doc().unwrap().selection(), vec![1]);
    open(&mut ws, "b1");
    assert!(ws.doc().unwrap().selection().is_empty());
    open(&mut ws, "a1");
    assert_eq!(ws.doc().unwrap().selection(), vec![1]);
    let mut session = ws.plugin_session();
    plugin_host::Plugin::load_with(
        "local d=App.docView.activeDoc; assert(d:GetSelection().Count==1)",
        Some(&mut session),
    )
    .unwrap();
    session.commit().unwrap();
    assert!(!ws.any_dirty());
}
#[cfg(feature = "desktop")]
#[test]
fn plugin_group_gear_coordinates_follow_page_without_writes() {
    let (_tmp, mut ws) = p0_panel(
        r#"<component size="200,120"><controller name="mode" pages="7,On,9,Off" selected="9"/><displayList>
    <graph id="child" xy="12,31" size="10,10" group="g"/>
    <group id="g" xy="10,30" size="40,20" advanced="true"><gearXY controller="mode" pages="7" values="17,-10" default="10,30"/></group>
    <graph id="bad" xy="8,9" size="5,5"><gearXY controller="missing" pages="7" values="2,2" default="1,1"/></graph>
    </displayList><relation target="g" sidePair="bottomext-bottom"/></component>"#,
    );
    let path = ws.doc().unwrap().path.clone();
    let before = fs::read(&path).unwrap();
    for (page, x, y) in [("7", 17, -10), ("9", 10, 30), ("7", 17, -10)] {
        if ws.doc().unwrap().pages["mode"] != page {
            ws.switch_page("mode", page).unwrap();
        }
        let script = format!(
            r#"local root=App.docView.activeDoc.content
        assert(root.width==200 and root.height==90+({y}),root.height)
        local child,g,bad=root:GetChildAt(0),root:GetChildAt(1),root:GetChildAt(2)
        assert(g.x=={x} and g.y=={y})
        assert(child.x=={x}+2 and child.y=={y}+1)
        assert(bad.x==8 and bad.y==9)"#
        );
        let mut session = ws.plugin_session();
        plugin_host::Plugin::load_with(&script, Some(&mut session)).unwrap();
        session.commit().unwrap();
    }
    assert!(!ws.any_dirty());
    assert_eq!(before, fs::read(path).unwrap());
}
#[cfg(feature = "desktop")]
#[test]
fn plugin_button_title_and_width_relation_are_read_only() {
    let (tmp, mut ws) = p0_panel(
        r#"<component size="200,120"><displayList>
    <component id="button" name="btn" src="b1" xy="0,0" size="49,24"><Button title="A"/></component>
    <graph id="line" xy="0,23" size="48,1"><relation target="button" sidePair="width-width"/></graph>
    <graph id="pct" xy="0,23" size="48,1"><relation target="button" sidePair="width-width%"/></graph>
    <graph id="left" xy="60,7" size="8,8"><relation target="button" sidePair="left-right"/></graph>
    <graph id="right" xy="62,8" size="8,8"><relation target="button" sidePair="right-right"/></graph>
    <graph id="percent" xy="64,9" size="8,8"><relation target="button" sidePair="left-right%"/></graph>
    <text id="label" xy="10,40" size="12,19" fontSize="12" text="A"/>
    <graph id="tip" xy="25,40" size="8,8"><relation target="label" sidePair="left-right"/></graph>
    </displayList></component>"#,
    );
    fs::write(tmp.path().join("assets/Basic/Panel/B.xml"),r#"<component size="16,24" extention="Button"><displayList><text id="t" name="title" xy="0,0" size="10,18" fontSize="12" text=""/></displayList><relation target="t" sidePair="width-width"/></component>"#).unwrap();
    let path = ws.doc().unwrap().path.clone();
    let before = fs::read(&path).unwrap();
    let mut session = ws.plugin_session();
    let script = r#"local root=App.docView.activeDoc.content
    local btn=root:GetChildAt(0)
    assert(btn.width==17 and btn.height==24,btn.width)
    assert(root:GetChildAt(1).width==16)
    assert(root:GetChildAt(2).width==48)
    assert(root:GetChildAt(3).x==28 and root:GetChildAt(3).y==7)
    assert(root:GetChildAt(4).x==30)
    assert(root:GetChildAt(5).x==64)
    assert(root:GetChildAt(6).width==11 and root:GetChildAt(7).x==25)"#;
    plugin_host::Plugin::load_with(script, Some(&mut session)).unwrap();
    session.commit().unwrap();
    assert!(!ws.any_dirty());
    assert_eq!(before, fs::read(path).unwrap());
}
#[cfg(feature = "desktop")]
#[test]
fn plugin_equal_width_title_keeps_instance_width() {
    let (tmp, mut ws) = p0_panel(
        r#"<component size="200,120"><displayList><component id="button" src="b1" xy="0,0" size="66,18"><Button title="反向选择"/></component></displayList></component>"#,
    );
    fs::write(tmp.path().join("assets/Basic/Panel/B.xml"),r#"<component size="66,18" extention="Button"><displayList><text id="t" name="title" xy="6,1" size="53,16" fontSize="12" text="链接内容"/></displayList><relation target="t" sidePair="width-width"/></component>"#).unwrap();
    let mut session = ws.plugin_session();
    plugin_host::Plugin::load_with(
        "assert(App.docView.activeDoc.content:GetChildAt(0).width == 66)",
        Some(&mut session),
    )
    .unwrap();
    session.commit().unwrap();
    assert!(!ws.any_dirty());
}
#[cfg(feature = "desktop")]
#[test]
fn plugin_opening_page_and_gear_text_follow_preview() {
    let (_tmp, mut ws) = p0_panel(
        r#"<component size="300,50"><controller name="mode" pages="7,Start,2,End" selected="2"/><displayList><text id="n1" name="prompt" xy="0,0" size="268,19" fontSize="12" text="original"><gearText controller="mode" pages="7" values="A" default="AAA"/></text></displayList></component>"#,
    );
    let path = ws.doc().unwrap().path.clone();
    let before = fs::read(&path).unwrap();
    let check = |ws: &mut Workspace, idx: usize, text: &str, width: i32| {
        let script = format!(
            r#"local root=App.docView.activeDoc.content
        local obj=root:GetChildAt(0)
        assert(root.controllers[0].selectedIndex=={idx})
        assert(obj.text=='{text}',obj.text)
        assert(obj.width=={width} and obj.height==19,obj.width)"#
        );
        let mut session = ws.plugin_session();
        plugin_host::Plugin::load_with(&script, Some(&mut session)).unwrap();
        session.commit().unwrap();
    };
    assert_eq!(ws.doc().unwrap().controllers[0].default, "2");
    check(&mut ws, 0, "A", 11);
    ws.switch_page("mode", "2").unwrap();
    check(&mut ws, 1, "AAA", 25);
    ws.switch_page("mode", "7").unwrap();
    check(&mut ws, 0, "A", 11);
    assert!(!ws.any_dirty());
    assert_eq!(before, fs::read(path).unwrap());
}
#[cfg(feature = "desktop")]
#[test]
fn plugin_plain_label_auto_size_is_read_only() {
    let (_dir, mut ws) = p0_panel(
        r#"<component size="200,120"><displayList>
<text id="a" name="auto" xy="0,0" size="90,15" fontSize="12" text="A"/>
<text id="b" name="fixed" xy="0,20" size="90,15" fontSize="12" autoSize="none" text="A"/>
<text id="c" name="height" xy="0,40" size="90,15" fontSize="12" autoSize="height" text="A"/>
<text id="d" name="custom" xy="0,60" size="90,15" font="Other" fontSize="12" text="A"/>
<text id="e" name="wrap" xy="0,80" size="8,50" fontSize="12" autoSize="height" text="AAA"/>
</displayList></component>"#,
    );
    let path = ws.doc().unwrap().path.clone();
    let bytes = fs::read(&path).unwrap();
    {
        let mut session = ws.plugin_session();
        let script = r#"local root=App.docView.activeDoc.content
        for i,dims in ipairs({{11,19},{90,15},{90,19},{90,15},{8,50}}) do
            local child=root:GetChildAt(i-1)
            assert(child.width==dims[1] and child.height==dims[2], child.id)
        end"#;
        plugin_host::Plugin::load_with(script, Some(&mut session)).unwrap();
        session.commit().unwrap();
    }
    assert!(!ws.any_dirty());
    assert_eq!(fs::read(path).unwrap(), bytes);
}
#[cfg(feature = "desktop")]
#[test]
fn lua_batch_labels_undo_save_and_reopen() {
    let (dir, ws) = fixture();
    let mut ws = Workspace::editor(ws.project);
    open(&mut ws, "a1");
    assert!(ws.doc().unwrap().selection().is_empty());
    ws.select_only(0);
    let path = ws.doc().unwrap().path.clone();
    let before = fs::read(&path).unwrap();
    let source = include_str!("../../../../tools/gpui-batch-labels/main.lua");
    lua_batch(&mut ws, source, "batchLabels").unwrap();
    let check = |ws: &Workspace| {
        let d = ws.doc().unwrap();
        assert_eq!(d.controllers[0].choices.len(), 2);
        assert_eq!(d.layer_rows("").len(), 5);
        for i in 1..=3 {
            let row = d.row(i + 1).unwrap();
            let e = &d.elements[row];
            assert_eq!(e.name, format!("rowLabel{i}"));
            assert_eq!(e.attrs["xy"], format!("8,{}", 8 + 26 * (i - 1)));
            assert_eq!(e.attrs["text"], format!("第{i}行"));
            let gear = &d.elements[row + 1];
            assert_eq!(gear.kind, "gearText");
            assert_eq!(gear.attrs["controller"], "rowState");
            assert!(gear.attrs["values"].contains(&format!("已选 {i}")));
        }
    };
    assert_eq!(ws.doc().unwrap().selection().len(), 1);
    check(&ws);
    assert_eq!(ws.doc().unwrap().undo.len(), 1);
    assert_eq!(fs::read(&path).unwrap(), before);
    ws.history(false).unwrap();
    assert_eq!(ws.doc().unwrap().layer_rows("").len(), 2);
    assert!(!ws.any_dirty());
    ws.history(true).unwrap();
    assert_eq!(ws.doc().unwrap().layer_rows("").len(), 5);
    ws.flush_tabs(&[0]).unwrap();
    let mut fresh = Workspace::editor(Project::open(dir.path()).unwrap());
    open(&mut fresh, "a1");
    assert!(fresh.doc().unwrap().selection().is_empty());
    check(&fresh);
}

#[cfg(feature = "desktop")]
#[test]
fn lua_batch_rollback_and_identity() {
    let (_dir, ws) = fixture();
    let mut ws = Workspace::editor(ws.project);
    open(&mut ws, "a1");
    ws.select_only(0);
    ws.save("text", "existing").unwrap();
    ws.save("text", "redo").unwrap();
    ws.history(false).unwrap();
    let path = ws.doc().unwrap().path.clone();
    let before = ws.project.draft_text(&path).unwrap().to_owned();
    let source = r#"
        local m=App.menu:GetSubMenu('tool')
        m:AddItem('rollback','fail',function()
            local d=App.docView.activeDoc
            local orig=d.content:GetChild('label')
            local obj=d:InsertObject('graph',{x=3,y=4},0)
            assert(d.content:GetChildAt(1)==orig and d.content:GetChildAt(0)==obj)
            orig:SetProperty('text','temporary')
            local c=d:AddController('mode')
            c:AddPage('next');c:SetDefaultPage(1);c:RemovePageAt(0)
            assert(c.pageCount==1 and c.selectedPage=='next')
            d:RemoveController('mode')
            assert(not d.content:GetController('mode'))
            d:RemoveObject(obj)
            assert(d.content:GetChildAt(0)==orig)
            d:InsertObject('text',nil,0)
            obj:SetXY(9,10)
        end)
    "#;
    let err = lua_batch(&mut ws, source, "fail").unwrap_err();
    assert!(err.contains("removed object"), "{err}");
    assert_eq!(ws.project.draft_text(&path), Some(before.as_str()));
    assert_eq!(value(&ws), "existing");
    assert_eq!(ws.doc().unwrap().selection(), [0]);
    ws.history(true).unwrap();
    assert_eq!(value(&ws), "redo");
}

#[cfg(feature = "desktop")]
#[test]
fn lua_weekly_panel_roundtrip() {
    let (dir, mut ws) = p0_panel(r#"<component size="480,340"><displayList/></component>"#);
    let source = include_str!("../../../../tools/gpui-weekly-panel/main.lua");
    let path = ws.doc().unwrap().path.clone();
    let original = fs::read(&path).unwrap();
    lua_batch(&mut ws, source, "weeklyPanel").unwrap();
    assert_eq!(ws.doc().unwrap().undo.len(), 1);
    let check = |ws: &Workspace| {
        let d = ws.doc().unwrap();
        assert_eq!(d.layer_rows("").len(), 16);
        assert_eq!(d.elements[0].name, "panelSurface");
        assert_eq!(d.elements[0].attrs["size"], "480,340");
        let attrs = |name: &str| &d.elements.iter().find(|e| e.name == name).unwrap().attrs;
        assert_eq!(attrs("heading")["fontSize"], "28");
        assert_eq!(attrs("heading")["bold"], "true");
        assert_eq!(attrs("retentionDelta")["color"], "#A03D23");
        assert_eq!(attrs("caption")["alpha"], "0.85");
        assert_eq!(attrs("completionValue")["xy"], "280,232");
        assert_eq!(attrs("sessionsTitle")["font"], "Arial");
        let render = fgui_render::Renderer::default()
            .render_pages(&ws.project, "Basic", "a1", &[], &d.pages)
            .unwrap();
        assert_eq!(render.hits.rect(0), Some([0, 0, 480, 340]));
    };
    check(&ws);
    assert_eq!(fs::read(&path).unwrap(), original);
    ws.history(false).unwrap();
    assert!(!ws.any_dirty());
    ws.history(true).unwrap();
    check(&ws);
    ws.flush_tabs(&[0]).unwrap();
    let mut reopened = Workspace::editor(Project::open(dir.path()).unwrap());
    open(&mut reopened, "a1");
    check(&reopened);
}

#[cfg(feature = "desktop")]
#[test]
fn lua_grid_style_and_layer_identity() {
    let (_dir, mut ws) = p0_panel(r#"<component size="260,140"><displayList/></component>"#);
    let source = r##"local m=App.menu:GetSubMenu('tool')
        m:AddItem('grid','grid',function()
            local d=App.docView.activeDoc
            local r=d.content
            local a,b,c=d:InsertObject('text'),d:InsertObject('text'),d:InsertObject('text')
            a:SetSize(30,18);b:SetSize(45,24);c:SetSize(40,30)
            d:ApplyStyle({a,b,c},{fontSize=16,bold=true,italic=false,color='#334455',alpha=0.6})
            d:Layout({a,b,c},{columns=2,x=10,y=20,columnGap=6,rowGap=4})
            r:SwapChildren(a,c)
            assert(r:GetChildAt(2)==a and r:GetChildIndex(b)==1 and r:GetChildIndex(c)==0)
            a:SetProperty('text','last');b:SetProperty('text','middle');c:SetProperty('text','first')
        end)
        m:AddItem('read','read',function()
            local r=App.docView.activeDoc.content
            local c,b,a=r:GetChildAt(0),r:GetChildAt(1),r:GetChildAt(2)
            assert(a.text=='last' and c.text=='first' and b.text=='middle')
            assert(b.x==56 and c.y==48 and c.x==10 and a.y==20)
            assert(a.bold and not b.italic and b.alpha==0.6 and c.fontSize==16 and c.color=='#334455')
        end)"##;
    lua_batch(&mut ws, source, "grid").unwrap();
    lua_batch(&mut ws, source, "read").unwrap();
    assert_eq!(ws.doc().unwrap().undo.len(), 1);
}

#[cfg(feature = "desktop")]
#[test]
fn lua_invalid_panel_style_restores_draft() {
    let (_dir, mut ws) = p0_panel(P0_PANEL);
    for invalid in [
        "a:SetProperty('alpha',1.1)",
        "a:SetProperty('color','#xyz')",
        "a:SetSize(-1,12)",
        "a:SetProperty('font','ui://Basic/A')",
        "d.content:GetChildAt(0):SetXY(3,5)",
        "d:Layout({a,a},{columns=2})",
    ] {
        let src=format!("App.menu:GetSubMenu('tool'):AddItem('bad','bad',function() local d=App.docView.activeDoc;local a=d:InsertObject('text'); {invalid} end)");
        assert!(lua_batch(&mut ws, &src, "bad").is_err(), "{invalid}");
        assert!(!ws.any_dirty());
        assert_eq!(ws.doc().unwrap().layer_rows("").len(), 6);
        assert!(ws.doc().unwrap().undo.is_empty());
    }
}

#[test]
fn library_ranges_follow_display_order_and_reset_with_folder() {
    let mut split = LibrarySplit {
        files: vec![4, 1, 8, 3, 7],
        ..Default::default()
    };
    split.select_file(3, false, false);
    split.select_file(1, false, true);
    assert_eq!(split.marked, HashSet::from([1, 8, 3]));
    split.select_file(7, true, true);
    assert_eq!(split.marked, HashSet::from([1, 8, 3, 7]));
    split.select_file(8, true, false);
    assert!(!split.marked.contains(&8));
    split.select_all(true);
    assert_eq!(split.marked.len(), 5);
    split.select_all(false);
    split.select_file(1, false, true);
    assert_eq!(split.marked, HashSet::from([1]));
    let (_dir, mut ws) = fixture();
    open(&mut ws, "a1");
    ws.set_split_library(true);
    ws.split_library.as_mut().unwrap().select_all(true);
    ws.choose_folder("Basic");
    assert!(ws.split_library.unwrap().marked.is_empty());
}
#[test]
fn loader3d_bind_and_reject_missing_dependencies() {
    let (dir, _) = fixture();
    let pkg = dir.path().join("assets/Basic");
    let file = pkg.join("package.xml");
    let xml=fs::read_to_string(&file).unwrap().replace("</resources>",r#"<spine id="s1" name="Hero.skel" path="/" require="i1"/><dragonbones id="d1" name="Wing.json" path="/"/><spine id="s2" name="Hero.skel" path="/" require="unknown"/></resources>"#);
    fs::write(file, xml).unwrap();
    fs::write(pkg.join("Hero.skel"), b"fixture").unwrap();
    let mut ws = Workspace::new(
        Project::open(dir.path())
            .unwrap()
            .with_journal_dir(dir.path().join("logs")),
    );
    open(&mut ws, "a1");
    ws.insert(Insert::Loader3D, [3, 4]).unwrap();
    let component = pkg.join("Panel/A.xml");
    let before = fs::read(&component).unwrap();
    for id in ["s1", "d1", "s2", "a1", "absent"] {
        assert!(ws
            .loader_option("url", &format!("ui://abcdefgh{id}"))
            .is_err());
    }
    assert_eq!(fs::read(&component).unwrap(), before);
    fs::write(pkg.join("Arrow.png"), b"fixture").unwrap();
    fs::write(pkg.join("Wing.json"), b"{}").unwrap();
    for id in ["s1", "d1"] {
        let url = format!("ui://abcdefgh{id}");
        ws.loader_option("url", &url).unwrap();
        assert!(fs::read_to_string(&component).unwrap().contains(&url));
        ws.loader_option("url", "").unwrap();
        assert_eq!(fs::read(&component).unwrap(), before);
        ws.history(false).unwrap();
        assert!(fs::read_to_string(&component).unwrap().contains(&url));
        ws.history(false).unwrap();
    }
}
#[test]
fn batch_export_is_atomic_and_preserves_drafts() {
    let (dir, ws) = fixture();
    let mut ws = Workspace::editor(ws.project);
    open(&mut ws, "a1");
    ws.select_only(0);
    ws.save("text", "草稿").unwrap();
    ws.set_split_library(true);
    let path = dir.path().join("assets/Basic/package.xml");
    let original = fs::read(&path).unwrap();
    assert!(ws
        .project
        .set_export_flags("Basic", &["a1", "i1"], true)
        .is_err());
    assert_eq!(fs::read(&path).unwrap(), original);
    let select = |ws: &mut Workspace| {
        let split = ws.split_library.as_mut().unwrap();
        assert_eq!(split.files.len(), 2);
        split.marked.extend(split.files.iter().copied());
    };
    select(&mut ws);
    assert_eq!(ws.export_selection(true).unwrap(), 2);
    assert_eq!(
        fs::read_to_string(&path)
            .unwrap()
            .matches("exported=\"true\"")
            .count(),
        2
    );
    assert_eq!(value(&ws), "草稿");
    select(&mut ws);
    ws.export_selection(false).unwrap();
    assert_eq!(fs::read(&path).unwrap(), original);
    select(&mut ws);
    ws.project
        .set_resource_exported("Basic", "a1", true)
        .unwrap();
    assert!(ws.export_selection(true).is_err());
    assert_eq!(
        fs::read_to_string(path)
            .unwrap()
            .matches("exported=")
            .count(),
        1
    );
}
#[test]
fn resource_export_roundtrip_preserves_drafts_and_rejects_stale_metadata() {
    let (dir, ws) = fixture();
    let mut ws = Workspace::editor(ws.project);
    open(&mut ws, "a1");
    ws.select_only(0);
    ws.save("text", "草稿").unwrap();
    let index = ws.doc().unwrap().entry;
    let path = dir.path().join("assets/Basic/package.xml");
    let original = fs::read(&path).unwrap();
    assert!(ws.edit_resource(index, "导出标记", "").is_err());
    assert_eq!(fs::read(&path).unwrap(), original);
    ws.edit_resource(index, "导出标记", "导出").unwrap();
    let reopened = Project::open(dir.path()).unwrap();
    assert!(
        reopened
            .package("Basic")
            .unwrap()
            .resource_by_id("a1")
            .unwrap()
            .exported
    );
    assert_eq!(value(&ws), "草稿");
    ws.edit_resource(index, "导出标记", "取消").unwrap();
    assert_eq!(fs::read(&path).unwrap(), original);
    reopened.set_resource_exported("Basic", "a1", true).unwrap();
    assert!(ws.edit_resource(index, "导出标记", "取消").is_err());
    assert!(fs::read_to_string(&path).unwrap().contains("exported"));
}
#[test]
fn buffered_failed_batch_keeps_prior_edits_and_journal() {
    let (dir, ws) = fixture();
    let mut ws = Workspace::editor(ws.project);
    open(&mut ws, "a1");
    let path = dir.path().join("assets/Basic/Panel/A.xml");
    let before = fs::read(&path).unwrap();
    let log = ws.project.journal_path().unwrap();
    ws.select_only(0);
    ws.save("text", "第一笔").unwrap();
    let staged = ws.project.draft_text(&path).unwrap().to_owned();
    let first = ws.property_command("text", "第二笔").unwrap();
    let mut missing = first.clone();
    let Command::Set(op) = &mut missing else {
        unreachable!()
    };
    op.element = "missing".to_owned();
    assert!(ws.apply(vec![first, missing], None).is_err());
    assert_eq!(ws.project.draft_text(&path).unwrap(), staged);
    assert_eq!(ws.doc().unwrap().undo.len(), 1);
    assert_eq!(fs::read(&path).unwrap(), before);
    assert!(!log.exists());
    ws.flush_tabs(&[0]).unwrap();
    assert!(log.is_file());
    assert_eq!(fs::read_to_string(&path).unwrap(), staged);
    let report = ws.project.undo_last().unwrap().unwrap();
    assert!(report.written);
    assert_eq!(fs::read(&path).unwrap(), before);
}
#[test]
fn buffered_structure_move_history_and_conflict() {
    let (dir, ws) = fixture();
    let mut ws = Workspace::editor(ws.project);
    let a = dir.path().join("assets/Basic/Panel/A.xml");
    let b = a.with_file_name("B.xml");
    let before = fs::read(&a).unwrap();
    open(&mut ws, "a1");
    ws.select_only(0);
    ws.save("text", "暂存").unwrap();
    ws.insert(Insert::Text, [12, 15]).unwrap();
    ws.nudge([5, 2]).unwrap();
    ws.save("rotation", "45").unwrap();
    assert_eq!(fs::read(&a).unwrap(), before);
    let staged = ws.project.draft_text(&a).unwrap().to_owned();
    assert!(staged.contains("17,17") && staged.contains("rotation="));
    ws.history(false).unwrap();
    assert!(!ws.project.draft_text(&a).unwrap().contains("rotation="));
    ws.history(true).unwrap();
    assert_eq!(ws.project.draft_text(&a).unwrap(), staged);
    open(&mut ws, "b1");
    ws.select_only(0);
    ws.save("text", "另一个").unwrap();
    let external = format!("{} ", String::from_utf8(before.clone()).unwrap());
    fs::write(&b, &external).unwrap();
    assert!(ws.flush_tabs(&[0, 1]).is_err());
    assert_eq!(fs::read(&a).unwrap(), before);
    assert!(ws.tabs.iter().all(|d| d.dirty));
    ws.reload_active().unwrap();
    assert_eq!(fs::read_to_string(&b).unwrap(), external);
    assert!(!ws.doc().unwrap().dirty);
    ws.select_only(0);
    ws.save("text", "已处理").unwrap();
    ws.flush_tabs(&[0, 1]).unwrap();
    assert!(!ws.any_dirty());
    assert_eq!(fs::read_to_string(&a).unwrap(), staged);
    assert!(fs::read_to_string(&b).unwrap().contains("已处理"));
    open(&mut ws, "a1");
    ws.history(false).unwrap();
    assert!(ws.any_dirty());
    assert_eq!(fs::read_to_string(&a).unwrap(), staged);
    ws.history(true).unwrap();
    assert!(!ws.any_dirty());
}
#[test]
fn batch_shape_strokes_preserve_alpha_and_undo_together() {
    let (dir, mut ws) = fixture();
    let file = dir.path().join("assets/Basic/Panel/A.xml");
    let original = r#"<component size="80,40"><displayList><graph id="a" xy="0,0" size="20,20" type="rect"/><graph id="b" xy="25,0" size="20,20" type="eclipse"/><text id="t" xy="5,25" text="label"/></displayList></component>"#;
    fs::write(&file, original).unwrap();
    open(&mut ws, "a1");
    ws.select_only(0);
    ws.toggle_selection(1);
    let mut changes = ws.attribute_changes("lineColor", "#80345678").unwrap();
    changes.extend(ws.attribute_changes("lineSize", "2").unwrap());
    ws.save_changes(&changes).unwrap();
    let saved = fs::read_to_string(&file).unwrap();
    assert_eq!(saved.matches("#80345678").count(), 2);
    assert_eq!(saved.matches(r#"lineSize="2""#).count(), 2);
    ws.history(false).unwrap();
    ws.select_only(0);
    ws.toggle_selection(2);
    assert!(ws
        .attribute_changes("lineSize", "4")
        .and_then(|c| ws.save_changes(&c))
        .is_err());
    assert_eq!(fs::read_to_string(&file).unwrap(), original);
}
#[cfg(feature = "desktop")]
#[test]
fn style_presets_reject_conflicts_and_invalid_edits_without_overwriting() {
    let (temp, _) = fixture();
    let ws = Workspace::editor(
        Project::open(temp.path())
            .unwrap()
            .with_journal_dir(temp.path().join("logs")),
    );
    let mut library = StyleLibrary::load(&ws).unwrap();
    let mut stale = StyleLibrary::load(&ws).unwrap();
    let values =
        |value: &str| std::collections::BTreeMap::from([("alpha".to_owned(), value.to_owned())]);
    library.save(&ws, None, "半透明", values("0.5")).unwrap();
    assert!(library.save(&ws, None, "半透明", values("1")).is_err());
    assert!(library
        .save(&ws, Some("半透明"), "透明", values("NaN"))
        .is_err());
    assert!(library
        .save(
            &ws,
            None,
            "非法",
            std::collections::BTreeMap::from([("xy".into(), "3,4".into())])
        )
        .is_err());
    assert!(stale.save(&ws, None, "其他", values("0.9")).is_err());
    let restored = StyleLibrary::load(&ws).unwrap();
    assert_eq!(restored.names().count(), 1);
    assert_eq!(restored.get("半透明").unwrap().fields[0].value, "0.5");
    assert!(!ws.any_dirty());
}
#[test]
fn style_brush_selective_atomic_and_reversible() {
    let (dir, mut ws) = fixture();
    let path = dir.path().join("assets/Basic/Panel/A.xml");
    let xml = r##"<component size="200,90"><displayList><text id="src" xy="0,0" color="#ff2233" fontSize="22" alpha="0.5"/><text id="a" name="title" xy="10,30" size="70,20" alpha="0.8" text="first"><relation target="src" sidePair="left-left"/></text><richtext id="b" xy="20,50" text="second"/><text id="c" xy="8,3"><gearColor controller="mode"/></text><graph id="d" xy="0,0" type="rect"/><text id="e" locked="true" xy="0,0"/></displayList></component>"##;
    fs::write(&path, xml).unwrap();
    open(&mut ws, "a1");
    ws.select_only(0);
    ws.copy_selection().unwrap();
    let mut brush = ws.doc().unwrap().pick_style().unwrap();
    for field in &mut brush.fields {
        field.enabled = field.key != "alpha";
    }
    ws.select_only(1);
    ws.toggle_selection(2);
    for i in [3, 4, 5] {
        ws.toggle_selection(i);
        assert!(ws.paint_style(&brush, None).is_err());
        ws.toggle_selection(i);
        assert_eq!(fs::read_to_string(&path).unwrap(), xml);
    }
    assert_eq!(ws.paint_style(&brush, None).unwrap(), 2);
    assert_eq!(ws.paint_style(&brush, None).unwrap(), 0);
    let doc = ws.doc().unwrap();
    assert_eq!(doc.undo.len(), 1);
    assert!(ws.has_clipboard());
    for row in [1, 3] {
        assert_eq!(doc.elements[row].attrs["fontSize"], "22");
        assert_eq!(doc.elements[row].attrs["color"], "#ff2233");
    }
    let a = &doc.elements[1];
    assert_eq!(a.id, "a");
    assert_eq!(a.name, "title");
    assert_eq!(a.attrs["alpha"], "0.8");
    assert_eq!(a.attrs["xy"], "10,30");
    assert_eq!(a.attrs["size"], "70,20");
    assert_eq!(a.attrs["text"], "first");
    assert_eq!(doc.elements[2].attrs["target"], "src");
    ws.history(false).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), xml);
}
#[test]
fn batch_properties_merge_axes_and_protect_controlled_fields() {
    let (dir, mut ws) = fixture();
    let path = dir.path().join("assets/Basic/Panel/A.xml");
    let xml = r##"<component size="140,80"><displayList><text id="a" xy="0,0" size="20,20" text="A"><relation target="" sidePair="left-left"/></text><text id="b" xy="30,10" size="50,30" fontSize="20" color="#ff0000" text="B"/><graph id="c" type="rect" xy="50,40" size="12,8"><gearSize controller="mode"/><gearLook controller="mode"/></graph></displayList></component>"##;
    fs::write(&path, xml).unwrap();
    open(&mut ws, "a1");
    ws.select_only(0);
    ws.toggle_selection(1);
    let doc = ws.doc().unwrap();
    assert_eq!(doc.batch_value(0, "fontSize", None), Some("12"));
    assert_eq!(doc.batch_value(2, "fontSize", None), Some("20"));
    let widths = ws.attribute_changes("batchWidth", "48").unwrap();
    assert_eq!(widths[1].value, "48,30");
    let mut changes = ws.batch_axis_changes("batchHeight", "35", &widths).unwrap();
    changes.extend(ws.attribute_changes("fontSize", "18").unwrap());
    changes.extend(ws.attribute_changes("color", "#123456").unwrap());
    ws.save_changes(&changes).unwrap();
    for row in [0, 2] {
        let attrs = &ws.doc().unwrap().elements[row].attrs;
        assert_eq!(attrs["size"], "48,35");
        assert_eq!(attrs["fontSize"], "18");
        assert_eq!(attrs["color"], "#123456");
    }
    ws.history(false).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), xml);
    for invalid in ["NaN", "0", "65537"] {
        assert!(ws.attribute_changes("batchWidth", invalid).is_err());
    }
    ws.toggle_selection(2);
    for (key, value) in [
        ("batchHeight", "20"),
        ("alpha", "0.4"),
        ("rotation", "42"),
        ("fontSize", "20"),
        ("fillColor", "#ff00ff"),
    ] {
        assert!(ws.attribute_changes(key, value).is_err(), "{key}");
    }
    assert_eq!(fs::read_to_string(&path).unwrap(), xml);
}
#[test]
fn multi_selection_attributes_are_one_history_step() {
    let (dir, mut ws) = fixture();
    let file = dir.path().join("assets/Basic/Panel/A.xml");
    let original = r#"<component size="120,60"><displayList><graph id="a" xy="0,0" size="20,20" type="rect"><relation target="" sidePair="width-width"/></graph><graph id="b" xy="25,0" size="20,20" alpha="0.2" type="rect"/><graph id="c" locked="true" xy="50,0" size="20,20"/></displayList></component>"#;
    fs::write(&file, original).unwrap();
    open(&mut ws, "a1");
    ws.select_only(0);
    ws.toggle_selection(1);
    let mut changes = ws.attribute_changes("alpha", "0.5").unwrap();
    changes.extend(ws.attribute_changes("rotation", "15").unwrap());
    ws.validate_changes(&changes).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), original);
    ws.save_changes(&changes).unwrap();
    let edited = fs::read_to_string(&file).unwrap();
    assert_eq!(edited.matches("rotation=\"15\"").count(), 2);
    assert_eq!(edited.matches("alpha=\"0.5\"").count(), 2);
    assert_eq!(ws.doc().unwrap().undo.len(), 1);
    ws.history(false).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), original);
    ws.history(true).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), edited);
    ws.toggle_selection(2);
    assert!(ws.attribute_changes("alpha", "0.1").is_err());
    assert_eq!(fs::read_to_string(&file).unwrap(), edited);
}
#[test]
fn library_refresh_preserves_open_drafts_and_refuses_external_moves() {
    let (dir, ws) = fixture();
    let mut ws = Workspace::editor(ws.project);
    open(&mut ws, "a1");
    ws.select_only(0);
    ws.save("text", "草稿").unwrap();
    ws.filter("Arrow");
    let query_before = ws.query.clone();
    let registry = dir.path().join("assets/Basic/package.xml");
    let old = fs::read_to_string(&registry).unwrap();
    let added = old.replace(
        "</resources>",
        r#"<image id="new" name="Other.png" path="/"/></resources>"#,
    );
    fs::write(&registry, &added).unwrap();
    ws.refresh_library().unwrap();
    assert_eq!(ws.query, query_before);
    assert!(ws.entries.iter().any(|e| e.id == "new"));
    assert_eq!(value(&ws), "草稿");
    let entry = ws.doc().unwrap().entry;
    fs::write(&registry, added.replace("A.xml", "Renamed.xml")).unwrap();
    assert!(ws.refresh_library().is_err());
    assert_eq!(ws.entries[entry].name, "A.xml");
    assert_eq!(value(&ws), "草稿");
    ws.history(false).unwrap();
    assert!(!ws.any_dirty());
}
#[test]
fn instance_initial_page_is_local_and_preserves_other_overrides() {
    let (dir, ws) = fixture();
    let base = dir.path().join("assets/Basic/Panel");
    let child = r##"<component size="20,20"><controller name="state" pages="p,Red,q,Blue"/><controller name="theme" pages="n,Normal,d,Dark"/><displayList><graph id="bg" xy="0,0" size="20,20" type="rect" fillColor="#ff0000" lineSize="0"/><graph id="fg" xy="0,0" size="20,20" type="rect" fillColor="#0000ff" lineSize="0"><gearDisplay controller="state" pages="q"/></graph></displayList></component>"##;
    fs::write(base.join("B.xml"), child).unwrap();
    let original = r#"<component size="40,20"><displayList><component id="first" src="b1" xy="0,0" controller="theme,d"/><component id="other" src="b1" xy="20,0"/></displayList></component>"#;
    fs::write(base.join("A.xml"), original).unwrap();
    let mut ws = Workspace::editor(ws.project);
    open(&mut ws, "a1");
    ws.select_only(0);
    assert!(ws.set_instance_page("state", Some("missing")).is_err());
    ws.set_instance_page("state", Some("q")).unwrap();
    assert_eq!(
        ws.doc().unwrap().elements[0].attrs["controller"],
        "theme,d,state,q"
    );
    assert!(!ws.doc().unwrap().elements[1]
        .attrs
        .contains_key("controller"));
    let frame = fgui_render::Renderer::default()
        .render(&ws.project, "Basic", "a1")
        .unwrap();
    assert_eq!(frame.pixels.get_pixel(10, 10).0, [0, 0, 255, 255]);
    assert_eq!(frame.pixels.get_pixel(30, 10).0, [255, 0, 0, 255]);
    ws.set_instance_page("state", None).unwrap();
    assert_eq!(ws.doc().unwrap().elements[0].attrs["controller"], "theme,d");
    ws.history(false).unwrap();
    assert_eq!(fs::read_to_string(base.join("A.xml")).unwrap(), original);
    ws.flush_tabs(&[0]).unwrap();
    ws.reload_active().unwrap();
    assert_eq!(
        ws.doc().unwrap().elements[0].attrs["controller"],
        "theme,d,state,q"
    );
    assert_eq!(fs::read_to_string(base.join("B.xml")).unwrap(), child);
}
#[test]
fn paging_binding_persists_renames_and_protects_references() {
    let (dir, ws) = fixture();
    let file = dir.path().join("assets/Basic/Panel/A.xml");
    let child = dir.path().join("assets/Basic/Panel/B.xml");
    fs::write(&child,r#"<component size="40,20" overflow="scroll" scroll="horizontal" scrollBarFlags="8"><displayList/></component>"#).unwrap();
    let original = r#"<component size="120,100"><controller name="page" pages="0,A,1,B"/><displayList><component id="c" name="panel" src="b1" xy="0,0"/><list id="l" name="items" xy="0,25" size="80,40" overflow="scroll" scrollBarFlags="8"/><list id="n" name="plain" xy="0,70" size="40,20"/></displayList></component>"#;
    fs::write(&file, original).unwrap();
    let mut ws = Workspace::editor(ws.project);
    open(&mut ws, "a1");
    ws.select_only(2);
    assert!(ws.save("pageController", "page").is_err());
    ws.select_only(0);
    assert!(ws.save("pageController", "gone").is_err());
    ws.save("pageController", "page").unwrap();
    ws.select_only(1);
    ws.save("pageController", "page").unwrap();
    ws.save("pageController", "").unwrap();
    ws.history(false).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), original);
    ws.change_controller("page", ControlEdit::Rename("tabs".into()))
        .unwrap();
    assert!(ws.change_controller("tabs", ControlEdit::Remove).is_err());
    ws.flush_tabs(&[0]).unwrap();
    ws.reload_active().unwrap();
    let saved = fs::read_to_string(&file).unwrap();
    assert_eq!(
        saved.matches("pageController=\"tabs\"").count(),
        2,
        "{saved}"
    );
}
#[test]
fn radial_image_history_and_reload() {
    let (dir, ws) = fixture();
    let file = dir.path().join("assets/Basic/Panel/A.xml");
    let source = r#"<component size="120,100"><displayList><image id="pic" name="pic" xy="0,0" size="20,20"/></displayList></component>"#;
    fs::write(&file, source).unwrap();
    let mut ws = Workspace::editor(ws.project);
    open(&mut ws, "a1");
    ws.select_only(0);
    assert!(ws.save("fillClockwise", "false").is_err());
    for (k, v) in [
        ("fillMethod", "radial360"),
        ("fillOrigin", "3"),
        ("fillClockwise", "false"),
        ("fillAmount", "0.25"),
    ] {
        ws.save(k, v).unwrap();
    }
    assert!(ws.save("fillOrigin", "4").is_err());
    assert!(ws.save("fillMethod", "vertical").is_err());
    assert_eq!(fs::read_to_string(&file).unwrap(), source);
    ws.flush_tabs(&[0]).unwrap();
    ws.reload_active().unwrap();
    let node = &ws.doc().unwrap().elements[0];
    assert_eq!(node.attrs["fillClockwise"], "false");
    assert_eq!(node.attrs["fillOrigin"], "3");
}
#[test]
fn image_style_history_and_validation() {
    let (dir, ws) = fixture();
    let file = dir.path().join("assets/Basic/Panel/A.xml");
    let source = r#"<component size="120,100"><displayList><image id="pic" name="pic" xy="0,0" size="20,20"/></displayList></component>"#;
    fs::write(&file, source).unwrap();
    let mut ws = Workspace::editor(ws.project);
    open(&mut ws, "a1");
    ws.select_only(0);
    for (k, v) in [
        ("flip", "bad"),
        ("fillMethod", "custom"),
        ("fillAmount", "0.5"),
    ] {
        assert!(ws.save(k, v).is_err());
    }
    for (k, v) in [
        ("flip", "both"),
        ("fillMethod", "horizontal"),
        ("fillOrigin", "1"),
        ("fillAmount", "0.25"),
    ] {
        ws.save(k, v).unwrap();
    }
    assert!(ws.save("fillAmount", "NaN").is_err());
    assert!(ws.save("fillOrigin", "2").is_err());
    for _ in 0..4 {
        ws.history(false).unwrap();
    }
    assert!(!ws.any_dirty());
    assert_eq!(fs::read_to_string(file).unwrap(), source);
}
#[test]
fn text_fields_are_validated_and_reversible() {
    let (dir, mut ws) = fixture();
    open(&mut ws, "a1");
    ws.select_only(0);
    let path = dir.path().join("assets/Basic/Panel/A.xml");
    let old = fs::read(&path).unwrap();
    for (key, value) in [
        ("align", "center"),
        ("vAlign", "middle"),
        ("letterSpacing", "2"),
        ("bold", "true"),
        ("color", "#AA334455"),
    ] {
        ws.save(key, value).unwrap();
        ws.history(false).unwrap();
        assert_eq!(fs::read(&path).unwrap(), old);
    }
    assert!(ws.save("align", "diagonal").is_err());
    assert!(ws.save("bold", "yes").is_err());
}
#[test]
fn resource_edits_preserve_ids_protect_refs_and_check_image_bounds() {
    let (dir, mut ws) = fixture();
    open(&mut ws, "a1");
    let dest = dir.path().join("assets/Basic/Arrow.png");
    image::RgbaImage::new(12, 8).save(&dest).unwrap();
    let i = ws.entries.iter().position(|e| e.id == "i1").unwrap();
    let original = ws.doc().unwrap().entry;
    assert!(ws.edit_resource(original, "移动资源", "/ui/").is_err());
    assert!(ws.edit_resource(i, "重命名资源", "../oops.png").is_err());
    assert!(ws.edit_resource(i, "移动资源", "/../bad/").is_err());
    ws.edit_resource(i, "重命名资源", "Badge.png").unwrap();
    let conflict = dir.path().join("assets/Basic/other/Badge.png");
    fs::create_dir_all(conflict.parent().unwrap()).unwrap();
    fs::write(&conflict, b"keep").unwrap();
    assert!(ws.edit_resource(i, "移动资源", "/other/").is_err());
    assert_eq!(fs::read(conflict).unwrap(), b"keep");
    assert!(dir.path().join("assets/Basic/Badge.png").is_file());
    ws.edit_resource(i, "移动资源", "/textures/").unwrap();
    assert_eq!(ws.entries[i].id, "i1");
    assert_eq!(ws.entries[i].path, "Basic/textures/Badge.png");
    let path = dir.path().join("assets/Basic/textures/Badge.png");
    assert!(path.is_file());
    for value in ["0,0,0,2", "9,0,4,3", "2147483647,0,1,1"] {
        assert!(ws.edit_resource(i, "图片缩放", value).is_err());
    }
    ws.edit_resource(i, "图片缩放", "2,1,6,4").unwrap();
    assert_eq!(
        ws.project
            .package("Basic")
            .unwrap()
            .resource_by_id("i1")
            .unwrap()
            .scale9,
        Some([2, 1, 6, 4])
    );
    ws.edit_resource(i, "图片缩放", "平铺").unwrap();
    let res = ws
        .project
        .package("Basic")
        .unwrap()
        .resource_by_id("i1")
        .unwrap();
    assert!(res.scale9.is_none());
    assert_eq!(res.scale.as_deref(), Some("tile"));
    fs::write(dir.path().join("assets/Basic/Panel/B.xml"),r#"<component size="80,80"><displayList><image id="t" src="i1" fileName="textures/Badge.png"/></displayList></component>"#).unwrap();
    open(&mut ws, "b1");
    assert!(ws.edit_resource(i, "重命名资源", "Other.png").is_err());
    assert!(path.is_file());
    ws.close();
    ws.edit_resource(i, "重命名资源", "Other.png").unwrap();
    let owner = dir.path().join("assets/Basic/Panel/B.xml");
    let xml = fs::read_to_string(&owner).unwrap();
    assert!(xml.contains(r#"src="i1" fileName="textures/Other.png""#));
    ws.edit_resource(i, "移动资源", "/ui/").unwrap();
    assert!(fs::read_to_string(owner).unwrap().contains("ui/Other.png"));
    assert_eq!(ws.doc().unwrap().entry, original);
}
#[test]
fn multi_resize_and_external_review() {
    let (dir, ws) = fixture();
    let file = dir.path().join("assets/Basic/Panel/A.xml");
    let base = r#"<component size="100,60"><displayList><graph id="a" xy="10,10" size="20,10"/><graph id="b" xy="40,20" size="10,20"/></displayList></component>"#;
    fs::write(&file, base).unwrap();
    let mut ws = Workspace::editor(ws.project);
    open(&mut ws, "a1");
    ws.select_only(0);
    ws.toggle_selection(1);
    let start = ws.begin_move(0).unwrap();
    ws.finish_transform(&start, [40, 30], [1, 1]).unwrap();
    let el = &ws.doc().unwrap().elements;
    assert_eq!(el[0].attrs["size"], "40,20");
    assert_eq!(el[1].attrs["xy"], "70,30");
    assert_eq!(el[1].attrs["size"], "20,40");
    assert!(ws.external_change().is_none());
    assert_eq!(fs::read_to_string(&file).unwrap(), base);
    ws.history(false).unwrap();
    assert!(!ws.any_dirty());
    ws.history(true).unwrap();
    fs::write(&file, base.replace("10,10", "15,15")).unwrap();
    assert!(ws.external_change().unwrap().1.contains("15,15"));
    assert!(ws.flush_tabs(&[0]).is_err());
    ws.reload_active().unwrap();
    assert_eq!(ws.doc().unwrap().elements[0].attrs["xy"], "15,15");
    assert!(ws.external_change().is_none());
}
#[test]
fn catalog_transfer_preserves_references_and_identity() {
    let (dir, mut ws) = fixture();
    let root = dir.path().join("assets/Basic");
    fs::write(root.join("Arrow.png"), b"sample").unwrap();
    ws.add_package("Other").unwrap();
    let target = ws.project.package("Other").unwrap().info.id.clone();
    ws.create_directory("Other", "/new/empty/").unwrap();
    assert!(ws.rows.iter().any(|row| row.key == "Other/new/empty"));
    let i = ws.entries.iter().position(|e| e.id == "i1").unwrap();
    let consumer = root.join("Panel/B.xml");
    let before = r#"<component size="90,70"><displayList><image id="t" src="i1" fileName="Arrow.png"/><loader id="u" url="ui://abcdefghi1"/><text id="v" text="ui://abcdefghi1"/></displayList></component>"#;
    fs::write(&consumer, before).unwrap();
    open(&mut ws, "b1");
    assert!(ws.edit_resource(i, "跨包移动", "Other/ui/").is_err());
    ws.close();
    assert_eq!(fs::read_to_string(&consumer).unwrap(), before);
    ws.edit_resource(i, "跨包移动", "Other/ui/").unwrap();
    let next = fs::read_to_string(&consumer).unwrap();
    assert!(
        next.contains(&format!("pkg=\"{target}\""))
            && next.contains(&format!("url=\"ui://{target}i1\""))
            && next.contains("text=\"ui://abcdefghi1\""),
        "{next}"
    );
    assert_eq!(ws.entries[i].path, "Other/ui/Arrow.png");
    let extra = dir.path().join("assets/Other/ui/unregistered.bin");
    fs::write(&extra, b"keep").unwrap();
    assert!(ws.edit_resource(i, "移动所在目录", "/icons/").is_err());
    assert_eq!(fs::read(&extra).unwrap(), b"keep");
    fs::rename(&extra, dir.path().join("unregistered.bin")).unwrap();
    ws.edit_resource(i, "移动所在目录", "/icons/").unwrap();
    assert_eq!(ws.entries[i].path, "Other/icons/Arrow.png");
    assert!(fs::read_to_string(&consumer)
        .unwrap()
        .contains("icons/Arrow.png"));
    assert!(ws.edit_resource(i, "移入回收站", "删除 Arrow.png").is_err());
    let conflict = dir.path().join("assets/Other/icons/Keep.png");
    fs::write(&conflict, b"keep").unwrap();
    assert!(ws.edit_resource(i, "复制资源", "Keep.png").is_err());
    assert_eq!(fs::read(conflict).unwrap(), b"keep");
    ws.edit_resource(i, "复制资源", "Copy.png").unwrap();
    let copy = ws
        .entries
        .iter()
        .position(|e| e.name == "Copy.png")
        .unwrap();
    assert!(ws.edit_resource(copy, "移入回收站", "删除").is_err());
    let image_id = ws.entries[i].id.clone();
    let original_copy_id = ws.entries[copy].id.clone();
    ws.edit_resource(copy, "移入回收站", "删除 Copy.png")
        .unwrap();
    assert!(!ws.entries.iter().any(|e| e.name == "Copy.png"));
    let backup = fs::read_dir(dir.path().join(".rea-trash"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    assert_eq!(
        fs::read(backup.join("original/Copy.png")).unwrap(),
        b"sample"
    );
    let token = ws
        .trash_entries()
        .into_iter()
        .find(|(_, path)| path == "Other/icons/Copy.png")
        .unwrap()
        .0;
    assert!(ws.recover_resource("../").is_err());
    let location = dir.path().join("assets/Other/icons/Copy.png");
    fs::write(&location, b"external").unwrap();
    assert!(ws.recover_resource(&token).is_err());
    assert_eq!(fs::read(&location).unwrap(), b"external");
    fs::rename(&location, dir.path().join("kept-copy.png")).unwrap();
    // Trash refresh rebuilds the catalogue; find the remaining image by persistent identity.
    let image = ws
        .entries
        .iter()
        .position(|entry| {
            entry.id == image_id && ws.project.packages[entry.package].info.dir == "Other"
        })
        .unwrap();
    ws.edit_resource(image, "复制资源", "Later.png").unwrap();
    let later = ws.entries.iter().find(|e| e.name == "Later.png").unwrap();
    assert_ne!(later.id, original_copy_id, "new copy reused a trashed ID");
    let restored = ws.recover_resource(&token).unwrap();
    assert_eq!(ws.entries[restored].name, "Copy.png");
    assert_eq!(ws.entries[restored].id, original_copy_id);
    assert!(ws.entries.iter().any(|e| e.name == "Later.png"));
    assert!(ws.recover_resource(&token).is_err());
    assert_eq!(fs::read(&location).unwrap(), b"sample");
    assert!(ws.trash_entries().is_empty());
}
#[test]
fn loader_source_options_history_save_and_reload() {
    let (dir, _) = fixture();
    image::RgbaImage::from_pixel(6, 9, image::Rgba([220, 90, 10, 255]))
        .save(dir.path().join("assets/Basic/Arrow.png"))
        .unwrap();
    let mut ws = Workspace::editor(
        Project::open(dir.path())
            .unwrap()
            .with_journal_dir(dir.path().join("logs")),
    );
    open(&mut ws, "a1");
    ws.insert(Insert::Loader, [4, 5]).unwrap();
    assert!(ws.loader_option("url", "ui://abcdefghabsent").is_err());
    ws.loader_option("url", "ui://abcdefghi1").unwrap();
    ws.loader_option("align", "center").unwrap();
    ws.loader_option("vAlign", "bottom").unwrap();
    ws.loader_option("fill", "scaleMatchWidth").unwrap();
    ws.loader_option("shrinkOnly", "true").unwrap();
    ws.history(false).unwrap();
    ws.history(true).unwrap();
    ws.flush_tabs(&[0]).unwrap();
    ws.reload_active().unwrap();
    let entry = ws
        .doc()
        .unwrap()
        .elements
        .iter()
        .find(|e| e.kind == "loader")
        .unwrap();
    assert_eq!(entry.attrs["url"], "ui://abcdefghi1");
    assert_eq!(entry.attrs["shrinkOnly"], "true");
    assert_eq!(entry.attrs["fill"], "scaleMatchWidth");
    assert_eq!(entry.attrs["align"], "center");
}
#[test]
fn branch_review_uses_ids_rechecks_both_files_and_undoes_as_one() {
    let (tmp, ws) = fixture();
    let main = tmp.path().join("assets/Basic/Panel/A.xml");
    let original = fs::read_to_string(&main).unwrap();
    ws.project.edit_branch("create", "winter", None).unwrap();
    let mut view = Workspace::editor(
        Project::open_branch(tmp.path(), Some("winter"))
            .unwrap()
            .with_journal_dir(tmp.path().join("logs")),
    );
    view.copy_to_branch("Basic", "a1").unwrap();
    let file = tmp.path().join("assets_winter/Basic/Panel/A.xml");
    let local = original
        .replace("原文", "冬季")
        .replace("1,2", "3,4")
        .replace("<graph name=", r#"<graph id="local" name="#);
    fs::write(&file, &local).unwrap();
    let updated = original.replace("<displayList>", r#"<displayList><graph id="new"/>"#);
    fs::write(&main, &updated).unwrap();
    open(&mut view, "a1");
    let plan = view.branch_review().unwrap();
    assert!(plan.rows.iter().any(|r| r.field == "仅主干"));
    assert!(plan.rows.iter().any(|r| r.field == "仅分支"));
    let picks = plan
        .rows
        .iter()
        .enumerate()
        .filter_map(|(i, r)| r.eligible.then_some(i))
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(picks.len(), 2);
    fs::write(&main, &original).unwrap();
    assert!(view.sync_branch_fields(&plan, &picks).is_err());
    fs::write(&main, &updated).unwrap();
    fs::write(&file, &original).unwrap();
    assert!(view.sync_branch_fields(&plan, &picks).is_err());
    fs::write(&file, &local).unwrap();
    view.sync_branch_fields(&plan, &picks).unwrap();
    assert_eq!(value(&view), "原文");
    assert_eq!(view.doc().unwrap().elements[0].attrs["xy"], "1,2");
    assert_eq!(fs::read_to_string(&file).unwrap(), local);
    view.history(false).unwrap();
    assert_eq!(value(&view), "冬季");
    assert!(!view.any_dirty());
    assert_eq!(fs::read_to_string(main).unwrap(), updated);
}
#[test]
fn branch_append_independent_leaves_and_undo_mixed_batch() {
    let (tmp, ws) = fixture();
    let main = tmp.path().join("assets/Basic/Panel/A.xml");
    let orig = fs::read_to_string(&main).unwrap();
    ws.project.edit_branch("create", "spring", None).unwrap();
    let mut view = Workspace::editor(
        Project::open_branch(tmp.path(), Some("spring"))
            .unwrap()
            .with_journal_dir(tmp.path().join("logs")),
    );
    view.copy_to_branch("Basic", "a1").unwrap();
    let file = tmp.path().join("assets_spring/Basic/Panel/A.xml");
    let source=orig.replace("原文","改文").replace("</displayList>",r#"<graph id="z" name="bg" xy="0,0" size="12,8" type="rect"/><text id="a" name="caption" xy="2,2" size="6,4" text="新"/><graph id="x" name="link" xy="2,2" size="6,4"><relation target="z" sidePair="left-left"/></graph><text id="y" name="fontRef" xy="2,2" size="6,4" font="ui://missing"/></displayList>"#);
    fs::write(&main, &source).unwrap();
    open(&mut view, "a1");
    let plan = view.branch_review().unwrap();
    let chosen = plan
        .rows
        .iter()
        .enumerate()
        .filter_map(|(i, r)| r.eligible.then_some(i))
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(chosen.len(), 3, "{:?}", plan.rows);
    assert!(view
        .sync_branch_fields(&plan, &(0..plan.rows.len()).collect())
        .is_err());
    assert!(!view.any_dirty());
    view.sync_branch_fields(&plan, &chosen).unwrap();
    let doc = view.doc().unwrap();
    let ids: Vec<_> = doc.elements.iter().map(|e| e.id.as_str()).collect();
    assert!(ids.ends_with(&["z", "a"]));
    assert_eq!(doc.undo.len(), 1);
    assert_eq!(fs::read_to_string(&file).unwrap(), orig);
    view.history(false).unwrap();
    assert!(!view.any_dirty());
    view.history(true).unwrap();
    view.flush_tabs(&[0]).unwrap();
    view.reload_active().unwrap();
    assert!(view
        .doc()
        .unwrap()
        .elements
        .iter()
        .any(|e| e.id == "a" && e.attrs["text"] == "新"));
    assert_eq!(fs::read_to_string(main).unwrap(), source);
}
#[test]
fn branch_buffer_history_registration_and_external_conflicts() {
    let (tmp, ws) = fixture();
    let main = tmp.path().join("assets/Basic/Panel/A.xml");
    let original = fs::read_to_string(&main).unwrap();
    ws.project.edit_branch("create", "winter", None).unwrap();
    let mut view = Workspace::editor(
        Project::open_branch(tmp.path(), Some("winter"))
            .unwrap()
            .with_journal_dir(tmp.path().join("branch-logs")),
    );
    open(&mut view, "a1");
    assert!(!view.writable());
    view.select_only(0);
    assert!(view.save("text", "blocked").is_err());
    view.close();
    view.copy_to_branch("Basic", "a1").unwrap();
    open(&mut view, "a1");
    assert!(view.writable());
    let file = tmp.path().join("assets_winter/Basic/Panel/A.xml");
    let registry = tmp.path().join("assets_winter/Basic/package_branch.xml");
    view.select_only(0);
    view.save("text", "winter title").unwrap();
    assert!(view.any_dirty());
    assert_eq!(fs::read_to_string(&file).unwrap(), original);
    view.history(false).unwrap();
    assert!(!view.any_dirty());
    view.history(true).unwrap();
    let old = fs::read_to_string(&registry).unwrap();
    let branch_id = view
        .project
        .package("Basic")
        .unwrap()
        .resource_by_id("a1")
        .unwrap()
        .branch_id
        .clone()
        .unwrap();
    let changed = old.replace(&format!("id=\"{branch_id}\""), "id=\"otherid\"");
    assert_ne!(old, changed);
    fs::write(&registry, changed).unwrap();
    assert!(view.flush_tabs(&[0]).is_err());
    assert!(view.any_dirty());
    fs::write(&registry, &old).unwrap();
    let external = format!("{original}\n");
    fs::write(&file, &external).unwrap();
    assert!(view.flush_tabs(&[0]).is_err());
    assert_eq!(fs::read_to_string(&file).unwrap(), external);
    assert!(view.any_dirty());
    fs::write(&file, &original).unwrap();
    view.flush_tabs(&[0]).unwrap();
    assert!(fs::read_to_string(&file).unwrap().contains("winter title"));
    assert!(!view.branch_lines("Basic", "a1").unwrap().is_empty());
    view.history(false).unwrap();
    view.flush_tabs(&[0]).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), original);
    assert_eq!(fs::read_to_string(&main).unwrap(), original);
}
#[test]
fn nonlinear_yoyo_matches_sdk_samples() {
    let (dir, mut ws) = fixture();
    let file = dir.path().join("assets/Basic/Panel/A.xml");
    let mut xml = String::from(
        r#"<component size="80,40"><displayList><graph id="g" type="rect" size="10,10"/></displayList>"#,
    );
    for ease in ["QuadIn", "SineInOut", "QuartOut"] {
        xml.push_str(&format!(r#"<transition name="{ease}" fps="8"><item type="Alpha" target="g" time="0" tween="true" duration="8" repeat="1" yoyo="true" ease="{ease}" startValue="0" endValue="1"/></transition>"#));
    }
    xml.push_str("</component>");
    fs::write(file, xml).unwrap();
    open(&mut ws, "a1");
    let base = ws.doc().unwrap().motion_snapshot(&ws).unwrap();
    let clips = fgui_render::Transition::read(&base);
    assert_eq!(clips.len(), 3);
    // Captured with GTweener.seek(frame / 8) in the local FairyGUI SDK.
    let reference = [
        [
            0.0, 0.015625, 0.0625, 0.140625, 0.25, 0.390625, 0.5625, 0.765625, 1.0, 0.765625,
            0.5625, 0.390625, 0.25, 0.140625, 0.0625, 0.015625, 0.0,
        ],
        [
            0.0,
            0.03806023374435663,
            0.1464466094067262,
            0.3086582838174551,
            0.49999999999999994,
            0.6913417161825448,
            0.8535533905932737,
            0.9619397662556434,
            1.0,
            0.9619397662556434,
            0.8535533905932737,
            0.6913417161825448,
            0.49999999999999994,
            0.3086582838174551,
            0.1464466094067262,
            0.03806023374435663,
            0.0,
        ],
        [
            0.0,
            0.413818359375,
            0.68359375,
            0.847412109375,
            0.9375,
            0.980224609375,
            0.99609375,
            0.999755859375,
            1.0,
            0.999755859375,
            0.99609375,
            0.980224609375,
            0.9375,
            0.847412109375,
            0.68359375,
            0.413818359375,
            0.0,
        ],
    ];
    for (clip, values) in clips.iter().zip(reference) {
        for (i, expected) in values.into_iter().enumerate() {
            let frame = clip.sample(&base, i as f64);
            let graph = frame
                .doc
                .root
                .elems()
                .next()
                .unwrap()
                .elems()
                .next()
                .unwrap();
            let alpha = graph.attr("alpha").unwrap().parse::<f64>().unwrap();
            assert!(
                (alpha - expected).abs() < 1e-12,
                "{} at {i}: {alpha} vs {expected}",
                clip.name
            );
        }
    }
}
#[test]
fn sdk_tweener_xy_alpha_color_yoyo_frame_reference() {
    let (dir, mut ws) = fixture();
    let file = dir.path().join("assets/Basic/Panel/A.xml");
    let mut xml = String::from(
        r##"<component size="120,80"><displayList><graph id="g" type="rect" size="10,10" xy="0,0" fillColor="#143cb4"/></displayList>"##,
    );
    for rev in [false, true] {
        xml.push_str(&format!(r#"<transition name="run{rev}" fps="8">"#));
        for (kind, a, b) in [
            ("XY", "10,5", "90,45"),
            ("Alpha", "0", "1"),
            ("Color", "#143cb4", "#b46414"),
        ] {
            let (start, end) = if rev { (b, a) } else { (a, b) };
            xml.push_str(&format!(r#"<item type="{kind}" target="g" time="0" tween="true" duration="8" repeat="1" yoyo="true" ease="Linear" startValue="{start}" endValue="{end}"/>"#));
        }
        xml.push_str("</transition>");
    }
    xml.push_str("</component>");
    fs::write(file, xml).unwrap();
    open(&mut ws, "a1");
    let base = ws.doc().unwrap().motion_snapshot(&ws).unwrap();
    let clips = fgui_render::Transition::read(&base);
    // FairyGUI GTweener.seek at 1/8 s intervals. Linear yoyo retraces the same nine values.
    let frames = [
        (10, 5, 0., 20, 60, 180),
        (20, 10, 0.125, 40, 65, 160),
        (30, 15, 0.25, 60, 70, 140),
        (40, 20, 0.375, 80, 75, 120),
        (50, 25, 0.5, 100, 80, 100),
        (60, 30, 0.625, 120, 85, 80),
        (70, 35, 0.75, 140, 90, 60),
        (80, 40, 0.875, 160, 95, 40),
        (90, 45, 1., 180, 100, 20),
    ];
    assert_eq!(clips.len(), 2);
    for (i, clip) in clips.iter().enumerate() {
        for frame in 0..=16usize {
            let index = frame.abs_diff(8);
            let (x, y, alpha, r, g, b) = frames[if i == 0 { 8 - index } else { index }];
            let sample = clip.sample(&base, frame as f64);
            let graph = sample
                .doc
                .root
                .elems()
                .find(|e| e.name == "displayList")
                .unwrap()
                .elems()
                .next()
                .unwrap();
            assert_eq!(graph.attr("xy").unwrap(), format!("{x},{y}"));
            assert_eq!(graph.attr("alpha").unwrap().parse::<f64>().unwrap(), alpha);
            assert_eq!(
                graph.attr("fillColor").unwrap(),
                format!("#ff{r:02x}{g:02x}{b:02x}")
            );
            assert_eq!(frame as f64 >= clip.duration && !clip.looping, frame == 16);
        }
    }
}
#[test]
#[ignore = "requires isolated project from gpui_parity_publish.py"]
fn parity_basic_publish_probe() {
    let root = std::path::PathBuf::from(std::env::var_os("REA_PARITY_PUBLISH").unwrap());
    let parent = root.join("samples");
    fs::create_dir(&parent).unwrap();
    let pkg = if root.join("builder-mode").is_file() {
        "Builder"
    } else {
        "Basic"
    };
    let full = publish_package(&root, pkg, &parent).unwrap();
    fs::rename(full, parent.join("full")).unwrap();
    let atlas = parent.join(format!("full/{pkg}_atlas0.png"));
    let before = fs::metadata(&atlas).unwrap().modified().unwrap();
    let bytes = fs::read(&atlas).unwrap();
    let desc = publish_definition(&root, pkg, &parent).unwrap();
    fs::rename(desc, parent.join("desc")).unwrap();
    if pkg == "Builder" {
        for mode in ["full", "desc"] {
            let code = parent.join(mode).join("code/Builder");
            let panel = fs::read_to_string(code.join("UI_ProjectSettings_adaptation.cs")).unwrap();
            assert!(panel.contains("public Controller m_scaleMode;"));
            assert!(panel.contains("public GComboBox m_scaleMode_2;"));
            let image = fs::read_to_string(code.join("UI_ImagePropsPanel.cs")).unwrap();
            assert!(image.contains("public GButton m_color;"));
        }
    }
    assert_eq!(before, fs::metadata(&atlas).unwrap().modified().unwrap());
    assert_eq!(bytes, fs::read(atlas).unwrap());
    if root.join("rename-mode").is_file() {
        Project::open(&root)
            .unwrap()
            .rename_resource("Basic", "wqe79a", "XYRenamed.xml")
            .unwrap();
        let renamed = publish_package(&root, "Basic", &parent).unwrap();
        fs::rename(renamed, parent.join("renamed")).unwrap();
    }
    fs::write(parent.join("complete"), "atlas unchanged").unwrap();
}

#[test]
#[ignore = "requires canonical UI and matching official PublishHandler output"]
fn p1_official_ui_packages() {
    let project = std::path::PathBuf::from(std::env::var_os("FGUI_UI").unwrap());
    let reference = std::path::PathBuf::from(std::env::var_os("REA_P1_REFERENCE").unwrap());
    let tmp = tempfile::tempdir().unwrap();
    // A non-square rotated sprite exercises the packed-vs-original width convention.
    let mut rotated = 0;
    for full in [true, false] {
        let all = publish_all(&project, tmp.path(), full).unwrap();
        for pkg in ["Basic", "Builder"] {
            let single = if full {
                publish_package(&project, pkg, tmp.path())
            } else {
                publish_definition(&project, pkg, tmp.path())
            }
            .unwrap();
            let definition = if reference.join(format!("{pkg}.bytes")).is_file() {
                format!("{pkg}.bytes")
            } else {
                format!("{pkg}_fui.bytes")
            };
            for out in [&all, &single] {
                let files = |dir: &std::path::Path| {
                    fs::read_dir(dir)
                        .unwrap()
                        .map(|s| s.unwrap().file_name().into_string().unwrap())
                        .filter(|s| {
                            s.starts_with(&format!("{pkg}_")) || s == &format!("{pkg}.bytes")
                        })
                        .collect::<std::collections::BTreeSet<_>>()
                };
                let actual = files(out);
                let expected = if full {
                    files(&reference)
                } else {
                    std::collections::BTreeSet::from([definition.clone()])
                };
                assert_eq!(actual, expected);
                for name in actual {
                    let a = out.join(&name);
                    let b = reference.join(&name);
                    if name.ends_with(".png") {
                        let a = image::open(a).unwrap().to_rgba8();
                        let b = image::open(b).unwrap().to_rgba8();
                        assert_eq!(a.dimensions(), b.dimensions(), "{name}");
                        assert_eq!(
                            a.pixels().zip(b.pixels()).filter(|(x, y)| x != y).count(),
                            0,
                            "{name}"
                        );
                    } else {
                        let a = fs::read(a).unwrap();
                        let b = fs::read(b).unwrap();
                        if full && out == &all {
                            let package = fgui_publish::decode::decode(&b).unwrap();
                            let count = package
                                .sprites
                                .iter()
                                .filter(|s| s.rotated && s.rect[2] != s.rect[3])
                                .count();
                            println!("{name}: {count} rotated non-square sprites");
                            rotated += count;
                        }
                        assert!(
                            a == b,
                            "{name}: {} vs {} bytes first diff {:?}",
                            a.len(),
                            b.len(),
                            a.iter().zip(&b).position(|(x, y)| x != y)
                        );
                    }
                }
            }
        }
    }
    assert!(rotated > 0, "canonical reference did not exercise rotation");
}

#[test]
fn p1_branch_matches_official_definition_and_atlas() {
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../crates/fgui-publish/tests/fixtures/branch");
    let root = fixture.join("project");
    let work = tempfile::tempdir().unwrap();
    for only in [Some("Branch"), None] {
        for atlas in [true, false] {
            let out = publish_branch(&root, "dev", only, work.path(), atlas).unwrap();
            let bytes = fs::read(out.join("Branch_fui.bytes")).unwrap();
            let expected = fs::read(fixture.join("golden/merged.bytes")).unwrap();
            assert!(
                bytes == expected,
                "{} vs {} bytes, first difference {:?}",
                bytes.len(),
                expected.len(),
                bytes.iter().zip(&expected).position(|(a, b)| a != b)
            );
            let png = out.join("Branch_atlas0.png");
            assert_eq!(png.exists(), atlas);
            if atlas {
                assert_eq!(
                    image::open(png).unwrap().to_rgba8(),
                    image::open(fixture.join("golden/merged_atlas0.png"))
                        .unwrap()
                        .to_rgba8()
                );
            }
        }
    }
}

#[test]
fn separate_branch_official_outputs() {
    let fixtures = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../crates/fgui-publish/tests/fixtures");
    let tmp = tempfile::tempdir().unwrap();
    for (fixture, project, prefix, suffixes) in [
        ("branch", "project", "separate_", &["", "_dev"][..]),
        ("branch2", "", "", &["", "_dev", "_prod"][..]),
    ] {
        let dir = fixtures.join(fixture);
        let golden = dir.join("golden");
        for only in [None, Some("Branch")] {
            for atlas in [false, true] {
                let out = publish_separate(&dir.join(project), only, tmp.path(), atlas).unwrap();
                assert_eq!(
                    fs::read(out.join("Branch_fui.bytes")).unwrap(),
                    fs::read(golden.join("separate.bytes")).unwrap()
                );
                assert_eq!(
                    fs::read_dir(&out).unwrap().count(),
                    if atlas { suffixes.len() + 1 } else { 1 }
                );
                if atlas {
                    for suffix in suffixes {
                        let image = |p| image::open(p).unwrap().to_rgba8();
                        assert_eq!(
                            image(out.join(format!("Branch_atlas0{suffix}.png"))),
                            image(golden.join(format!("{prefix}atlas0{suffix}.png")))
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn active_branch_publishes_override_without_mutating_main() {
    let tmp = tempfile::tempdir().unwrap();
    fgui_model::createproject::create_project(tmp.path(), "Studio", "Unity").unwrap();
    let root = tmp.path().join("Studio");
    let mut ws = Workspace::new(
        Project::open(&root)
            .unwrap()
            .with_journal_dir(tmp.path().join("logs")),
    );
    ws.add_package("UI").unwrap();
    ws.create_in("UI", "/", "Card", None, [160, 90]).unwrap();
    let reg = root.join("assets/UI/package.xml");
    let xml = fs::read_to_string(&reg)
        .unwrap()
        .replace("<component ", "<component exported=\"true\" ");
    fs::write(reg, xml).unwrap();
    let main = Project::open(&root).unwrap();
    main.edit_branch("create", "winter", None).unwrap();
    let mut view = Workspace::editor(Project::open_branch(&root, Some("winter")).unwrap());
    let id = view
        .entries
        .iter()
        .find(|e| e.name == "Card.xml")
        .unwrap()
        .id
        .clone();
    let target = root.join("assets_winter/UI");
    fs::create_dir_all(&target).unwrap();
    let untracked = target.join("Card.xml");
    fs::write(&untracked, "keep").unwrap();
    assert!(view.copy_to_branch("UI", &id).is_err());
    assert_eq!(fs::read_to_string(&untracked).unwrap(), "keep");
    fs::rename(&untracked, target.join("unregistered.xml")).unwrap();
    view.copy_to_branch("UI", &id).unwrap();
    assert_eq!(
        fs::read_to_string(target.join("unregistered.xml")).unwrap(),
        "keep"
    );
    assert!(
        view.project
            .package("UI")
            .unwrap()
            .resource_by_id(&id)
            .unwrap()
            .branch_owned
    );
    assert!(view.copy_to_branch("UI", &id).is_err());
    let file = root.join("assets_winter/UI/Card.xml");
    let original = fs::read_to_string(&file).unwrap();
    fs::write(&file, original.replace("160,90", "208,96")).unwrap();
    assert!(!view.branch_lines("UI", &id).unwrap().is_empty());
    let branch = Workspace::editor(Project::open_branch(&root, Some("winter")).unwrap());
    assert!(branch
        .branch_comparison("UI", &id)
        .unwrap()
        .contains("首处差异"));
    branch.publish_plan("UI").unwrap();
    for (only, atlas) in [(Some("UI"), false), (None, true)] {
        let out = publish_branch(&root, "winter", only, tmp.path(), atlas).unwrap();
        let bytes = fs::read(out.join("UI_fui.bytes")).unwrap();
        let pkg = fgui_publish::decode::decode(&bytes).unwrap();
        let card = pkg.items.iter().find(|v| v.type_id == 3).unwrap();
        assert_eq!((card.width, card.height), (208, 96));
    }
    assert_eq!(
        fs::read_to_string(root.join("assets/UI/Card.xml")).unwrap(),
        original
    );
    fs::rename(&file, file.with_extension("backup")).unwrap();
    assert!(publish_branch(&root, "winter", None, tmp.path(), true).is_err());
    assert!(publish_branch(&root, "missing", None, tmp.path(), true).is_err());
}
#[test]
fn native_project_flow() {
    let t = tempfile::tempdir().unwrap();
    fgui_model::createproject::create_project(t.path(), "Studio", "Unity").unwrap();
    let root = t.path().join("Studio");
    let mut ws = Workspace::new(
        Project::open(&root)
            .unwrap()
            .with_journal_dir(t.path().join("logs")),
    );
    ws.add_package("UI").unwrap();
    assert!(ws
        .rows
        .iter()
        .any(|r| r.depth == 0 && r.label == "UI" && r.entry.is_none()));
    ws.create_in("UI", "/", "Card", None, [160, 90]).unwrap();
    let src = t.path().join("panel.png");
    image::RgbaImage::from_pixel(12, 8, image::Rgba([40, 120, 200, 255]))
        .save(&src)
        .unwrap();
    ws.import_asset("UI", src.clone()).unwrap();
    assert!(ws.import_asset("UI", src).is_err());
    assert_eq!(ws.current_package(), Some("UI"));
    assert_eq!(ws.entries[ws.doc().unwrap().entry].name, "Card.xml");
    let (root, dir) = ws.publish_plan("UI").unwrap();
    let sound = t.path().join("click.wav");
    let mut wav = b"RIFF".to_vec();
    wav.extend(38u32.to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16u32.to_le_bytes());
    wav.extend([1, 0, 1, 0]);
    wav.extend(8000u32.to_le_bytes());
    wav.extend(16000u32.to_le_bytes());
    wav.extend([2, 0, 16, 0]);
    wav.extend(b"data");
    wav.extend(2u32.to_le_bytes());
    wav.extend([0, 0]);
    fs::write(&sound, &wav).unwrap();
    ws.import_asset("UI", sound).unwrap();
    let registry = root.join("assets/UI/package.xml");
    let source = fs::read_to_string(&registry).unwrap();
    assert_eq!(source.matches("name=\"Card.xml\"").count(), 1);
    fs::write(
        &registry,
        source.replace("name=\"Card.xml\"", "name=\"Card.xml\" exported=\"true\""),
    )
    .unwrap();
    let card = root.join("assets/UI/Card.xml");
    let path_xml = r#"<component size="160,90"><displayList><graph id="g" type="rect" size="5,5" xy="10,5"/></displayList><transition name="arc"><item type="XY" target="g" tween="true" time="0" duration="8" startValue="10,5" endValue="90,5" path="2,0,0,0,80,80,80,0,2,80,0,0,0,0,0,0"/></transition></component>"#;
    fs::write(&card, path_xml).unwrap();
    let folder = publish_package(&root, &dir, t.path()).unwrap();
    let mut path_bytes = 2i32.to_be_bytes().to_vec();
    for point in [[0f32, 0., 0., 80., 80., 80.], [80., 0., 0., 0., 0., 0.]] {
        path_bytes.push(2);
        for value in point {
            path_bytes.extend(value.to_be_bytes());
        }
    }
    assert!(folder.join("UI_fui.bytes").is_file());
    assert!(folder.join("UI_atlas0.png").is_file());
    let bytes = fs::read(folder.join("UI_fui.bytes")).unwrap();
    let pkg = fgui_publish::parse(&bytes).unwrap();
    assert!(pkg.items.iter().any(|item| item.type_name == "image"));
    let decoded = fgui_publish::decode::decode(&bytes).unwrap();
    let card_item = decoded
        .items
        .iter()
        .find(|item| item.name.as_deref() == Some("Card"))
        .expect("导出组件 Card");
    assert!(
        card_item
            .raw_data
            .windows(path_bytes.len())
            .any(|w| w == path_bytes),
        "Card 动效缺少完整的路径控制点"
    );
    let file = format!(
        "UI_{}",
        decoded
            .items
            .iter()
            .find(|r| r.type_id == 2)
            .unwrap()
            .file
            .as_deref()
            .unwrap()
    );
    assert_eq!(fs::read(folder.join(&file)).unwrap(), wav);
    let all = publish_all(&root, t.path(), true).unwrap();
    assert_eq!(fs::read(all.join(&file)).unwrap(), wav);
    assert!(all.join("UI_fui.bytes").exists() && all.join("Package1_fui.bytes").exists());
    let single = publish_definition(&root, "UI", t.path()).unwrap();
    assert!(single.join("UI_fui.bytes").is_file());
    assert_eq!(fs::read_dir(single).unwrap().count(), 1);
    let defs = publish_all(&root, t.path(), false).unwrap();
    assert!(defs.join("UI_fui.bytes").exists() && !defs.join("UI_atlas0.png").exists());
    assert!(!defs.join(&file).exists());
}
#[test]
fn regular_graph_edit_render_and_undo() {
    let (dir, mut ws) = fixture();
    let file = dir.path().join("assets/Basic/Panel/A.xml");
    let xml = r#"<component size="40,40"><displayList><graph id="a" name="shape" xy="0,0" size="40,40" lineSize="0" type="rect"/></displayList></component>"#;
    fs::write(&file, xml).unwrap();
    open(&mut ws, "a1");
    ws.select_only(0);
    assert!(ws.save("sides", "5").is_err());
    ws.set_graph_shape("regular").unwrap();
    for (key, value) in [("sides", "2"), ("sides", "1025"), ("startAngle", "NaN")] {
        assert!(ws.save(key, value).is_err());
    }
    ws.save("sides", "4").unwrap();
    let render = |ws: &Workspace| {
        fgui_render::Renderer::default()
            .render(&ws.project, "Basic", "a1")
            .unwrap()
            .pixels
    };
    assert_eq!(render(&ws)[(20, 2)][0], 255);
    let square = fs::read(&file).unwrap();
    for invalid in [
        "1,1,1",
        "0.5,1,1,1,1",
        "1,NaN,0,1",
        "1,-0.1,1,1",
        "1,1,1,1.01",
    ] {
        assert!(ws.save("distances", invalid).is_err());
    }
    assert_eq!(fs::read(&file).unwrap(), square);
    ws.save("distances", "1,1,1,0.5").unwrap();
    assert_eq!(render(&ws)[(20, 2)][0], 32);
    assert!(ws.save("sides", "5").is_err());
    ws.save("distances", "").unwrap();
    assert!(!fs::read_to_string(&file).unwrap().contains("distances="));
    assert_eq!(render(&ws)[(20, 2)][0], 255);
    ws.save("sides", "5").unwrap();
    for _ in 0..3 {
        ws.history(false).unwrap();
    }
    assert_eq!(fs::read(&file).unwrap(), square);
    ws.save("startAngle", "45").unwrap();
    assert_eq!(render(&ws)[(20, 2)][0], 32);
    assert_eq!(render(&ws)[(20, 20)][0], 255);
    assert!(fs::read_to_string(&file)
        .unwrap()
        .contains(r#"startAngle="45""#));
    for _ in 0..3 {
        ws.history(false).unwrap();
    }
    assert_eq!(fs::read_to_string(file).unwrap(), xml);
}
#[test]
fn polygon_edit_preview_history_and_invalid_points() {
    let (dir, mut ws) = fixture();
    let path = dir.path().join("assets/Basic/Panel/A.xml");
    let source = r#"<component size="60,40"><displayList><graph id="a" name="shape" xy="5,5" size="40,20" lineSize="0" type="rect"/></displayList></component>"#;
    fs::write(&path, source).unwrap();
    open(&mut ws, "a1");
    ws.select_only(0);
    ws.set_graph_shape("polygon").unwrap();
    let points = ws.doc().unwrap().elements[0].attrs["points"].clone();
    assert_eq!(points, "20,0,40,20,0,20");
    let render = |ws: &Workspace| {
        fgui_render::Renderer::default()
            .render(&ws.project, "Basic", "a1")
            .unwrap()
            .pixels
    };
    let img = render(&ws);
    assert_eq!(img[(6, 6)][0], 32);
    assert_eq!(img[(25, 18)][0], 255);
    for invalid in [
        "1,2,3,4",
        "0,0,1,2,3,4,5",
        "0,0,NaN,2,1,4",
        "0,0,2,2,3,3",
        "0,0,2,0,2,99999999",
    ] {
        assert!(ws.save("points", invalid).is_err(), "{invalid}");
    }
    ws.save("points", "0,0,40,0,40,20,20,10,0,20").unwrap();
    let img = render(&ws);
    assert_eq!(img[(6, 6)][0], 255);
    assert_eq!(img[(25, 23)][0], 32);
    ws.history(false).unwrap();
    assert_eq!(ws.doc().unwrap().elements[0].attrs["points"], points);
    ws.history(false).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), source);
    ws.history(true).unwrap();
    assert_eq!(ws.doc().unwrap().elements[0].attrs["type"], "polygon");
}
#[test]
fn graph_corner_and_shape_roundtrip_affect_rendered_pixels() {
    let (dir, mut ws) = fixture();
    let path = dir.path().join("assets/Basic/Panel/A.xml");
    let xml = r#"<component size="40,20"><displayList><graph id="a" name="box" xy="0,0" size="40,20" lineSize="0" type="rect"/></displayList></component>"#;
    fs::write(&path, xml).unwrap();
    open(&mut ws, "a1");
    ws.select_only(0);
    let corners = |ws: &Workspace| {
        let frame = fgui_render::Renderer::default()
            .render(&ws.project, "Basic", "a1")
            .unwrap();
        [(0, 0), (39, 0), (0, 19), (39, 19)].map(|(x, y)| frame.pixels.get_pixel(x, y)[0])
    };
    assert_eq!(corners(&ws), [255; 4]);
    ws.save("corner", "8,0,8,0").unwrap();
    assert!(fs::read_to_string(&path)
        .unwrap()
        .contains(r#"corner="8,0,8,0""#));
    assert_eq!(corners(&ws), [32, 255, 32, 255]);
    assert!(ws.save("type", "polygon").is_err());
    ws.save("type", "eclipse").unwrap();
    assert_eq!(corners(&ws), [32; 4]);
    assert!(ws.save("corner", "4").is_err());
    ws.history(false).unwrap();
    assert_eq!(corners(&ws), [32, 255, 32, 255]);
    ws.history(false).unwrap();
    assert_eq!(fs::read_to_string(path).unwrap(), xml);
}
#[test]
fn native_property_defaults_and_locks() {
    let (dir, mut ws) = fixture();
    let path = dir.path().join("assets/Basic/Panel/A.xml");
    let source = r#"<component size="100,50"><displayList><graph id="a" name="box" xy="2,3" size="40,10" type="rect"/></displayList></component>"#;
    fs::write(&path, source).unwrap();
    open(&mut ws, "a1");
    ws.select_only(0);
    for (key, value) in [
        ("skew", "2,4"),
        ("alpha", "0.4"),
        ("lineSize", "2"),
        ("cornerRadius", "1,2,3,4"),
        ("fillColor", "#abcd00"),
    ] {
        ws.save(key, value).unwrap();
        assert_eq!(ws.doc().unwrap().elements[0].attrs[key], value);
        ws.history(false).unwrap();
        assert!(!ws.doc().unwrap().elements[0].attrs.contains_key(key));
        assert_eq!(fs::read_to_string(&path).unwrap(), source);
    }
    for (key, value) in [
        ("skew", "NaN,3"),
        ("alpha", "8"),
        ("cornerRadius", "-1"),
        ("fillColor", "#xyz"),
    ] {
        assert!(ws.save(key, value).is_err());
    }
    ws.toggle_layer(0, "visible").unwrap();
    ws.toggle_layer(0, "locked").unwrap();
    assert!(ws.save("alpha", "0.4").is_err());
    assert!(ws.toggle_layer(0, "visible").is_err());
    ws.history(false).unwrap();
    ws.history(false).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), source);
    ws.history(true).unwrap();
    assert_eq!(ws.doc().unwrap().elements[0].attrs["visible"], "false");
}
#[test]
fn create_component_preserves_resource_indices_and_history() {
    let (dir, mut ws) = fixture();
    open(&mut ws, "b1");
    open(&mut ws, "a1");
    ws.select_only(0);
    let old = ws
        .entries
        .iter()
        .map(|e| e.path.clone())
        .collect::<Vec<_>>();
    let path = dir.path().join("assets/Basic/Panel/A.xml");
    let source = fs::read(&path).unwrap();
    ws.save("text", "保留历史").unwrap();
    let first = ws.doc().unwrap().entry;
    for (idx, ext) in [
        None,
        Some("Button"),
        Some("ComboBox"),
        Some("Label"),
        Some("ProgressBar"),
        Some("Slider"),
    ]
    .into_iter()
    .enumerate()
    {
        let name = format!("A{idx}New");
        ws.create_sibling(&name, ext, [160, 30]).unwrap();
        let doc = ws.doc().unwrap();
        let added = doc.entry;
        assert_eq!(doc.root_size, "160,30");
        assert_eq!(ws.entries[added].path, format!("Basic/Panel/{name}.xml"));
        let body =
            fs::read_to_string(dir.path().join("assets").join(&ws.entries[added].path)).unwrap();
        if let Some(extension) = ext {
            assert!(body.contains(&format!("<{extension}/>")));
        }
        assert!(ws.create_sibling(&name, ext, [160, 30]).is_err());
        assert_eq!(ws.doc().unwrap().entry, added);
        ws.close();
        assert_eq!(ws.doc().unwrap().entry, first);
        for (i, path) in old.iter().enumerate() {
            assert_eq!(&ws.entries[i].path, path);
        }
    }
    ws.history(false).unwrap();
    assert_eq!(fs::read(&path).unwrap(), source);
    assert_eq!(ws.tabs.len(), 2);
    assert_eq!(ws.entries[ws.tabs[0].entry].id, "b1");
    assert!(ws.project.journal_dir.is_some());
    assert!(ws.create_sibling("../outside", None, [20, 20]).is_err());
}
#[test]
fn batch_rename_checks_final_names_order_and_history() {
    let (dir, _) = fixture();
    let path = dir.path().join("assets/Basic/Panel/A.xml");
    let xml = r#"<component size="180,80">
  <displayList>
    <graph id="a" name="slot_01" xy="90,10" size="20,20" type="rect"><relation target="" sidePair="left-left"/></graph>
    <graph id="b" name="slot_02" xy="10,10" size="20,20" type="rect"/>
    <graph id="c" name="slot_03" locked="true" xy="0,0" size="12,12" type="rect"/>
  </displayList>
</component>"#;
    fs::write(&path, xml).unwrap();
    let mut ws = Workspace::editor(Project::open(dir.path()).unwrap());
    open(&mut ws, "a1");
    let hits = fgui_render::Renderer::default()
        .render(&ws.project, "Basic", "a1")
        .unwrap()
        .hits;
    ws.select_only(0);
    ws.toggle_selection(1);
    let batch = ws.begin_rename_batch(&hits).unwrap();
    let fields = ["slot_", "", "1", "2"];
    assert_eq!(ws.finish_rename_batch(&batch, fields, false).unwrap(), 0);
    let conflict = ["slot_", "", "2", "2"];
    assert!(batch.preview(conflict, false).unwrap()[1].conflict);
    for invalid in [
        conflict,
        ["n", "", "4294967295", "3"],
        ["n", "", "0", "11"],
        [
            "n", "
", "1", "2",
        ],
    ] {
        assert!(ws.finish_rename_batch(&batch, invalid, false).is_err());
    }
    assert!(ws.doc().unwrap().undo.is_empty());
    assert!(!ws.any_dirty());
    ws.toggle_selection(2);
    assert!(ws.begin_rename_batch(&hits).is_err());
    assert!(ws.finish_rename_batch(&batch, fields, true).is_err());
    ws.toggle_selection(2);
    assert_eq!(ws.finish_rename_batch(&batch, fields, true).unwrap(), 2);
    let doc = ws.doc().unwrap();
    assert_eq!(doc.undo.len(), 1);
    assert_eq!(doc.layer_rows("slot_01"), vec![(1, 2)]);
    assert_eq!(doc.elements[0].name, "slot_02");
    assert_eq!(doc.elements[2].id, "b");
    assert_eq!(doc.elements[1].attrs["target"], "");
    ws.history(false).unwrap();
    assert!(!ws.any_dirty());
    assert_eq!(ws.doc().unwrap().elements[0].name, "slot_01");
    ws.history(true).unwrap();
    ws.flush_tabs(&[ws.active]).unwrap();
    let mut reopened = Workspace::editor(Project::open(dir.path()).unwrap());
    open(&mut reopened, "a1");
    assert_eq!(reopened.doc().unwrap().elements[2].name, "slot_01");
}
#[test]
fn filtered_layer_selection_and_rename_use_source_indices() {
    let (dir, mut ws) = fixture();
    let path = dir.path().join("assets/Basic/Panel/A.xml");
    let source = r#"<component size="130,60"><displayList><graph id="a" name="Other" xy="0,0"><relation target="" sidePair="width-width"/></graph><text id="b" name="Header" xy="2,1"/><graph id="c" name="Locked" xy="1,0" locked="true"/></displayList></component>"#;
    fs::write(&path, source).unwrap();
    open(&mut ws, "a1");
    ws.select_only(0);
    let rows = ws.doc().unwrap().layer_rows(" HEad ");
    assert_eq!(rows.len(), 1);
    let (display, i) = rows[0];
    assert_eq!(display, 1);
    assert_ne!(display, i);
    assert_eq!(ws.doc().unwrap().elements[i].id, "b");
    assert_eq!(ws.doc().unwrap().node, 0);
    ws.toggle_selection(display);
    assert!(ws.doc().unwrap().selected(i));
    assert!(ws.doc().unwrap().selected(0));
    assert!(ws.save("name", "Wrong").is_err());
    let (_, locked) = ws.doc().unwrap().layer_rows("locked")[0];
    ws.select_only(locked);
    assert!(ws.save("name", "Wrong").is_err());
    ws.select_only(i);
    assert_eq!(ws.renameable_layer(), Some("Header"));
    assert!(ws.save("name", "a\nb").is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), source);
    ws.save("name", "标题 & Header").unwrap();
    let after = fs::read_to_string(&path).unwrap();
    assert!(after.contains("标题 &amp; Header"));
    assert_eq!(ws.doc().unwrap().layer_rows("标题"), vec![(display, i)]);
    assert_eq!(ws.doc().unwrap().elements[i].id, "b");
    ws.history(false).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), source);
    ws.history(true).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), after);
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
    assert!(!ws.finish_transform(&drag, [0, 0], [0, 0]).unwrap());
    assert!(ws.doc().unwrap().undo.is_empty());
    assert!(ws.finish_transform(&drag, [-12, 7], [0, 0]).unwrap());
    assert_eq!(ws.doc().unwrap().undo.len(), 1);
    assert!(fs::read_to_string(&path).unwrap().contains("xy=\"-2,12\""));
    assert!(ws.finish_transform(&drag, [5, 2], [0, 0]).is_err());
    ws.history(false).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), xml);
    ws.history(true).unwrap();
    assert_eq!(ws.doc().unwrap().elements[1].attrs["xy"], "-2,12");
    let drag = ws.begin_move(1).unwrap();
    open(&mut ws, "b1");
    assert!(ws.finish_transform(&drag, [5, 2], [0, 0]).is_err());
    open(&mut ws, "a1");
    fs::write(&path, xml).unwrap();
    assert!(ws.finish_transform(&drag, [5, 2], [0, 0]).is_err());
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
    assert!(ws.finish_transform(&drag, [100000, 0], [0, 0]).is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), xml);
    assert!(ws.finish_transform(&drag, [-1, 2], [0, 0]).unwrap());
    assert_eq!(ws.doc().unwrap().elements[selected].attrs["xy"], "1.5,5.5");
}
#[test]
fn live_group_preview_is_transient_and_commits_one_undo() {
    let (dir, mut ws) = fixture();
    let path = dir.path().join("assets/Basic/Panel/A.xml");
    let xml = r##"<component size="120,80"><displayList><graph id="a" xy="10,10" size="20,20" type="rect" lineSize="0" fillColor="#ff0000"/><graph id="b" xy="50,10" size="20,20" type="rect" lineSize="0" fillColor="#00ff00"/><graph id="c" xy="80,10" size="20,20" type="rect" locked="true"/></displayList></component>"##;
    fs::write(&path, xml).unwrap();
    open(&mut ws, "a1");
    ws.begin_move(0).unwrap();
    ws.toggle_selection(1);
    let drag = ws.begin_move(0).unwrap();
    let edits = drag.changes([7, 4], [0, 0]).unwrap();
    let f = fgui_render::Renderer::default()
        .render_preview(&ws.project, "Basic", "a1", &edits)
        .unwrap();
    assert_eq!(f.hits.rect(0), Some([17, 14, 20, 20]));
    assert_eq!(f.pixels[(12, 15)].0, [32, 32, 32, 255]);
    assert_eq!(f.pixels[(74, 15)].0, [0, 255, 0, 255]);
    assert_eq!(fs::read_to_string(&path).unwrap(), xml);
    assert!(ws.finish_transform(&drag, [7, 4], [0, 0]).unwrap());
    assert_eq!(ws.doc().unwrap().undo.len(), 1);
    ws.history(false).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), xml);
    ws.history(true).unwrap();
    assert_eq!(ws.doc().unwrap().elements[1].attrs["xy"], "57,14");
    ws.toggle_selection(2);
    assert!(ws.begin_move(0).is_err());
    ws.select_only(0);
    let drag = ws.begin_move(0).unwrap();
    ws.finish_transform(&drag, [5, -6], [-1, -1]).unwrap();
    let a = &ws.doc().unwrap().elements[0].attrs;
    assert_eq!(a["size"], "15,26");
    assert_eq!(a["xy"], "22,8");
    ws.history(false).unwrap();
    assert_eq!(ws.doc().unwrap().elements[0].attrs["size"], "20,20");
}
#[test]
fn resize_handles_keep_the_opposite_edge_and_limit_crossing() {
    let (dir, mut ws) = fixture();
    let path = dir.path().join("assets/Basic/Panel/A.xml");
    let xml = r#"<component size="100,80"><displayList><graph id="a" xy="20,20" size="40,30" type="rect"/><graph id="b" xy="10,10" size="20,20"><gearSize controller="p"/></graph></displayList></component>"#;
    fs::write(&path, xml).unwrap();
    open(&mut ws, "a1");
    let drag = ws.begin_move(0).unwrap();
    let mut r = fgui_render::Renderer::default();
    for (edge, want) in [
        ([-1, -1], [25, 24, 35, 26]),
        ([0, -1], [20, 24, 40, 26]),
        ([1, -1], [20, 24, 45, 26]),
        ([-1, 0], [25, 20, 35, 30]),
        ([1, 0], [20, 20, 45, 30]),
        ([-1, 1], [25, 20, 35, 34]),
        ([0, 1], [20, 20, 40, 34]),
        ([1, 1], [20, 20, 45, 34]),
    ] {
        let ops = drag.changes([5, 4], edge).unwrap();
        let frame = r.render_preview(&ws.project, "Basic", "a1", &ops).unwrap();
        assert_eq!(frame.hits.rect(0), Some(want), "{edge:?}");
    }
    let ops = drag.changes([60, 80], [-1, -1]).unwrap();
    assert_eq!(ops[0].attrs["xy"], "59,49");
    assert_eq!(ops[0].attrs["size"], "1,1");
    let drag = ws.begin_move(1).unwrap();
    assert!(ws.finish_transform(&drag, [2, 2], [1, 1]).is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), xml);
}
#[test]
fn split_library_keeps_direct_files_and_reveals_folded_targets() {
    let (_dir, mut ws) = fixture();
    open(&mut ws, "a1");
    let a = ws.doc().unwrap().entry;
    ws.set_split_library(true);
    let split = ws.split_library.as_ref().unwrap();
    assert_eq!(split.folder, "Basic/Panel");
    assert_eq!(
        split
            .files
            .iter()
            .map(|&i| ws.entries[i].id.as_str())
            .collect::<Vec<_>>(),
        ["a1", "b1"]
    );
    ws.filter("Arrow.png");
    ws.filter("");
    assert_eq!(ws.split_library.as_ref().unwrap().folder, "Basic/Panel");
    ws.choose_folder("Basic");
    let split = ws.split_library.as_ref().unwrap();
    assert_eq!(split.files.len(), 1);
    assert_eq!(ws.entries[split.files[0]].id, "i1");
    ws.fold_library(None);
    assert_eq!(ws.split_library.as_ref().unwrap().folders.len(), 1);
    ws.fold_library(Some(a)).unwrap();
    let split = ws.split_library.as_ref().unwrap();
    assert_eq!(split.files[0], a);
    assert_eq!(ws.rows[split.folders[1]].key, split.folder);
    ws.add_package("Basic2").unwrap();
    ws.scope_library(Some("Basic2".into()));
    let split = ws.split_library.as_ref().unwrap();
    assert_eq!(split.folder, "Basic2");
    assert!(split.files.is_empty());
    ws.set_split_library(false);
    assert!(ws.split_library.is_none());
    assert_eq!(ws.doc().unwrap().entry, a);
}
#[test]
fn package_scope_keeps_empty_packages_and_locate_reveals_other_packages() {
    let (_dir, mut ws) = fixture();
    ws.add_package("Basic2").unwrap();
    ws.scope_library(Some("Basic2".into()));
    assert_eq!(ws.rows.len(), 1);
    assert_eq!(ws.rows[0].key, "Basic2");
    let i = ws.entries.iter().position(|e| e.id == "a1").unwrap();
    let row = ws.fold_library(Some(i)).unwrap();
    assert_eq!(ws.rows[row].entry, Some(i));
    assert!(ws.library_package.is_none());
    ws.scope_library(Some("Basic".into()));
    assert!(!ws.rows.iter().any(|r| r.key == "Basic2"));
}
#[test]
fn same_size_and_grid_one_step() {
    let (dir, mut ws) = fixture();
    let path = dir.path().join("assets/Basic/Panel/A.xml");
    let xml = r#"<component size="140,80"><displayList><graph id="a" xy="5,5" size="10,10" type="rect"/><graph id="b" xy="35,20" size="20,12" type="rect"/><graph id="c" xy="95,30" size="10,16" type="rect"/></displayList></component>"#;
    fs::write(&path, xml).unwrap();
    open(&mut ws, "a1");
    let mut renderer = fgui_render::Renderer::default();
    let frame = renderer.render(&ws.project, "Basic", "a1").unwrap();
    for action in [Layout::SameSize(0), Layout::SameSize(1), Layout::Grid] {
        ws.marquee(&frame.hits, [120., 60.], [0., 0.], false);
        let doc = ws.doc().unwrap();
        let target = doc.elements[doc.node].attrs["size"].clone();
        ws.arrange(&frame.hits, action).unwrap();
        let doc = ws.doc().unwrap();
        assert_eq!(doc.undo.len(), 1);
        if let Layout::SameSize(axis) = action {
            for e in &doc.elements {
                assert_eq!(
                    pair(&e.attrs["size"]).unwrap()[axis],
                    pair(&target).unwrap()[axis]
                );
            }
        } else {
            assert_eq!(doc.elements[1].attrs["xy"], "25,5");
            assert_eq!(doc.elements[2].attrs["xy"], "5,21");
        }
        ws.history(false).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), xml);
    }
}
#[test]
fn clipboard_edit_menu_scope() {
    let (_dir, mut ws) = p0_panel(
        r##"<component size="200,120"><displayList>
<graph id="n1" name="first" xy="10,10" size="20,20" type="rect" fillColor="#ffffff"/>
<graph id="n2" name="second" xy="50,30" size="40,20" type="rect" fillColor="#ffffff"/>
<graph id="n3" name="locked" xy="120,10" size="20,20" type="rect" locked="true"/>
<graph id="n4" name="hidden" xy="150,10" size="20,20" type="rect" visible="false"/>
<graph id="n5" name="memberA" xy="15,80" size="10,10" type="rect" group="n7"/>
<graph id="n6" name="memberB" xy="45,80" size="10,10" type="rect" group="n7"/>
<group id="n7" name="pair" xy="15,80" size="40,10"/></displayList></component>"##,
    );
    let hits = fgui_render::Renderer::default()
        .render(&ws.project, "Basic", "a1")
        .unwrap()
        .hits;
    ws.select_canvas_all(&hits);
    assert_eq!(ws.doc().unwrap().selection(), [0, 1, 2, 3, 6]);
    assert!(ws.remove_selected().is_err());
    assert!(!ws.any_dirty());
    ws.select_only(1);
    ws.toggle_selection(0);
    ws.copy_selection().unwrap();
    for base in [7, 9] {
        ws.paste_at_view([106., 66.]).unwrap();
        let doc = ws.doc().unwrap();
        assert_eq!(doc.selection(), [base, base + 1]);
        assert_eq!(doc.elements[base].attrs["xy"], "66,46");
        assert_eq!(doc.elements[base + 1].attrs["xy"], "106,66");
    }
    ws.history(false).unwrap();
    ws.history(false).unwrap();
    assert!(!ws.any_dirty());
    ws.enter_group(6).unwrap();
    ws.select_canvas_all(&hits);
    assert_eq!(ws.doc().unwrap().selection(), [4, 5]);
}
#[test]
fn clipboard_inherited_size_falls_back_to_original_position() {
    let (_dir, mut ws) = p0_panel(
        r#"<component size="200,120"><displayList><component id="x" src="b1" xy="24,19"/></displayList></component>"#,
    );
    ws.select_only(0);
    ws.copy_selection().unwrap();
    assert!(ws.paste_centered([106., 66.]).is_err());
    assert!(!ws.any_dirty());
    ws.paste_at_view([106., 66.]).unwrap();
    assert_eq!(ws.doc().unwrap().elements[1].attrs["xy"], "24,19");
}
#[test]
fn clipboard_official_geometry() {
    let (_dir, mut ws) = p0_panel(
        r##"<component size="200,120"><displayList>
<graph id="n1" name="first" xy="10,10" size="20,20" type="rect" fillColor="#ffffff"/>
<graph id="n2" name="second" xy="50,30" size="40,20" type="rect" fillColor="#ffffff"/>
<graph id="n3" name="locked" xy="120,10" size="20,20" type="rect" locked="true"/>
<graph id="n4" name="hidden" xy="150,10" size="20,20" type="rect" visible="false"/>
</displayList></component>"##,
    );
    ws.select_only(1);
    ws.toggle_selection(0);
    ws.copy_selection().unwrap();
    assert!(ws.paste_centered([70000., 66.]).is_err());
    assert_eq!(ws.doc().unwrap().elements.len(), 4);
    ws.paste_centered([106., 66.]).unwrap();
    let doc = ws.doc().unwrap();
    assert_eq!(doc.selection(), [4, 5]);
    assert_eq!(doc.elements[4].attrs["xy"], "66,46");
    assert_eq!(doc.elements[5].attrs["xy"], "106,66");
    ws.history(false).unwrap();
    assert_eq!(ws.doc().unwrap().elements.len(), 4);
}
#[test]
fn marquee_layout_keyboard_and_clipboard_round_trip() {
    let (dir, mut ws) = fixture();
    let path = dir.path().join("assets/Basic/Panel/A.xml");
    let xml = r#"<component size="140,80"><displayList><graph id="a" name="box" xy="5,5" size="10,10" type="rect"/><graph id="b" xy="35,20" size="20,10" type="rect"><relation target="a" sidePair="left-right"/></graph><graph id="c" xy="95,30" size="10,10" type="rect"/></displayList></component>"#;
    fs::write(&path, xml).unwrap();
    open(&mut ws, "a1");
    let mut renderer = fgui_render::Renderer::default();
    let frame = renderer.render(&ws.project, "Basic", "a1").unwrap();
    ws.marquee(&frame.hits, [108., 45.], [2., 2.], false);
    assert_eq!(ws.doc().unwrap().selection(), vec![0, 1, 2]);
    ws.arrange(&frame.hits, Layout::Distribute(0)).unwrap();
    assert_eq!(ws.doc().unwrap().elements[1].attrs["xy"], "45,20");
    ws.arrange(&frame.hits, Layout::Align(1, 0)).unwrap();
    assert_eq!(ws.doc().unwrap().elements[1].attrs["xy"], "45,5");
    ws.nudge([1, -10]).unwrap();
    assert_eq!(ws.doc().unwrap().elements[0].attrs["xy"], "6,-5");
    ws.copy_selection().unwrap();
    ws.paste().unwrap();
    assert_eq!(ws.doc().unwrap().selection().len(), 3);
    assert_eq!(ws.doc().unwrap().undo.len(), 4);
    let after = fs::read_to_string(&path).unwrap();
    let rows = &ws.doc().unwrap().elements;
    assert_eq!(rows.len(), 8);
    assert_ne!(rows[4].id, "a");
    assert_eq!(rows[6].attrs["target"], rows[4].id);
    assert_eq!(rows[4].attrs["xy"], "16,5");
    ws.history(false).unwrap();
    assert_eq!(ws.doc().unwrap().elements.len(), 4);
    ws.history(true).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), after);
    for _ in 0..4 {
        ws.history(false).unwrap();
    }
    assert_eq!(fs::read_to_string(&path).unwrap(), xml);
}
#[test]
fn paste_conflict_preserves_external_bytes_and_history() {
    let (dir, mut ws) = fixture();
    open(&mut ws, "a1");
    ws.copy_selection().unwrap();
    open(&mut ws, "b1");
    let destination = dir.path().join("assets/Basic/Panel/B.xml");
    let before = fs::read_to_string(&destination).unwrap();
    ws.paste().unwrap();
    assert_eq!(ws.doc().unwrap().elements[2].attrs["xy"], "11,12");
    ws.history(false).unwrap();
    assert_eq!(fs::read_to_string(&destination).unwrap(), before);
    let external = before.replace("原文", "外部");
    fs::write(&destination, &external).unwrap();
    assert!(ws.paste_in_place().is_err());
    assert!(ws.doc().unwrap().undo.is_empty());
    assert_eq!(fs::read_to_string(&destination).unwrap(), external);
    open(&mut ws, "a1");
    let path = dir.path().join("assets/Basic/Panel/A.xml");
    let changed = fs::read_to_string(&path).unwrap().replace("原文", "外部");
    fs::write(&path, &changed).unwrap();
    assert!(ws.paste().is_err());
    assert!(ws.doc().unwrap().undo.is_empty());
    assert_eq!(fs::read_to_string(&path).unwrap(), changed);
}
#[test]
fn single_object_aligns_to_component_and_undo_restores_source() {
    let (dir, mut ws) = fixture();
    let file = dir.path().join("assets/Basic/Panel/A.xml");
    let xml = r#"<component size="120,80"><displayList><graph id="a" xy="7,13" size="20,10" type="rect"/></displayList></component>"#;
    fs::write(&file, xml).unwrap();
    open(&mut ws, "a1");
    ws.select_only(0);
    let frame = fgui_render::Renderer::default()
        .render(&ws.project, "Basic", "a1")
        .unwrap();
    assert!(ws.arrange(&frame.hits, Layout::Distribute(0)).is_err());
    assert_eq!(fs::read_to_string(&file).unwrap(), xml);
    for (axis, side, expected) in [
        (0, 0, "0,13"),
        (0, 1, "50,13"),
        (0, 2, "100,13"),
        (1, 0, "7,0"),
        (1, 1, "7,35"),
        (1, 2, "7,70"),
    ] {
        ws.arrange(&frame.hits, Layout::Align(axis, side)).unwrap();
        assert_eq!(ws.doc().unwrap().elements[0].attrs["xy"], expected);
        ws.history(false).unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), xml);
    }
}
#[test]
fn polygon_lock_and_axis_history() {
    let (dir, mut ws) = fixture();
    open(&mut ws, "a1");
    ws.insert(Insert::Graph, [0, 0]).unwrap();
    ws.set_graph_shape("polygon").unwrap();
    let path = dir.path().join("assets/Basic/Panel/A.xml");
    let original = fs::read(&path).unwrap();
    assert!(ws.toggle_vertex_lock().unwrap());
    assert!(ws.set_vertex_axis(0, 0, "15").is_err());
    assert!(ws.save("points", "0,0,3,1,4,2").is_err());
    assert_eq!(fs::read(&path).unwrap(), original);
    assert!(!ws.toggle_vertex_lock().unwrap());
    ws.set_vertex_axis(0, 0, "12.25").unwrap();
    let x = fs::read(&path).unwrap();
    ws.set_vertex_axis(0, 1, "-3.5").unwrap();
    assert!(fs::read_to_string(&path)
        .unwrap()
        .contains(r#"points="12.25,-3.5,"#));
    ws.history(false).unwrap();
    assert_eq!(fs::read(&path).unwrap(), x);
    ws.history(false).unwrap();
    assert_eq!(fs::read(path).unwrap(), original);
}
#[test]
fn loader3d_fields_and_precise_vertex_history() {
    let (_dir, mut ws) = fixture();
    open(&mut ws, "a1");
    ws.insert(Insert::Loader3D, [0, 0]).unwrap();
    for (key, value) in [
        ("frame", "-1"),
        ("color", "red"),
        ("url", "ui://abcdefghi1"),
        ("playing", "1"),
    ] {
        assert!(ws.loader_option(key, value).is_err());
    }
    for (key, value) in [
        ("frame", "14"),
        ("color", "#bb2266"),
        ("playing", "false"),
        ("loop", "false"),
        ("animationName", "walk"),
        ("skinName", "night"),
        ("align", "center"),
    ] {
        ws.loader_option(key, value).unwrap();
        let doc = ws.doc().unwrap();
        assert_eq!(doc.elements[doc.node].attrs[key], value);
    }
    ws.loader_option("skinName", "").unwrap();
    ws.history(false).unwrap();
    let doc = ws.doc().unwrap();
    assert_eq!(doc.elements[doc.node].attrs["skinName"], "night");
    ws.insert(Insert::Graph, [0, 0]).unwrap();
    ws.set_graph_shape("polygon").unwrap();
    assert!(ws.set_vertex_xy(4, "1,2").is_err());
    assert!(ws.set_vertex_xy(1, "nan,1").is_err());
    ws.set_vertex_xy(2, "3.5, 11").unwrap();
    let doc = ws.doc().unwrap();
    assert!(doc.elements[doc.node].attrs["points"].contains(",3.5,11,"));
}
#[test]
fn object_toolbar_insertions_round_trip() {
    let (dir, mut ws) = fixture();
    open(&mut ws, "a1");
    let file = dir.path().join("assets/Basic/Panel/A.xml");
    for (item, tag) in [
        (Insert::RichText, "richtext"),
        (Insert::InputText, "text"),
        (Insert::List, "list"),
        (Insert::Loader, "loader"),
        (Insert::Loader3D, "loader3D"),
    ] {
        let before = fs::read(&file).unwrap();
        let count = ws.doc().unwrap().elements.len();
        ws.insert(item, [7, 11]).unwrap();
        let doc = ws.doc().unwrap();
        let el = &doc.elements[doc.node];
        assert_eq!(el.kind, tag);
        if matches!(item, Insert::InputText) {
            assert_eq!(el.attrs["input"], "true");
        }
        assert_eq!(el.attrs["xy"], "7,11");
        assert_eq!(doc.elements.len(), count + 1);
        let after = fs::read(&file).unwrap();
        assert_ne!(before, after);
        ws.history(false).unwrap();
        assert_eq!(fs::read(&file).unwrap(), before);
        ws.history(true).unwrap();
        assert_eq!(fs::read(&file).unwrap(), after);
    }
}
#[test]
fn structure_round_trip_and_dependencies() {
    let (dir, mut ws) = fixture();
    open(&mut ws, "a1");
    let file = dir.path().join("assets/Basic/Panel/A.xml");
    let xml = fs::read(&file).unwrap();
    let entry = |ws: &Workspace, id: &str| ws.entries.iter().position(|e| e.id == id).unwrap();
    assert!(ws
        .insert(Insert::Resource(entry(&ws, "a1")), [1, 1])
        .is_err());
    ws.insert(Insert::Text, [12, 8]).unwrap();
    assert_eq!(ws.doc().unwrap().selection(), vec![2]);
    ws.insert(Insert::Graph, [21, 16]).unwrap();
    ws.insert(Insert::Resource(entry(&ws, "b1")), [17, 11])
        .unwrap();
    let doc = ws.doc().unwrap();
    assert_eq!(doc.elements[doc.node].attrs["src"], "b1");
    assert_eq!(doc.elements[doc.node].attrs["xy"], "17,11");
    ws.layer(false).unwrap();
    assert_eq!(ws.doc().unwrap().selection(), vec![3]);
    ws.layer(true).unwrap();
    assert_eq!(ws.doc().unwrap().selection(), vec![4]);
    ws.remove_selected().unwrap();
    assert_eq!(ws.doc().unwrap().elements.len(), 4);
    ws.history(false).unwrap();
    assert_eq!(ws.doc().unwrap().elements.len(), 5);
    ws.history(true).unwrap();
    for _ in 0..6 {
        ws.history(false).unwrap();
    }
    assert_eq!(fs::read(&file).unwrap(), xml);
}
#[test]
fn structure_rejects_referenced_and_locked_targets() {
    let (dir, mut ws) = fixture();
    let file = dir.path().join("assets/Basic/Panel/A.xml");
    let xml = r#"<component size="100,60"><displayList><graph id="a" xy="0,0"/><graph id="b" locked="true" xy="3,4"><relation target="a" sidePair="left-right"/></graph></displayList></component>"#;
    fs::write(&file, xml).unwrap();
    open(&mut ws, "a1");
    assert!(ws.remove_selected().is_err());
    ws.select_only(1);
    assert!(ws.layer(false).is_err());
    assert!(ws.remove_selected().is_err());
    assert_eq!(fs::read_to_string(file).unwrap(), xml);
}
#[test]
fn structure_image_cross_package_and_indirect_cycle() {
    let (dir, _ws) = fixture();
    let pkg = dir.path().join("assets/Basic");
    let foreign = dir.path().join("assets/Icons");
    fs::create_dir_all(&foreign).unwrap();
    fs::write(foreign.join("package.xml"),r#"<packageDescription id="ijklmnop"><resources><image id="icon" name="star.png" path="/"/></resources></packageDescription>"#).unwrap();
    image::RgbaImage::new(12, 16)
        .save(foreign.join("star.png"))
        .unwrap();
    fs::write(pkg.join("Panel/B.xml"),r#"<component size="50,50"><displayList><component id="kid" src="a1" xy="0,0"/></displayList></component>"#).unwrap();
    let mut ws = Workspace::new(
        Project::open(dir.path())
            .unwrap()
            .with_journal_dir(dir.path().join("logs")),
    );
    open(&mut ws, "a1");
    let idx = |id: &str| ws.entries.iter().position(|e| e.id == id).unwrap();
    let (child, img) = (idx("b1"), idx("icon"));
    assert!(ws.insert(Insert::Resource(child), [0, 0]).is_err());
    ws.insert(Insert::Resource(img), [3, 7]).unwrap();
    let d = ws.doc().unwrap();
    let attrs = &d.elements[d.node].attrs;
    assert_eq!(attrs["pkg"], "ijklmnop");
    assert_eq!(attrs["size"], "12,16");
    assert_eq!(attrs["fileName"], "star.png");
}
#[test]
fn merge_decisions_are_per_field_and_disk_version() {
    let (dir, ws) = fixture();
    let file = dir.path().join("assets/Basic/Panel/A.xml");
    let original = fs::read_to_string(&file).unwrap();
    let mut ws = Workspace::editor(ws.project);
    open(&mut ws, "a1");
    ws.select_only(0);
    ws.save("text", "local").unwrap();
    ws.save("xy", "9,9").unwrap();
    let disk = original.replace("原文", "remote").replace("1,2", "3,4");
    fs::write(&file, &disk).unwrap();
    let mut decisions = BTreeMap::new();
    let (a, _) = ws.merge_fields(&decisions).unwrap().unwrap();
    assert_eq!(a.1, "text");
    decisions.insert(a, true);
    let (b, _) = ws.merge_fields(&decisions).unwrap().unwrap();
    assert_eq!(b.1, "xy");
    decisions.insert(b, false);
    let newer = disk.replace("remote", "newer");
    fs::write(&file, &newer).unwrap();
    let (a, _) = ws.merge_fields(&decisions).unwrap().unwrap();
    assert_eq!(a.1, "text");
    decisions.insert(a, true);
    assert!(ws.merge_fields(&decisions).unwrap().is_none());
    assert_eq!(value(&ws), "local");
    assert_eq!(ws.doc().unwrap().elements[0].attrs["xy"], "3,4");
    assert_eq!(fs::read_to_string(file).unwrap(), newer);
}
#[test]
fn concurrent_move_undo_uses_external_baseline() {
    let xml = r#"<component size="200,120"><displayList><text id="n71" name="label" xy="4,6" size="40,20" text="颜色"/></displayList></component>"#;
    let (dir, mut first) = p0_panel(xml);
    let path = first.doc().unwrap().path.clone();
    let mut second = Workspace::editor(Project::open(dir.path()).unwrap());
    open(&mut second, "a1");
    first.select_only(0);
    second.select_only(0);
    first.nudge([10, 0]).unwrap();
    second.nudge([20, 0]).unwrap();
    first.flush_tabs(&[0]).unwrap();
    let snapshot = |ws: &Workspace, stage: &str, expected: &str, dirty: bool, disk: &str| {
        let doc = ws.doc().unwrap();
        assert_eq!(doc.elements[0].attrs["xy"], expected);
        assert_eq!(doc.dirty, dirty);
        let data = fs::read_to_string(&path).unwrap();
        assert!(data.contains(&format!("xy=\"{disk}\"")));
        println!("MOVE\t{stage}\t{expected}\t{dirty}\t{disk}");
    };
    snapshot(&second, "before-save", "24,6", true, "14,6");
    assert!(second.flush_tabs(&[0]).unwrap_err().contains("外部修改"));
    assert!(second.merge_fields(&BTreeMap::new()).unwrap().is_some());
    snapshot(&second, "conflict", "24,6", true, "14,6");
    second.merge_external(Some(true)).unwrap();
    second.flush_tabs(&[0]).unwrap();
    snapshot(&second, "after-save", "24,6", false, "24,6");
    let saved = fs::read(&path).unwrap();
    second.history(false).unwrap();
    snapshot(&second, "after-undo", "14,6", true, "24,6");
    assert_eq!(fs::read(&path).unwrap(), saved);
    second.reload_active().unwrap();
    snapshot(&second, "reopened", "24,6", false, "24,6");
}

#[test]
fn conflict_merge_rebases_without_overwriting_disk() {
    let (dir, ws) = fixture();
    let path = dir.path().join("assets/Basic/Panel/A.xml");
    let base = fs::read_to_string(&path).unwrap();
    let mut ws = Workspace::editor(ws.project);
    open(&mut ws, "a1");
    ws.select_only(0);
    ws.save("text", "本地").unwrap();
    let disk = base.replace("1,2", "3,4");
    fs::write(&path, &disk).unwrap();
    ws.merge_external(None).unwrap();
    assert_eq!(value(&ws), "本地");
    assert_eq!(ws.doc().unwrap().elements[0].attrs["xy"], "3,4");
    assert_eq!(fs::read_to_string(&path).unwrap(), disk);
    let conflict = disk.replace("原文", "磁盘");
    fs::write(&path, &conflict).unwrap();
    assert!(ws.merge_external(None).is_err());
    assert_eq!(value(&ws), "本地");
    ws.merge_external(Some(true)).unwrap();
    ws.history(false).unwrap();
    assert_eq!(value(&ws), "磁盘");
    assert!(!ws.any_dirty());
    assert_eq!(fs::read_to_string(&path).unwrap(), conflict);
}
#[test]
fn action_drafts_validate_children_and_preserve_sibling_actions() {
    use ControlEdit::*;
    let (dir, ws) = fixture();
    let panel = dir.path().join("assets/Basic/Panel");
    let file = panel.join("A.xml");
    let original = r#"<component size="100,60"><controller name="tab" pages="0,off,1,on"/><displayList><component id="view" src="b1" xy="0,0"/></displayList><transition name="slide" fps="24"><item type="XY" target="view" time="0" value="3,7"/></transition></component>"#;
    fs::write(&file, original).unwrap();
    fs::write(panel.join("B.xml"),r#"<component size="20,20"><controller name="state" pages="0,A,1,B"/><displayList/></component>"#).unwrap();
    let mut ws = Workspace::editor(ws.project);
    open(&mut ws, "a1");
    ws.switch_page("tab", "1").unwrap();
    for bad in [
        ChildLink("view,state,bad".into()),
        Play("missing".into()),
        Play("slide,2,NaN".into()),
    ] {
        assert!(ws.change_controller("tab", bad).is_err());
    }
    assert!(!ws.any_dirty());
    ws.change_controller("tab", ChildLink("view,state,1".into()))
        .unwrap();
    ws.change_controller("tab", Play("slide,2,0.25,true".into()))
        .unwrap();
    assert_eq!(ws.doc().unwrap().controllers[0].action_labels.len(), 2);
    assert!(ws.change_controller("tab", RemovePage).is_err());
    ws.change_controller("tab", UnlinkChild("view".into()))
        .unwrap();
    assert_eq!(ws.doc().unwrap().controllers[0].action_labels.len(), 1);
    ws.history(false).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), original);
    ws.flush_tabs(&[0]).unwrap();
    let saved = fs::read_to_string(file).unwrap();
    for attr in [
        "objectId=\"view\"",
        "transitionName=\"slide\"",
        "playTimes=\"2\"",
        "delay=\"0.25\"",
    ] {
        assert!(saved.contains(attr), "{saved}");
    }
}
#[test]
fn controller_actions_and_list_fields_roundtrip() {
    use ControlEdit::*;
    let (dir, ws) = fixture();
    let path = dir.path().join("assets/Basic/Panel/A.xml");
    let base = r#"<component size="100,60"><controller name="a" pages="0,A,1,B"/><controller name="b" pages="0,C,1,D"/><displayList><list id="l" xy="0,0" size="80,50" treeView="true"><item title="x"/></list></displayList></component>"#;
    fs::write(&path, base).unwrap();
    let mut ws = Workspace::editor(ws.project);
    open(&mut ws, "a1");
    ws.switch_page("a", "1").unwrap();
    ws.change_controller("a", Link("b,1".into())).unwrap();
    ws.switch_page("a", "0").unwrap();
    ws.switch_page("a", "1").unwrap();
    assert_eq!(ws.doc().unwrap().pages["b"], "1");
    assert!(ws.change_controller("b", RemovePage).is_err());
    ws.change_controller("b", Link("a,0".into())).unwrap();
    ws.switch_page("a", "0").unwrap();
    ws.switch_page("b", "0").unwrap();
    assert!(ws.switch_page("a", "1").is_err());
    assert_eq!(ws.doc().unwrap().pages["a"], "0");
    ws.history(false).unwrap();
    ws.select_only(0);
    for (k, v) in [
        ("selectionMode", "multiple"),
        ("autoItemSize", "false"),
        ("indent", "24"),
        ("lineItemCount", "3"),
        ("selectedTitle", "picked"),
        ("name", "tab"),
    ] {
        ws.list_edit(k, v).unwrap();
    }
    assert!(ws.list_edit("indent", "-1").is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), base);
    ws.flush_tabs(&[0]).unwrap();
    let xml = fs::read_to_string(path).unwrap();
    for key in [
        "change_page",
        "selectedTitle=\"picked\"",
        "indent=\"24\"",
        "name=\"tab\"",
    ] {
        assert!(xml.contains(key), "{xml}");
    }
}
#[test]
fn extended_gears_are_page_local_and_reversible() {
    let (dir, ws) = fixture();
    let path = dir.path().join("assets/Basic/Panel/A.xml");
    let base = r#"<component size="120,100"><controller name="mode" pages="0,Default,1,Active" selected="0"/><displayList><text id="txt" xy="0,0" text="ok" fontSize="12"/><loader id="pic" xy="0,0" size="30,30"/></displayList></component>"#;
    fs::write(&path, base).unwrap();
    let mut ws = Workspace::editor(ws.project);
    open(&mut ws, "a1");
    for (kind, value, bad) in [
        ("gearLook", "0.5,30,1,0", "2,30,1,0"),
        ("gearDisplay2", "false", "bad"),
        ("gearFontSize", "22", "0"),
        ("gearAnimation", "4,s", "-1,p"),
        ("gearIcon", "ui://abcdefghi1", "ui://abcdefghnone"),
    ] {
        let id = if matches!(kind, "gearIcon" | "gearAnimation") {
            "pic"
        } else {
            "txt"
        };
        let row = ws
            .doc()
            .unwrap()
            .elements
            .iter()
            .position(|e| e.id == id)
            .unwrap();
        ws.select_only(row);
        ws.switch_page("mode", "0").unwrap();
        ws.bind_gear(kind, Some("mode"))
            .unwrap_or_else(|e| panic!("{kind}: {e}"));
        let original = ws.doc().unwrap().gear_value(kind).unwrap().1;
        ws.switch_page("mode", "1").unwrap();
        assert!(ws.save_gear(kind, bad).is_err());
        ws.save_gear(kind, value).unwrap();
        assert_eq!(ws.doc().unwrap().gear_value(kind).unwrap().1, value);
        ws.switch_page("mode", "0").unwrap();
        assert_eq!(ws.doc().unwrap().gear_value(kind).unwrap().1, original);
        ws.history(false).unwrap();
        ws.history(false).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), base);
    }
}
#[test]
fn controller_previews_and_gear_history_are_page_local() {
    let (dir, mut ws) = fixture();
    let file = dir.path().join("assets/Basic/Panel/A.xml");
    let xml = r#"<component size="100,80"><controller name="mode" pages="a,First,z,Second"/><displayList><graph id="box" type="rect" xy="2,3" size="10,10"><gearDisplay controller="mode" pages="z"/><gearXY controller="mode" pages="a,z" values="2,3|31,22"/></graph></displayList></component>"#;
    fs::write(&file, xml).unwrap();
    open(&mut ws, "a1");
    let mut renderer = fgui_render::Renderer::default();
    let frame = |ws: &Workspace, r: &mut fgui_render::Renderer| {
        r.render_pages(&ws.project, "Basic", "a1", &[], &ws.doc().unwrap().pages)
            .unwrap()
            .hits
            .rect(0)
    };
    assert_eq!(frame(&ws, &mut renderer), None);
    assert!(ws.switch_page("mode", "bad").is_err());
    ws.switch_page("mode", "z").unwrap();
    assert_eq!(frame(&ws, &mut renderer), Some([31, 22, 10, 10]));
    assert_eq!(fs::read_to_string(&file).unwrap(), xml);
    assert!(ws.doc().unwrap().undo.is_empty());
    ws.save_gear("gearXY", "45,26").unwrap();
    assert_eq!(frame(&ws, &mut renderer), Some([45, 26, 10, 10]));
    ws.switch_page("mode", "a").unwrap();
    ws.save_gear("gearDisplay", "true").unwrap();
    assert_eq!(frame(&ws, &mut renderer), Some([2, 3, 10, 10]));
    ws.history(false).unwrap();
    ws.history(false).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), xml);
    ws.history(true).unwrap();
    ws.switch_page("mode", "z").unwrap();
    assert_eq!(frame(&ws, &mut renderer), Some([45, 26, 10, 10]));
}
#[test]
fn page_fallback_stays_local_and_refuses_external_edits() {
    let (dir, mut ws) = fixture();
    let file = dir.path().join("assets/Basic/Panel/A.xml");
    let xml = r#"<component size="100,80"><controller name="mode" pages="0,Idle,4,Active"/><displayList><graph id="a" xy="1,2" size="12,9" type="rect"><gearXY controller="mode" pages="0" values="5,6" default="10,20"/></graph></displayList></component>"#;
    fs::write(&file, xml).unwrap();
    open(&mut ws, "a1");
    ws.switch_page("mode", "4").unwrap();
    open(&mut ws, "b1");
    assert!(ws.doc().unwrap().pages.is_empty());
    open(&mut ws, "a1");
    assert_eq!(ws.doc().unwrap().gear_value("gearXY").unwrap().1, "10,20");
    assert!(ws.save_gear("gearXY", "NaN,3").is_err());
    ws.save_gear("gearXY", "19,28").unwrap();
    ws.switch_page("mode", "0").unwrap();
    assert_eq!(ws.doc().unwrap().gear_value("gearXY").unwrap().1, "5,6");
    ws.history(false).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), xml);
    let external = xml.replace("5,6", "7,8");
    fs::write(&file, &external).unwrap();
    assert!(ws.save_gear("gearXY", "1,2").is_err());
    assert_eq!(fs::read_to_string(&file).unwrap(), external);
}
#[test]
fn gear_bind_edit_drag_unbind_round_trip() {
    let (dir, mut ws) = fixture();
    let file = dir.path().join("assets/Basic/Panel/A.xml");
    let xml = r##"<component size="160,80"><controller name="mode" pages="a,First,z,Second"/><displayList><text id="label" xy="5,6" size="60,20" color="#ffffff" text="base" fontSize="12"/></displayList></component>"##;
    fs::write(&file, xml).unwrap();
    open(&mut ws, "a1");
    ws.switch_page("mode", "z").unwrap();
    for (k, v) in [
        ("gearSize", "90,28"),
        ("gearColor", "#00ff00"),
        ("gearText", "test & 1"),
        ("gearXY", "18,12"),
    ] {
        ws.bind_gear(k, Some("mode")).unwrap();
        ws.save_gear(k, v).unwrap();
    }
    let mut renderer = fgui_render::Renderer::default();
    let render = |ws: &Workspace, r: &mut fgui_render::Renderer, edits: &[SetOp]| {
        r.render_pages(&ws.project, "Basic", "a1", edits, &ws.doc().unwrap().pages)
            .unwrap()
    };
    let drag = ws.begin_move(0).unwrap();
    let preview = drag.changes([6, 2], [0, 0]).unwrap();
    assert_eq!(
        render(&ws, &mut renderer, &preview).hits.rect(0),
        Some([24, 14, 90, 28])
    );
    ws.finish_transform(&drag, [6, 2], [0, 0]).unwrap();
    assert_eq!(ws.doc().unwrap().elements[0].attrs["xy"], "5,6");
    assert_eq!(ws.doc().unwrap().gear_value("gearXY").unwrap().1, "24,14");
    ws.switch_page("mode", "a").unwrap();
    assert_eq!(
        render(&ws, &mut renderer, &[]).hits.rect(0),
        Some([5, 6, 60, 20])
    );
    assert_eq!(ws.doc().unwrap().gear_value("gearText").unwrap().1, "base");
    ws.switch_page("mode", "z").unwrap();
    assert!(ws.save_gear("gearText", "bad|page").is_err());
    assert!(ws.save_gear("gearSize", "-1,10").is_err());
    assert!(ws.save_gear("gearColor", "bad").is_err());
    ws.bind_gear("gearXY", None).unwrap();
    assert_eq!(
        render(&ws, &mut renderer, &[]).hits.rect(0),
        Some([5, 6, 90, 28])
    );
    for _ in 0..10 {
        ws.history(false).unwrap();
    }
    assert_eq!(fs::read_to_string(&file).unwrap(), xml);
    for _ in 0..10 {
        ws.history(true).unwrap();
    }
    assert_eq!(
        ws.doc().unwrap().gear_value("gearText").unwrap().1,
        "test & 1"
    );
}
#[test]
fn gear_edits_preserve_sibling_fields_and_xml_order() {
    let (dir, mut ws) = fixture();
    let file = dir.path().join("assets/Basic/Panel/A.xml");
    let xml = r##"<component size="160,80"><controller name="mode" pages="a,First,z,Second"/><displayList><text id="label" xy="5,6" size="60,20" text="base"><gearSize controller="mode" pages="a,z" values="50,20,1,1|80,24,2,0.5"/><gearColor controller="mode" pages="a,z" values="#ff0000|#ffffff,#112233"/><relation target="" sidePair="width-width"/></text></displayList></component>"##;
    fs::write(&file, xml).unwrap();
    open(&mut ws, "a1");
    ws.switch_page("mode", "z").unwrap();
    ws.save_gear("gearSize", "45,28").unwrap();
    ws.save_gear("gearColor", "#00ff00").unwrap();
    let current = fs::read_to_string(&file).unwrap();
    assert!(current.contains("50,20,1,1|45,28,2,0.5"));
    assert!(current.contains("#ff0000|#00ff00,#112233"));
    ws.bind_gear("gearColor", None).unwrap();
    ws.history(false).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), current);
    ws.history(false).unwrap();
    ws.history(false).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), xml);
}
#[test]
fn controller_lifecycle_roundtrip() {
    let (dir, mut ws) = fixture();
    open(&mut ws, "a1");
    let file = dir.path().join("assets/Basic/Panel/A.xml");
    let original = fs::read(&file).unwrap();
    ws.change_controller("", ControlEdit::Create("mode".into()))
        .unwrap();
    let first = ws.doc().unwrap().pages["mode"].clone();
    ws.change_controller("mode", ControlEdit::Add("Active".into()))
        .unwrap();
    let second = ws.doc().unwrap().pages["mode"].clone();
    assert_ne!(first, second);
    ws.bind_gear("gearXY", Some("mode")).unwrap();
    ws.save_gear("gearXY", "18,20").unwrap();
    ws.change_controller("mode", ControlEdit::Rename("state".into()))
        .unwrap();
    assert_eq!(
        ws.doc().unwrap().gear_value("gearXY").unwrap(),
        ("state", "18,20".into())
    );
    ws.change_controller("state", ControlEdit::PageName("Pressed".into()))
        .unwrap();
    ws.change_controller("state", ControlEdit::Shift(-1))
        .unwrap();
    ws.change_controller("state", ControlEdit::Default).unwrap();
    assert_eq!(
        ws.doc().unwrap().controllers[0].choices[0],
        (second.clone(), "Pressed".to_owned())
    );
    let mut reopened = Workspace::new(Project::open(dir.path()).unwrap());
    open(&mut reopened, "a1");
    assert_eq!(reopened.doc().unwrap().pages["state"], second);
    ws.change_controller("state", ControlEdit::RemovePage)
        .unwrap();
    assert_eq!(ws.doc().unwrap().pages["state"], first);
    assert_eq!(ws.doc().unwrap().gear_value("gearXY").unwrap().1, "1,2");
    assert!(ws
        .change_controller("state", ControlEdit::RemovePage)
        .is_err());
    ws.change_controller("state", ControlEdit::Remove).unwrap();
    assert!(ws.doc().unwrap().controllers.is_empty());
    assert!(!fs::read_to_string(&file).unwrap().contains("gearXY"));
    let count = ws.doc().unwrap().undo.len();
    for _ in 0..count {
        ws.history(false).unwrap();
    }
    assert_eq!(fs::read(file).unwrap(), original);
}
#[test]
fn controller_middle_page_keeps_links_and_rejects_dangling_references() {
    let (dir, mut ws) = fixture();
    let file = dir.path().join("assets/Basic/Panel/A.xml");
    let xml = r#"<component size="120,60"><controller name="mode" pages="a,Idle,b,Active,c,End" selected="b"/><displayList><graph id="n1" xy="1,2" size="20,15" type="rect"><gearXY controller="mode" pages="c,b,a" values="30,31|20,21|10,11"/><gearDisplay controller="mode" pages="a,b,c"/></graph><list id="n2" xy="40,5" size="30,30" selectionController="mode"/></displayList></component>"#;
    fs::write(&file, xml).unwrap();
    open(&mut ws, "a1");
    assert_eq!(ws.doc().unwrap().pages["mode"], "b");
    assert!(ws
        .change_controller("mode", ControlEdit::Add("Idle".into()))
        .is_err());
    assert!(ws.change_controller("mode", ControlEdit::Remove).is_err());
    assert_eq!(fs::read_to_string(&file).unwrap(), xml);
    ws.change_controller("mode", ControlEdit::Rename("state".into()))
        .unwrap();
    assert!(fs::read_to_string(&file)
        .unwrap()
        .contains(r#"selectionController="state""#));
    ws.change_controller("state", ControlEdit::RemovePage)
        .unwrap();
    let updated = fs::read_to_string(&file).unwrap();
    assert!(updated.contains(r#"pages="c,a" values="30,31|10,11""#));
    assert!(updated.contains(r#"pages="a,c""#));
    assert_eq!(ws.doc().unwrap().pages["state"], "a");
    ws.switch_page("state", "c").unwrap();
    assert_eq!(ws.doc().unwrap().gear_value("gearXY").unwrap().1, "30,31");
    ws.history(false).unwrap();
    ws.history(false).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), xml);
    ws.history(true).unwrap();
    ws.history(true).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), updated);
    let changed = updated.replace("30,31", "32,33");
    fs::write(&file, &changed).unwrap();
    assert!(ws
        .change_controller("state", ControlEdit::Add("Extra".into()))
        .is_err());
    assert_eq!(fs::read_to_string(&file).unwrap(), changed);
}
#[test]
fn dual_anchors_propagate_and_reject_conflicts() {
    let (dir, ws) = fixture();
    let path = dir.path().join("assets/Basic/Panel/A.xml");
    let xml = r#"<component size="100,80"><displayList><graph id="a" type="rect" xy="10,8" size="80,64"><relation target="" sidePair="left-left,right-right,top-top%,bottom-bottom%"/></graph><graph id="b" type="rect" xy="30,24" size="20,16"><relation target="a" sidePair="left-left%,width-width%,top-top%,height-height%"/></graph></displayList></component>"#;
    fs::write(&path, xml).unwrap();
    let mut ws = Workspace::editor(ws.project);
    open(&mut ws, "a1");
    ws.select_only(0);
    ws.relation("", "right-right", true).unwrap();
    assert!(ws.set_relation("", "left-right", false).is_err());
    ws.set_relation("", "right-right", false).unwrap();
    ws.history(false).unwrap();
    ws.history(false).unwrap();
    assert!(!ws.any_dirty());
    ws.layout_preview([180, 160]).unwrap();
    ws.resize_root([180, 160]).unwrap();
    let rows = &ws.doc().unwrap().elements;
    assert_eq!(rows[0].attrs["size"], "160,128");
    let b = rows.iter().find(|e| e.id == "b").unwrap();
    assert_eq!(b.attrs["xy"], "50,48");
    assert_eq!(b.attrs["size"], "40,32");
    ws.history(false).unwrap();
    assert!(!ws.any_dirty());
    ws.select_only(0);
    assert!(ws.relation("b", "left-left", false).is_err());
    assert!(!ws.any_dirty());
    let conflict = xml.replace(
        "left-left,right-right",
        "left-left,right-right,width-width%",
    );
    fs::write(&path, &conflict).unwrap();
    ws.reload_active().unwrap();
    assert!(ws.resize_root([180, 160]).is_err());
    assert!(!ws.any_dirty());
    assert_eq!(fs::read_to_string(path).unwrap(), conflict);
}
#[test]
fn relation_layout_preview_commit_and_history() {
    let (dir, mut ws) = fixture();
    let file = dir.path().join("assets/Basic/Panel/A.xml");
    let xml = r#"<component size="100,80"><displayList><graph id="badge" xy="75,55" size="10,10" type="rect"/><graph id="card" xy="10,10" size="60,40" type="rect"/><graph id="scaled" xy="20,20" size="25,20" type="rect"/></displayList></component>"#;
    fs::write(&file, xml).unwrap();
    open(&mut ws, "a1");
    ws.set_relation("card", "left-right", false).unwrap();
    ws.set_relation("card", "top-bottom", false).unwrap();
    ws.select_only(ws.doc().unwrap().row(1).unwrap());
    assert!(ws.set_relation("badge", "left-right", false).is_err());
    ws.set_relation("", "width-width", false).unwrap();
    ws.set_relation("", "height-height", false).unwrap();
    ws.select_only(ws.doc().unwrap().row(2).unwrap());
    ws.set_relation("", "left-left", true).unwrap();
    ws.set_relation("", "width-width", true).unwrap();
    let before = fs::read(&file).unwrap();
    let preview = ws.layout_preview([160, 120]).unwrap();
    assert_eq!(preview.hits.rect(0), Some([135, 95, 10, 10]));
    assert_eq!(preview.hits.rect(1), Some([10, 10, 120, 80]));
    assert_eq!(preview.hits.rect(2), Some([32, 20, 40, 20]));
    assert_eq!(fs::read(&file).unwrap(), before);
    ws.resize_root([160, 120]).unwrap();
    assert_eq!(ws.doc().unwrap().undo.len(), 7);
    ws.history(false).unwrap();
    assert_eq!(fs::read(&file).unwrap(), before);
    ws.history(true).unwrap();
    assert_eq!(ws.doc().unwrap().elements[0].attrs["xy"], "135,95");
    for _ in 0..7 {
        ws.history(false).unwrap();
    }
    assert_eq!(fs::read_to_string(file).unwrap(), xml);
}
#[test]
fn inspector_clipboard_round_trip_and_conflict() {
    let (dir, mut ws) = fixture();
    let path = dir.path().join("assets/Basic/Panel/A.xml");
    let xml = r#"<component size="180,90"><controller name="mode" pages="a,First,z,Second"/><displayList><graph id="a" xy="5,6" size="20,20" type="rect"><gearDisplay controller="mode" pages="a"/><relation target="" sidePair="right-right%,bottom-bottom"/></graph><graph id="b" xy="50,7" size="20,20" type="rect"/></displayList></component>"#;
    fs::write(&path, xml).unwrap();
    open(&mut ws, "a1");
    ws.select_only(0);
    for gear in [false, true] {
        ws.copy_properties(gear).unwrap();
        assert!(ws.paste_properties(gear).is_err());
    }
    let target = ws
        .doc()
        .unwrap()
        .elements
        .iter()
        .position(|e| e.id == "b")
        .unwrap();
    for gear in [false, true] {
        ws.select_only(target);
        assert!(ws.can_paste_properties(gear));
        ws.paste_properties(gear).unwrap();
        let after = fs::read_to_string(&path).unwrap();
        let suffix = after.split("id=\"b\"").nth(1).unwrap();
        if gear {
            assert!(suffix.contains("gearDisplay") && suffix.contains("pages=\"a\""));
        } else {
            assert!(suffix.contains("right-right%") && suffix.contains("bottom-bottom"));
        }
        assert!(!ws.can_paste_properties(gear));
        assert!(ws.paste_properties(gear).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), after);
        ws.history(false).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), xml);
        ws.history(true).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), after);
        ws.history(false).unwrap();
    }
    open(&mut ws, "b1");
    for gear in [false, true] {
        assert!(!ws.doc().unwrap().has_property_clip(gear));
    }
    ws.close();
    for gear in [false, true] {
        assert!(ws.doc().unwrap().has_property_clip(gear));
    }
    ws.change_controller("mode", ControlEdit::Rename("renamed".into()))
        .unwrap();
    assert!(!ws.doc().unwrap().has_property_clip(true));
    ws.history(false).unwrap();
    assert!(!ws.doc().unwrap().has_property_clip(true));
    ws.history(true).unwrap();
    assert!(!ws.doc().unwrap().has_property_clip(true));
}
#[test]
fn relation_change_percent_remove_and_protect() {
    let (dir, mut ws) = fixture();
    let file = dir.path().join("assets/Basic/Panel/A.xml");
    let xml = r#"<component size="100,80"><displayList><graph id="a" xy="10,12" size="15,12" type="rect"/></displayList></component>"#;
    fs::write(&file, xml).unwrap();
    open(&mut ws, "a1");
    assert!(ws.set_relation("a", "left-left", false).is_err());
    assert!(ws.set_relation("missing", "left-left", false).is_err());
    assert!(ws.resize_root([0, 60]).is_err());
    assert_eq!(fs::read_to_string(&file).unwrap(), xml);
    ws.set_relation("", "right-right", false).unwrap();
    assert_eq!(
        ws.layout_preview([200, 80]).unwrap().hits.rect(0),
        Some([110, 12, 15, 12])
    );
    ws.set_relation("", "right-right", true).unwrap();
    assert_eq!(
        ws.layout_preview([200, 80]).unwrap().hits.rect(0),
        Some([35, 12, 15, 12])
    );
    ws.relation("", "right-right%", true).unwrap();
    assert_eq!(
        ws.layout_preview([200, 80]).unwrap().hits.rect(0),
        Some([10, 12, 15, 12])
    );
    ws.history(false).unwrap();
    assert_eq!(
        ws.layout_preview([200, 80]).unwrap().hits.rect(0),
        Some([35, 12, 15, 12])
    );
}

#[test]
fn group_context_scopes_canvas_layers_and_reorders_member_slots() {
    let xml = r#"<component size="160,80">
  <displayList>
    <group id="g" name="G" xy="10,10" size="70,20"/>
    <graph id="out" xy="0,0" size="10,10" type="rect"/>
    <graph id="a" group="g" xy="10,10" size="20,20" type="rect"/>
    <graph id="b" group="g" xy="40,10" size="20,20" type="rect"/>
    <graph id="mid" xy="80,0" size="10,10" type="rect"/>
    <graph id="c" group="g" xy="70,10" size="20,20" type="rect"/>
    <graph id="out2" xy="100,0" size="10,10" type="rect"/>
  </displayList>
</component>"#;
    let (_dir, mut ws) = p0_panel(xml);
    let mut renderer = fgui_render::Renderer::default();
    let frame = renderer.render(&ws.project, "Basic", "a1").unwrap();
    // 顶层命中归到整组。
    assert_eq!(ws.doc().unwrap().canvas_hit(&frame.hits, 15., 15.), Some(0));
    assert_eq!(ws.enter_group(1), Err("该对象不是组".into()));
    assert_eq!(ws.enter_group(0).unwrap(), "G");
    let doc = ws.doc().unwrap();
    assert_eq!(doc.opened_group(), Some("g"));
    assert_eq!(doc.selection(), Vec::<usize>::new());
    assert_eq!(doc.layer_rows(""), vec![(2, 2), (3, 3), (5, 5)]);
    // 进入组后：成员单点命中，组外对象不命中。
    assert_eq!(ws.doc().unwrap().canvas_hit(&frame.hits, 15., 15.), Some(2));
    assert_eq!(ws.doc().unwrap().canvas_hit(&frame.hits, 5., 5.), None);
    // 成员可单独移动/缩放；顶层整组移动被替换为成员移动。
    let drag = ws.begin_move(2).unwrap();
    assert_eq!(ws.doc().unwrap().selection(), vec![2]);
    ws.finish_transform(&drag, [5, 0], [0, 0]).unwrap();
    assert_eq!(ws.doc().unwrap().elements[2].attrs["xy"], "15,10");
    assert_eq!(ws.doc().unwrap().elements[3].attrs["xy"], "40,10");
    ws.history(false).unwrap();
    assert!(!ws.any_dirty());
    ws.select_only(2);
    assert_eq!(ws.doc().unwrap().resizable(), Some(2));
    // 组内重排只替换成员槽位：b,c,a 填充原 a,b,c 的槽位，组外顺序不变。
    ws.reorder_layers(&[2], 5, true).unwrap();
    let ids = ws
        .doc()
        .unwrap()
        .elements
        .iter()
        .filter(|e| e.depth == 1)
        .map(|e| e.id.clone())
        .collect::<Vec<_>>();
    assert_eq!(ids, ["g", "out", "b", "c", "mid", "a", "out2"]);
    assert_eq!(ws.doc().unwrap().selection(), vec![5]);
    ws.history(false).unwrap();
    assert_eq!(
        ws.doc()
            .unwrap()
            .elements
            .iter()
            .filter(|e| e.depth == 1)
            .map(|e| e.id.clone())
            .collect::<Vec<_>>(),
        ["g", "out", "a", "b", "mid", "c", "out2"]
    );
    assert!(!ws.any_dirty());
    // 返回上级恢复整组作用域并选中刚才的组。
    assert_eq!(ws.close_group().unwrap().as_deref(), Some("G"));
    assert_eq!(ws.doc().unwrap().opened_group(), None);
    assert_eq!(ws.doc().unwrap().selection(), vec![0]);
    assert_eq!(ws.doc().unwrap().layer_rows("").len(), 7);
    assert_eq!(ws.doc().unwrap().canvas_hit(&frame.hits, 15., 15.), Some(0));
    assert_eq!(ws.close_group().unwrap(), None);
}

#[test]
fn group_bounds_stop_at_fixed_parent_and_reject_invalid_ancestors() {
    let xml = P0_PANEL.replace(r#"id="n6""#, r#"id="n6" autoSizeDisabled="true""#);
    let (_dir, mut ws) = p0_panel(&xml);
    ws.enter_group(6).unwrap();
    ws.enter_group(4).unwrap();
    ws.select_only(3);
    ws.nudge([10, -5]).unwrap();
    let doc = ws.doc().unwrap();
    assert_eq!(doc.elements[4].attrs["xy"], "52,16");
    assert_eq!(doc.elements[6].attrs["xy"], "42,20");
    assert_eq!(doc.elements[6].attrs["size"], "38,11");
    ws.history(false).unwrap();
    assert!(!ws.any_dirty());
    for extra in [r#"locked="true""#, r#"group="n4""#, r#"group="missing""#] {
        let xml = P0_PANEL.replace(r#"id="n6""#, &format!(r#"id="n6" {extra}"#));
        let (_dir, mut ws) = p0_panel(&xml);
        ws.enter_group(4).unwrap();
        assert!(ws.begin_move(2).is_err());
        assert!(!ws.any_dirty());
    }
}
#[test]
fn selection_flags_restore_mixed_values_and_keep_gear_protection() {
    let (_dir, mut ws) = p0_panel(
        r#"<component size="120,60">
  <displayList>
    <graph id="a" xy="0,0" size="10,10" locked="true" visible="false"/>
    <graph id="b" xy="30,0" size="10,10"/>
    <graph id="c" xy="60,0" size="10,10"><gearXY controller="mode"/></graph>
  </displayList>
</component>"#,
    );
    ws.select_only(0);
    ws.toggle_selection(1);
    assert!(ws.toggle_selection_flag("visible").is_err());
    assert!(ws.toggle_selection_flag("locked").unwrap());
    assert!(ws.begin_move(1).is_err());
    assert!(!ws.toggle_selection_flag("locked").unwrap());
    assert!(ws.begin_move(1).is_ok());
    assert!(!ws.toggle_selection_flag("visible").unwrap());
    assert!(ws.toggle_selection_flag("visible").unwrap());
    assert_eq!(ws.doc().unwrap().elements[0].attrs["visible"], "true");
    assert!(ws.doc().unwrap().fixed.contains(&2));
    for _ in 0..4 {
        ws.history(false).unwrap();
    }
    let doc = ws.doc().unwrap();
    assert!(locked(&doc.elements[0]));
    assert!(!locked(&doc.elements[1]));
    assert!(doc.fixed.contains(&0) && doc.fixed.contains(&2));
    assert!(!ws.any_dirty());
}

#[test]
fn group_property_draft_merges_geometry_and_undoes_once() {
    let (_dir, mut ws) = p0_panel(P0_PANEL);
    ws.select_only(3);
    assert!(ws.save("xy", "10,8").is_err());
    ws.enter_group(6).unwrap();
    ws.enter_group(4).unwrap();
    ws.select_only(3);
    let mut changes = ws.attribute_changes("xy", "10,8").unwrap();
    changes.extend(ws.attribute_changes("size", "22,31").unwrap());
    changes.extend(ws.attribute_changes("alpha", "0.5").unwrap());
    let preview = ws.preview_changes(&changes).unwrap();
    for (id, expected) in [("n4", "22,31"), ("n6", "70,31")] {
        let op = preview.iter().find(|op| op.element == id).unwrap();
        assert_eq!(op.attrs["xy"], "10,8");
        assert_eq!(op.attrs["size"], expected);
    }
    assert!(!ws.any_dirty());
    assert_eq!(ws.doc().unwrap().elements[6].attrs["xy"], "42,20");
    ws.validate_changes(&changes).unwrap();
    ws.save_changes(&changes).unwrap();
    let doc = ws.doc().unwrap();
    assert_eq!(doc.elements[3].attrs["alpha"], "0.5");
    assert_eq!(doc.elements[4].attrs["size"], "22,31");
    assert_eq!(doc.elements[6].attrs["size"], "70,31");
    assert_eq!(doc.undo.len(), 1);
    ws.history(false).unwrap();
    assert!(!ws.any_dirty());
    ws.history(true).unwrap();
    assert_eq!(ws.doc().unwrap().elements[6].attrs["xy"], "10,8");
    ws.history(false).unwrap();
    ws.save("size", "30,40").unwrap();
    assert_eq!(ws.doc().unwrap().elements[6].attrs["size"], "38,41");
    ws.history(false).unwrap();
    assert!(!ws.any_dirty());
    ws.save_changes(&changes).unwrap();
    ws.flush_tabs(&[ws.active]).unwrap();
    let mut reopened = Workspace::editor(fgui_model::Project::open(_dir.path()).unwrap());
    open(&mut reopened, "a1");
    let saved = &reopened.doc().unwrap().elements;
    assert_eq!(saved[3].attrs["xy"], "10,8");
    assert_eq!(saved[3].attrs["size"], "22,31");
    assert_eq!(saved[4].attrs["xy"], "10,8");
    assert_eq!(saved[4].attrs["size"], "22,31");
    assert_eq!(saved[6].attrs["xy"], "10,8");
    assert_eq!(saved[6].attrs["size"], "70,31");
}

#[test]
fn group_property_rejects_invalid_or_controlled_geometry_atomically() {
    for flag in ["locked=\"true\"", ""] {
        let xml = format!(
            r#"<component size="120,90"><displayList><group id="g" xy="0,0" size="20,20"/><graph id="a" group="g" xy="0,0" size="20,20" {flag}><gearSize controller="mode"/></graph></displayList></component>"#
        );
        let (_dir, mut ws) = p0_panel(&xml);
        ws.enter_group(0).unwrap();
        ws.select_only(1);
        assert!(ws.save("size", "22,31").is_err());
        assert!(!ws.any_dirty());
    }
    let (_dir, mut ws) = p0_panel(P0_PANEL);
    ws.enter_group(6).unwrap();
    ws.enter_group(4).unwrap();
    ws.select_only(3);
    let mut changes = ws.attribute_changes("xy", "15,12").unwrap();
    changes.extend(ws.attribute_changes("size", "0,10").unwrap());
    assert!(ws.preview_changes(&changes).is_err());
    assert!(ws.save_changes(&changes).is_err());
    assert!(ws.doc().unwrap().undo.is_empty());
    assert!(!ws.any_dirty());
}

#[test]
fn nested_group_bounds_follow_transform_preview_and_history() {
    let (_dir, mut ws) = p0_panel(
        r#"<component size="200,120">
  <displayList>
    <group id="outer" xy="10,10" size="100,30"/>
    <graph id="a" group="inner" xy="10,10" size="20,20" type="rect"/>
    <graph id="out" xy="0,0" size="150,100" type="rect"/>
    <group id="inner" group="outer" xy="10,10" size="50,20"/>
    <graph id="b" group="inner" xy="40,10" size="20,20" type="rect" locked="true"/>
    <graph id="c" group="outer" xy="90,20" size="20,20" type="rect"/>
  </displayList>
</component>"#,
    );
    ws.enter_group(0).unwrap();
    ws.enter_group(3).unwrap();
    let start = ws.begin_move(1).unwrap();
    let preview = start.changes([-5, 5], [0, 0]).unwrap();
    assert_eq!(preview.len(), 3);
    assert_eq!(
        preview
            .iter()
            .find(|op| op.element == "inner")
            .unwrap()
            .attrs["size"],
        "55,25"
    );
    assert_eq!(
        preview
            .iter()
            .find(|op| op.element == "outer")
            .unwrap()
            .attrs["size"],
        "105,30"
    );
    assert!(!ws.any_dirty());
    ws.finish_transform(&start, [-5, 5], [0, 0]).unwrap();
    let doc = ws.doc().unwrap();
    assert_eq!(doc.elements[0].attrs["xy"], "5,10");
    assert_eq!(doc.elements[3].attrs["xy"], "5,10");
    assert_eq!(doc.elements[4].attrs["xy"], "40,10");
    assert_eq!(doc.selection(), [1]);
    assert_eq!(doc.undo.len(), 1);
    ws.history(false).unwrap();
    assert!(!ws.any_dirty());
    ws.history(true).unwrap();
    assert_eq!(ws.doc().unwrap().elements[0].attrs["size"], "105,30");
    ws.history(false).unwrap();
    let start = ws.begin_move(1).unwrap();
    ws.finish_transform(&start, [0, 30], [1, 1]).unwrap();
    let doc = ws.doc().unwrap();
    assert_eq!(doc.elements[3].attrs["size"], "50,50");
    assert_eq!(doc.elements[0].attrs["size"], "100,50");
    ws.history(false).unwrap();
    assert!(!ws.any_dirty());
}
#[test]
fn group_operations_layout_and_history() {
    let (dir, mut ws) = fixture();
    let path = dir.path().join("assets/Basic/Panel/A.xml");
    let original = r#"<component size="200,90"><displayList><graph id="a" xy="10,8" size="20,10" type="rect"><gearColor controller="mode"/></graph><graph id="unrelated" xy="0,0" size="5,5"/><graph id="b" xy="50,12" size="30,15" type="rect"/></displayList></component>"#;
    fs::write(&path, original).unwrap();
    open(&mut ws, "a1");
    ws.toggle_selection(2);
    ws.group_selection().unwrap();
    let doc = ws.doc().unwrap();
    let g = &doc.elements[doc.node];
    assert_eq!(g.kind, "group");
    assert_eq!(g.attrs["size"], "70,19");
    assert_eq!(doc.elements[0].attrs["group"], g.id);
    assert!(!doc.elements[2].attrs.contains_key("group"));
    let grouped = fs::read(&path).unwrap();
    let start = ws.begin_move(2).unwrap();
    let preview = start.changes([5, 2], [0, 0]).unwrap();
    assert_eq!(preview.len(), 3);
    assert_eq!(fs::read(&path).unwrap(), grouped);
    ws.finish_transform(&start, [5, 2], [0, 0]).unwrap();
    assert_eq!(ws.doc().unwrap().elements[0].attrs["xy"], "15,10");
    ws.group_layout("hz", 4).unwrap();
    let doc = ws.doc().unwrap();
    assert_eq!(doc.elements[3].attrs["xy"], "39,14");
    assert_eq!(doc.elements[doc.node].attrs["size"], "54,19");
    assert_eq!(doc.elements[doc.node].attrs["colGap"], "4");
    ws.group_layout("vt", 3).unwrap();
    let doc = ws.doc().unwrap();
    assert_eq!(doc.elements[3].attrs["xy"], "39,23");
    assert_eq!(doc.elements[doc.node].attrs["lineGap"], "3");
    assert_eq!(doc.elements[doc.node].attrs["size"], "54,28");
    let vertical = fs::read(&path).unwrap();
    ws.ungroup().unwrap();
    assert_eq!(ws.doc().unwrap().selection(), vec![0, 2]);
    assert!(!fs::read_to_string(&path).unwrap().contains("group"));
    ws.history(false).unwrap();
    assert_eq!(fs::read(&path).unwrap(), vertical);
    assert!(ws.doc().unwrap().group_selected());
    ws.history(true).unwrap();
    for _ in 0..5 {
        ws.history(false).unwrap();
    }
    assert_eq!(fs::read_to_string(&path).unwrap(), original);
}
#[test]
fn group_protects_members_references_and_external_edits() {
    for (flag, rel) in [
        ("locked=\"true\"", ""),
        ("", "<relation target=\"g\" sidePair=\"left-left\"/>"),
    ] {
        let (dir, mut ws) = fixture();
        let path = dir.path().join("assets/Basic/Panel/A.xml");
        let xml = format!(
            r#"<component size="100,60"><displayList><group id="g" xy="5,5" size="35,20" advanced="true"/><graph id="a" group="g" xy="5,5" size="20,20" {flag}/><graph id="b" group="g" xy="30,5" size="10,10"/><graph id="c" xy="40,0" size="12,12">{rel}</graph></displayList></component>"#
        );
        fs::write(&path, &xml).unwrap();
        open(&mut ws, "a1");
        assert!(ws.ungroup().is_err());
        assert!(ws.group_layout("hz", 10).is_err());
        if !flag.is_empty() {
            assert!(ws.begin_move(2).is_err());
        }
        assert_eq!(fs::read_to_string(&path).unwrap(), xml);
        assert!(ws.doc().unwrap().undo.is_empty());
    }
    let (dir, mut ws) = fixture();
    let path = dir.path().join("assets/Basic/Panel/A.xml");
    let xml = r#"<component size="100,60"><displayList><graph id="a" xy="2,5" size="10,10"/><graph id="b" xy="40,5" size="20,10"/></displayList></component>"#;
    fs::write(&path, xml).unwrap();
    open(&mut ws, "a1");
    ws.toggle_selection(1);
    ws.group_selection().unwrap();
    let grouped = fs::read_to_string(&path).unwrap();
    assert!(ws.group_layout("vt", 65537).is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), grouped);
    let external = grouped.replace("100,60", "100,61");
    fs::write(&path, &external).unwrap();
    assert!(ws.group_layout("hz", 2).is_err());
    assert!(ws.history(false).is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), external);
}
#[test]
fn clipboard_cross_document_keeps_group_geometry_and_remaps_ids() {
    let (dir, mut ws) = p0_panel(P0_PANEL);
    fs::write(
        dir.path().join("assets/Basic/Panel/B.xml"),
        "<component size=\"200,100\">\n  <displayList/>\n</component>",
    )
    .unwrap();
    ws.select_only(6);
    ws.copy_selection().unwrap();
    let source = ws.doc().unwrap().entry;
    open(&mut ws, "b1");
    assert_ne!(ws.doc().unwrap().entry, source);
    assert!(ws.has_clipboard());
    ws.paste_in_place().unwrap();
    let doc = ws.doc().unwrap();
    assert_eq!(doc.elements.len(), 4);
    assert_eq!(doc.elements[0].attrs["xy"], "42,21");
    assert_eq!(doc.elements[0].attrs["group"], doc.elements[1].id);
    assert_eq!(doc.elements[1].attrs["group"], doc.elements[3].id);
    assert_eq!(doc.elements[2].attrs["group"], doc.elements[3].id);
    assert_eq!(doc.undo.len(), 1);
    ws.paste().unwrap();
    let doc = ws.doc().unwrap();
    assert_eq!(doc.elements[4].attrs["xy"], "52,31");
    assert_ne!(doc.elements[4].id, doc.elements[0].id);
    assert_eq!(doc.elements[4].attrs["group"], doc.elements[5].id);
    ws.history(false).unwrap();
    ws.history(false).unwrap();
    assert!(ws.doc().unwrap().elements.is_empty());
    assert!(
        !ws.any_dirty(),
        "undo must restore self-closing displayList"
    );
    ws.history(true).unwrap();
    assert_eq!(ws.doc().unwrap().elements[0].attrs["xy"], "42,21");
    ws.open(source).unwrap();
    assert!(!ws.doc().unwrap().dirty);
    assert!(ws.doc().unwrap().undo.is_empty());
}

#[test]
fn clipboard_cross_package_checks_cycles_and_preserves_resource_and_relation() {
    let (dir, _) = fixture();
    let assets = dir.path().join("assets");
    let other = assets.join("Other");
    fs::create_dir_all(&other).unwrap();
    fs::write(other.join("package.xml"), r#"<packageDescription id="ijklmnop"><resources><component id="dest" name="Dest.xml" path="/"/><image id="i1" name="Other.png" path="/"/></resources></packageDescription>"#).unwrap();
    fs::write(other.join("Dest.xml"), r#"<component size="100,60"><displayList><graph id="n1_copy" xy="0,0" size="8,8"/></displayList></component>"#).unwrap();
    fs::write(assets.join("Basic/Panel/A.xml"), r#"<component size="100,60"><displayList><image id="img" src="i1" xy="3,4"/><component id="child" src="b1" xy="22,12"><relation target="img" sidePair="left-left"/></component></displayList></component>"#).unwrap();
    let mut ws = Workspace::editor(Project::open(dir.path()).unwrap());
    open(&mut ws, "a1");
    ws.select_only(1);
    ws.copy_selection().unwrap();
    open(&mut ws, "dest");
    assert!(
        ws.paste().is_err(),
        "external relation must not bind by coincidence"
    );
    assert!(!ws.any_dirty());
    open(&mut ws, "a1");
    ws.toggle_selection(0);
    ws.copy_selection().unwrap();
    ws.close();
    open(&mut ws, "b1");
    assert!(ws.paste().unwrap_err().contains("循环"));
    assert!(!ws.any_dirty());
    open(&mut ws, "dest");
    ws.paste_in_place().unwrap();
    ws.flush_tabs(&[ws.active]).unwrap();
    let mut reopened = Workspace::editor(Project::open(dir.path()).unwrap());
    open(&mut reopened, "dest");
    let nodes = &reopened.doc().unwrap().elements;
    assert_ne!(nodes[0].id, nodes[1].id);
    assert_eq!(nodes[1].attrs["pkg"], "abcdefgh");
    assert_eq!(nodes[1].attrs["src"], "i1");
    assert_eq!(nodes[1].attrs["xy"], "3,4");
    assert_eq!(nodes[2].attrs["pkg"], "abcdefgh");
    assert_eq!(nodes[2].attrs["src"], "b1");
    assert_eq!(nodes[3].attrs["target"], nodes[1].id);
}

#[test]
fn array_copy_multi_bounds_and_limits() {
    let xml = r#"<component size="200,120"><displayList>
<graph id="a" name="a" xy="10,6" size="20,16" restrictSize="15,25,12,18" type="rect"/>
<graph id="b" name="b" xy="100,80" size="25,20" type="rect"/>
<graph id="c" name="c" xy="40,26" size="12,10" type="rect"/>
</displayList></component>"#;
    let (_dir, mut ws) = p0_panel(xml);
    ws.select_only(2);
    ws.toggle_selection(0);
    let frame = ws.layout_preview([200, 120]).unwrap();
    let mut start = ws.begin_array(&frame.hits).unwrap();
    let mut spec = Matrix::square(4);
    spec.gaps = [-2, 3];
    spec.counts = [257, 1];
    start.prepare(&ws, spec).unwrap();
    spec.counts = [258, 1];
    assert!(start.prepare(&ws, spec).is_err());
    spec.counts = [257, 1];
    assert!(ws.finish_array(&start, spec).is_err());
    assert!(!ws.any_dirty());
    spec.counts = [2, 2];
    start.prepare(&ws, spec).unwrap();
    ws.finish_array(&start, spec).unwrap();
    let check = |ws: &Workspace| {
        let doc = ws.doc().unwrap();
        assert_eq!(doc.elements.len(), 9);
        assert_eq!(doc.selection(), (3..9).collect::<Vec<_>>());
        for (pair, xy) in doc.elements[3..].chunks_exact(2).zip([
            ["50,6", "80,26"],
            ["10,39", "40,59"],
            ["50,39", "80,59"],
        ]) {
            assert_eq!(pair[0].attrs["xy"], xy[0]);
            assert_eq!(pair[1].attrs["xy"], xy[1]);
            assert_eq!(pair[0].attrs["restrictSize"], "15,25,12,18");
            assert_eq!(pair[0].attrs["size"], "20,16");
            assert_eq!(pair[1].attrs["size"], "12,10");
        }
    };
    check(&ws);
    ws.history(false).unwrap();
    assert!(!ws.any_dirty());
    assert_eq!(ws.doc().unwrap().elements.len(), 3);
    ws.history(true).unwrap();
    check(&ws);
    assert_eq!(fs::read_to_string(&ws.doc().unwrap().path).unwrap(), xml);
}
#[test]
fn array_copy_keeps_group_and_relation_local_to_each_cell() {
    let (dir, _) = fixture();
    let path = dir.path().join("assets/Basic/Panel/A.xml");
    let xml = r#"<component size="240,120">
  <displayList>
    <graph id="a" name="n1_copy" group="g" xy="2,5" size="10,10" type="rect"/>
    <graph id="b" group="g" xy="20,5" size="12,10" type="rect"><relation target="a" sidePair="left-left"/></graph>
    <group id="g" xy="2,5" size="30,10"/>
  </displayList>
</component>"#;
    fs::write(&path, xml).unwrap();
    let mut ws = Workspace::editor(Project::open(dir.path()).unwrap());
    open(&mut ws, "a1");
    ws.select_only(3);
    let hits = fgui_render::Renderer::default()
        .render(&ws.project, "Basic", "a1")
        .unwrap()
        .hits;
    let mut start = ws.begin_array(&hits).unwrap();
    let mut spec = Matrix::square(4);
    spec.column_first = true;
    spec.gaps = [4, 2];
    start.prepare(&ws, spec).unwrap();
    assert!(!ws.any_dirty());
    ws.clear_selection();
    assert!(ws.finish_array(&start, spec).is_err());
    assert!(!ws.any_dirty());
    ws.select_only(3);
    start.prepare(&ws, spec).unwrap();
    ws.finish_array(&start, spec).unwrap();
    let check = |ws: &Workspace| {
        let doc = ws.doc().unwrap();
        let nodes = &doc.elements;
        assert_eq!(nodes.len(), 16);
        let mut used = std::collections::HashSet::new();
        for n in nodes.iter().filter(|e| e.depth == 1) {
            assert!(used.insert(n.id.clone()));
            assert_ne!(n.id, "n1_copy");
        }
        for (cell, xy) in nodes.chunks_exact(4).zip(["2,5", "2,17", "36,5", "36,17"]) {
            assert_eq!(cell[0].attrs["xy"], xy);
            assert_eq!(cell[3].attrs["xy"], xy);
            assert_eq!(cell[0].attrs["group"], cell[3].id);
            assert_eq!(cell[1].attrs["group"], cell[3].id);
            assert_eq!(cell[2].attrs["target"], cell[0].id);
        }
    };
    check(&ws);
    assert_eq!(ws.doc().unwrap().undo.len(), 1);
    ws.history(false).unwrap();
    assert!(!ws.any_dirty());
    ws.history(true).unwrap();
    check(&ws);
    ws.flush_tabs(&[ws.active]).unwrap();
    let mut reopened = Workspace::editor(Project::open(dir.path()).unwrap());
    open(&mut reopened, "a1");
    check(&reopened);
}
#[test]
fn group_copy_paste_keeps_members_together() {
    let (dir, mut ws) = fixture();
    let path = dir.path().join("assets/Basic/Panel/A.xml");
    let xml = r#"<component size="100,60"><displayList><graph id="a" xy="2,5" size="10,10" type="rect"/><graph id="b" xy="40,5" size="20,10" type="rect"/></displayList></component>"#;
    fs::write(&path, xml).unwrap();
    open(&mut ws, "a1");
    ws.toggle_selection(1);
    ws.group_selection().unwrap();
    let grouped = fs::read(&path).unwrap();
    let frame = fgui_render::Renderer::default()
        .render(&ws.project, "Basic", "a1")
        .unwrap();
    ws.marquee(&frame.hits, [0., 0.], [15., 20.], false);
    assert!(ws.doc().unwrap().group_selected());
    ws.copy_selection().unwrap();
    ws.paste().unwrap();
    let doc = ws.doc().unwrap();
    assert_ne!(doc.elements[2].id, doc.elements[5].id);
    assert_eq!(doc.elements[3].attrs["group"], doc.elements[5].id);
    assert_eq!(doc.elements[4].attrs["group"], doc.elements[5].id);
    assert!(doc.group_selected());
    ws.nudge([1, 0]).unwrap();
    assert_eq!(ws.doc().unwrap().elements[3].attrs["xy"], "13,15");
    ws.history(false).unwrap();
    ws.history(false).unwrap();
    assert_eq!(fs::read(&path).unwrap(), grouped);
}
#[test]
fn list_edit_history_and_selection_preview() {
    let (dir, mut ws) = fixture();
    let path = dir.path().join("assets/Basic/Panel/A.xml");
    let xml = r#"<component size="120,100"><displayList><list id="items" xy="0,0" size="120,90" defaultItem="ui://abcdefghb1"><item title="one"/><item title="two"/></list></displayList></component>"#;
    fs::write(&path, xml).unwrap();
    open(&mut ws, "a1");
    ws.pick_item(1).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), xml);
    assert!(ws.doc().unwrap().undo.is_empty());
    ws.list_edit("title", "中文 & title").unwrap();
    ws.list_edit("icon", "ui://abcdefghi1").unwrap();
    ws.list_edit("up", "").unwrap();
    ws.list_edit("add", "").unwrap();
    ws.list_edit("layout", "flow_hz").unwrap();
    ws.list_edit("gaps", "5,3").unwrap();
    let saved = fs::read_to_string(&path).unwrap();
    assert!(saved.contains("中文 &amp; title"));
    assert!(saved.contains("colGap=\"5\""));
    assert!(saved.contains("lineGap=\"3\""));
    assert!(saved.contains("icon=\"ui://abcdefghi1\""));
    ws.list_edit("remove", "").unwrap();
    ws.history(false).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), saved);
    ws.history(true).unwrap();
    for _ in 0..7 {
        ws.history(false).unwrap();
    }
    assert_eq!(fs::read_to_string(&path).unwrap(), xml);
}
#[test]
fn tree_nesting_keeps_descendants_and_undo() {
    let (dir, ws) = fixture();
    let path = dir.path().join("assets/Basic/Panel/A.xml");
    let xml = r#"<component size="100,60"><displayList><tree id="t" xy="0,0" size="100,60"><item title="A" level="0"/><item title="B" level="0"/><item title="C" level="1"/></tree></displayList></component>"#;
    fs::write(&path, xml).unwrap();
    let mut ws = Workspace::editor(ws.project);
    open(&mut ws, "a1");
    ws.select_only(0);
    assert!(ws.list_edit("nest", "").is_err());
    ws.pick_item(1).unwrap();
    ws.list_edit("nest", "").unwrap();
    let levels = |ws: &Workspace| {
        ws.doc()
            .unwrap()
            .list_items()
            .iter()
            .map(|e| e.attrs["level"].clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(levels(&ws), ["0", "1", "2"]);
    ws.list_edit("lift", "").unwrap();
    assert_eq!(levels(&ws), ["0", "0", "1"]);
    ws.history(false).unwrap();
    assert_eq!(levels(&ws), ["0", "1", "2"]);
    ws.history(false).unwrap();
    assert!(!ws.any_dirty());
    assert_eq!(fs::read_to_string(path).unwrap(), xml);
}
#[test]
fn tree_reorders_siblings_with_descendants() {
    let (dir, mut ws) = fixture();
    let path = dir.path().join("assets/Basic/Panel/A.xml");
    let xml = r#"<component size="120,100"><displayList><list id="tree" treeView="true" xy="0,0" size="120,90" defaultItem="ui://abcdefghb1"><item level="0" title="A"/><item level="1" title="A1"/><relation target="" sidePair="width-width"/><item level="2" title="A2"/><item level="0" title="B"/><item level="1" title="B1"/></list></displayList></component>"#;
    fs::write(&path, xml).unwrap();
    open(&mut ws, "a1");
    assert!(ws.list_edit("defaultItem", "ui://abcdefgha1").is_err());
    assert!(ws.list_edit("icon", "ui://abcdefghmissing").is_err());
    assert!(ws.list_edit("up", "").is_err());
    ws.list_edit("down", "").unwrap();
    let doc = ws.doc().unwrap();
    assert_eq!(
        doc.list_items()
            .iter()
            .map(|e| e.attrs["title"].as_str())
            .collect::<Vec<_>>(),
        ["B", "B1", "A", "A1", "A2"]
    );
    assert_eq!(doc.item_index(), 2);
    assert!(ws.list_edit("remove", "").is_err());
    ws.list_edit("remove", "删除").unwrap();
    assert_eq!(ws.doc().unwrap().list_items().len(), 2);
    ws.history(false).unwrap();
    ws.history(false).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), xml);
    ws.pick_item(0).unwrap();
    ws.list_edit("child", "").unwrap();
    assert_eq!(ws.doc().unwrap().list_items()[3].attrs["level"], "1");
    let external = xml.replace("A2", "external");
    fs::write(&path, &external).unwrap();
    assert!(ws.list_edit("title", "other").is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), external);
}
#[test]
fn list_preview_switches_down_page_and_wraps_vertical_flow() {
    let (dir, mut ws) = fixture();
    let base = dir.path().join("assets/Basic/Panel");
    let file = base.join("A.xml");
    let xml = r#"<component size="120,60"><displayList><list id="l" xy="0,0" size="120,42" layout="flow_vt" colGap="5" lineGap="3" defaultItem="ui://abcdefghb1" selectionController="tab"><item/><item/><item/></list></displayList></component>"#;
    fs::write(&file, xml).unwrap();
    fs::write(base.join("B.xml"),r##"<component size="20,18"><controller name="choice" pages="0,up,7,down"/><displayList><graph type="rect" size="10,10" lineSize="0" fillColor="#00ff00" id="mark"><gearDisplay controller="choice" pages="7"/></graph></displayList></component>"##).unwrap();
    open(&mut ws, "a1");
    let mut renderer = fgui_render::Renderer::default();
    let first = renderer.render(&ws.project, "Basic", "a1").unwrap();
    assert_eq!(first.pixels[(3, 2)].0, [0, 255, 0, 255]);
    for (i, pos) in [(1, (3, 23)), (2, (28, 2))] {
        ws.pick_item(i).unwrap();
        renderer.list_selection = ws.doc().unwrap().item_preview.clone();
        let frame = renderer.render(&ws.project, "Basic", "a1").unwrap();
        assert_eq!(frame.pixels[(3, 2)].0, [32, 32, 32, 255]);
        assert_eq!(frame.pixels[pos].0, [0, 255, 0, 255]);
    }
    assert_eq!(fs::read_to_string(&file).unwrap(), xml);
    assert!(ws.doc().unwrap().undo.is_empty());
    ws.list_edit("lineItemCount", "1").unwrap();
    ws.pick_item(1).unwrap();
    renderer.list_selection = ws.doc().unwrap().item_preview.clone();
    let wrapped = renderer.render(&ws.project, "Basic", "a1").unwrap();
    assert_eq!(wrapped.pixels[(28, 2)].0, [0, 255, 0, 255]);
    assert_eq!(wrapped.pixels[(3, 23)].0, [32, 32, 32, 255]);
    ws.history(false).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), xml);
}
#[test]
fn list_empty_template_override_and_clear() {
    let (dir, mut ws) = fixture();
    let file = dir.path().join("assets/Basic/Panel/A.xml");
    let xml = r#"<component size="120,100"><displayList><list id="l" xy="0,0" size="120,90"/></displayList></component>"#;
    fs::write(&file, xml).unwrap();
    open(&mut ws, "a1");
    assert!(ws.list_edit("add", "").is_err());
    ws.list_edit("defaultItem", "ui://abcdefghb1").unwrap();
    ws.list_edit("add", "").unwrap();
    assert_eq!(ws.doc().unwrap().list_items().len(), 1);
    ws.list_edit("url", "ui://abcdefghb1").unwrap();
    assert_eq!(
        ws.doc().unwrap().list_items()[0].attrs["url"],
        "ui://abcdefghb1"
    );
    ws.list_edit("url", "").unwrap();
    assert!(!ws.doc().unwrap().list_items()[0].attrs.contains_key("url"));
    ws.list_edit("remove", "").unwrap();
    assert!(ws.doc().unwrap().list_items().is_empty());
    for _ in 0..5 {
        ws.history(false).unwrap();
    }
    assert_eq!(fs::read_to_string(&file).unwrap(), xml);
}
#[test]
fn transition_seek_is_reversible_and_read_only() {
    let (dir, mut ws) = fixture();
    let path = dir.path().join("assets/Basic/Panel/A.xml");
    let xml = r##"<component size="120,60"><displayList><graph id="g" type="rect" xy="1,2" size="10,10" lineSize="0" fillColor="#ffffff"/></displayList><transition name="slide"><item time="3" target="g" type="XY" tween="true" duration="12" ease="Linear" startValue="10,4" endValue="70,16"/><item time="3" target="g" type="Alpha" tween="true" duration="12" ease="Linear" startValue="1" endValue="0"/></transition></component>"##;
    fs::write(&path, xml).unwrap();
    open(&mut ws, "a1");
    let pkg = &ws.project.packages[0];
    let (comp, _) = ws.project.load_component_snapshot(pkg, "a1").unwrap();
    let clips = fgui_render::Transition::read(&comp);
    assert_eq!(clips[0].duration, 15.);
    let mut renderer = fgui_render::Renderer::default();
    let mut seek = |frame| {
        let snap = clips[0].sample(&comp, frame);
        renderer
            .render_component(&ws.project, pkg, &snap, &Default::default())
            .unwrap()
    };
    assert_eq!(seek(15.).pixels[(71, 17)].0, [32, 32, 32, 255]);
    let mid = seek(9.);
    assert_eq!(mid.hits.rect(0), Some([40, 10, 10, 10]));
    assert!((142..=145).contains(&mid.pixels[(42, 11)].0[0]));
    assert_eq!(seek(0.).hits.rect(0), Some([1, 2, 10, 10]));
    assert_eq!(seek(3.).hits.rect(0), Some([10, 4, 10, 10]));
    assert_eq!(fs::read_to_string(&path).unwrap(), xml);
    assert!(ws.doc().unwrap().undo.is_empty());
}
#[test]
fn transition_preserves_axis_visibility_and_reverse_cycle() {
    let (dir, mut ws) = fixture();
    let path = dir.path().join("assets/Basic/Panel/A.xml");
    let xml = r#"<component size="120,100"><displayList><graph id="g" xy="17,5" size="10,10" visible="false" type="rect"/></displayList><transition name="show"><item type="Visible" target="g" time="0" value="true"/><item type="XY" target="g" time="0" duration="12" tween="true" ease="QuadOut" startValue="-,0" endValue="-,40" repeat="1" yoyo="true"/><item type="Visible" target="g" time="24" value="false"/><item type="Sound" target="g" time="4" value="test"/></transition></component>"#;
    fs::write(&path, xml).unwrap();
    open(&mut ws, "a1");
    let doc = ws.doc().unwrap();
    let base = doc.motion_snapshot(&ws).unwrap();
    let clips = fgui_render::Transition::read(&base);
    let clip = &clips[0];
    assert_eq!((clip.fps, clip.duration, clip.skipped), (24., 24., 1));
    let mut renderer = fgui_render::Renderer::default();
    let mut hit = |frame| {
        renderer
            .render_component(
                &ws.project,
                &ws.project.packages[0],
                &clip.sample(&base, frame),
                &doc.pages,
            )
            .unwrap()
            .hits
            .rect(0)
    };
    assert_eq!(hit(6.), Some([17, 30, 10, 10]));
    assert_eq!(hit(12.), Some([17, 40, 10, 10]));
    assert_eq!(hit(18.), Some([17, 30, 10, 10]));
    assert_eq!(hit(24.), None);
    assert_eq!(hit(0.), Some([17, 0, 10, 10]));
    fs::write(&path, xml.replace("17,5", "18,5")).unwrap();
    assert!(doc.motion_snapshot(&ws).is_err());
}
#[test]
fn motion_samples_pivot_rotation_scale_size_and_color() {
    let (dir, mut ws) = fixture();
    let path = dir.path().join("assets/Basic/Panel/A.xml");
    let xml = r##"<component size="100,80"><displayList><graph id="g" type="rect" xy="20,20" size="20,10" lineSize="0" fillColor="#ff0000"/></displayList><transition name="turn"><item type="Rotation" target="g" time="0" duration="12" tween="true" ease="Linear" startValue="0" endValue="180" repeat="-1"/><item type="Color" target="g" time="0" duration="12" tween="true" ease="Linear" startValue="#ff0000" endValue="#0000ff"/><item type="Pivot" target="g" time="0" value="0.5,0.5"/></transition><transition name="grow"><item type="Size" target="g" time="0" value="24,8"/><item type="Scale" target="g" time="0" value="2,1"/><item type="Pivot" target="g" time="0" value="0.5,0.5"/></transition></component>"##;
    fs::write(&path, xml).unwrap();
    open(&mut ws, "a1");
    let base = ws.doc().unwrap().motion_snapshot(&ws).unwrap();
    let clips = fgui_render::Transition::read(&base);
    let mut renderer = fgui_render::Renderer::default();
    let mut draw = |i: usize, f| {
        renderer
            .render_component(
                &ws.project,
                &ws.project.packages[0],
                &clips[i].sample(&base, f),
                &Default::default(),
            )
            .unwrap()
    };
    let mid = draw(0, 6.);
    assert_eq!(mid.pixels[(30, 16)].0, [128, 0, 128, 255]);
    assert_eq!(mid.pixels[(21, 24)].0, [32, 32, 32, 255]);
    assert_eq!(draw(0, 18.).pixels[(30, 16)].0, [0, 0, 255, 255]);
    let end = draw(1, 0.);
    assert_eq!(end.pixels[(9, 24)].0, [255, 0, 0, 255]);
    assert_eq!(end.pixels[(56, 24)].0, [32, 32, 32, 255]);
    assert_eq!(end.pixels[(25, 29)].0, [32, 32, 32, 255]);
    assert_eq!(fs::read_to_string(path).unwrap(), xml);
}
#[test]
#[ignore = "只读验收需指定 FairyGUI 工程"]
fn motion_loop_project() {
    let project = Project::open(std::path::Path::new(
        &std::env::var("FGUI_BENCH_PROJECT").unwrap(),
    ))
    .unwrap();
    let mut ws = Workspace::new(project);
    let entry = ws
        .entries
        .iter()
        .position(|e| e.name == "RefreshButton.xml")
        .unwrap();
    ws.open(entry).unwrap();
    let doc = ws.doc().unwrap();
    let base = doc.motion_snapshot(&ws).unwrap();
    let clips = fgui_render::Transition::read(&base);
    let clip = &clips[0];
    assert!(clip.looping);
    assert_eq!(clip.skipped, 0);
    let mut renderer = fgui_render::Renderer::default();
    let mut draw = |f| {
        renderer
            .render_component(
                &ws.project,
                &ws.project.packages[ws.entries[entry].package],
                &clip.sample(&base, f),
                &doc.pages,
            )
            .unwrap()
            .pixels
    };
    let a = draw(0.);
    let b = draw(6.);
    let count = a.pixels().zip(b.pixels()).filter(|(a, b)| a != b).count();
    assert!(count > 0);
    assert_eq!(a, draw(24.));
    assert_eq!(b, draw(30.));
    assert!(doc.motion_snapshot(&ws).is_ok());
    println!("quarter-turn changed {count} pixels; 0=24, 6=30");
}
#[test]
fn bezier_bakes_into_portable_spans_and_single_undo() {
    let (dir, ws) = fixture();
    let path = dir.path().join("assets/Basic/Panel/A.xml");
    let xml = r#"<component size="100,100"><displayList><graph id="g" type="rect" xy="0,0" size="5,5"/></displayList><transition name="arc" fps="24"><item time="2" target="g" type="XY" duration="8" tween="true" startValue="0,0" endValue="80,0"/><item type="Alpha" time="1" target="g" value="0.5"/></transition></component>"#;
    fs::write(&path, xml).unwrap();
    let mut ws = Workspace::editor(ws.project);
    open(&mut ws, "a1");
    let mut op = ws.motion_op("bezier", "arc", 0, "0,NaN;80,80").unwrap();
    assert!(ws.save_motion(op.clone()).is_err());
    assert!(!ws.any_dirty());
    op.name = Some("0,80;80,80".into());
    let draft = ws.motion_draft(&op).unwrap();
    let clip = fgui_render::Transition::read(&draft).remove(0);
    for (frame, xy) in [(2., "0,0"), (6., "40,60"), (10., "80,0")] {
        let sample = clip.sample(&draft, frame);
        assert_eq!(sample.display_elements()[0].attrs["xy"], xy);
        assert_eq!(sample.display_elements()[0].attrs["alpha"], "0.5");
    }
    ws.save_motion(op).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), xml);
    ws.history(false).unwrap();
    assert!(!ws.any_dirty());
    ws.history(true).unwrap();
    ws.flush_tabs(&[0]).unwrap();
    let raw = fs::read_to_string(path).unwrap();
    assert_eq!(raw.matches("type=\"XY\"").count(), 8);
    assert_eq!(raw.matches("type=\"Alpha\"").count(), 1);
    let locked = xml.replace("id=\"g\"", "id=\"g\" locked=\"true\"");
    fs::write(&dir.path().join("assets/Basic/Panel/A.xml"), &locked).unwrap();
    ws.reload_active().unwrap();
    let op = ws.motion_op("bezier", "arc", 0, "0,80;80,80").unwrap();
    assert!(ws.save_motion(op).is_err());
    assert!(!ws.any_dirty());
    assert_eq!(
        fs::read_to_string(dir.path().join("assets/Basic/Panel/A.xml")).unwrap(),
        locked
    );
}
#[test]
fn mixed_path_roundtrip_protects_endpoints() {
    let (dir, ws) = fixture();
    let file = dir.path().join("assets/Basic/Panel/A.xml");
    let original = r#"<component size="120,100"><displayList><graph id="g" type="rect" size="5,5" xy="10,5"/></displayList><transition name="arc"><item type="XY" target="g" time="0" duration="8" tween="true" ease="Linear" repeat="1" yoyo="true" startValue="10,5" endValue="90,5"/></transition></component>"#;
    fs::write(&file, original).unwrap();
    let mut ws = Workspace::editor(ws.project);
    open(&mut ws, "a1");
    let raw = "1,0,0,20,40,0,0,0,3,40,0,0,0,0,0,0,2,80,0,0,0,0,0,1";
    let bad = ws
        .motion_op("segments", "arc", 0, &raw.replace("2,80,0", "2,90,0"))
        .unwrap();
    assert!(ws.save_motion(bad).is_err());
    assert!(!ws.any_dirty());
    let op = ws.motion_op("segments", "arc", 0, raw).unwrap();
    ws.save_motion(op).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), original);
    ws.history(false).unwrap();
    assert!(!ws.any_dirty());
    ws.history(true).unwrap();
    ws.flush_tabs(&[0]).unwrap();
    ws.close();
    open(&mut ws, "a1");
    let snap = ws.doc().unwrap().motion_snapshot(&ws).unwrap();
    let clip = fgui_render::Transition::read(&snap).remove(0);
    for (frame, expected) in [(2., "30,25"), (6., "70,5"), (14., "30,25")] {
        assert_eq!(
            clip.sample(&snap, frame).display_elements()[0].attrs["xy"],
            expected
        );
    }
    assert!(fs::read_to_string(file).unwrap().contains(raw));
}
#[test]
fn native_path_save_reopen_reedit_and_clear() {
    let (dir, ws) = fixture();
    let path = dir.path().join("assets/Basic/Panel/A.xml");
    let xml = r#"<component size="120,100"><displayList><graph id="g" type="rect" size="5,5" xy="10,5"/></displayList><transition name="arc"><item type="XY" target="g" time="0" duration="8" tween="true" ease="Linear" startValue="10,5" endValue="90,5"/></transition></component>"#;
    fs::write(&path, xml).unwrap();
    let mut ws = Workspace::editor(ws.project);
    open(&mut ws, "a1");
    let op = ws.motion_op("path", "arc", 0, "10,85;90,85").unwrap();
    ws.save_motion(op).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), xml);
    ws.flush_tabs(&[0]).unwrap();
    ws.close();
    open(&mut ws, "a1");
    let saved = fs::read_to_string(&path).unwrap();
    assert_eq!(saved.matches("<item ").count(), 1);
    let snapshot = ws.doc().unwrap().motion_snapshot(&ws).unwrap();
    let item = snapshot
        .doc
        .root
        .elems()
        .find(|e| e.name == "transition")
        .unwrap()
        .elems()
        .next()
        .unwrap();
    let raw = item.attr("path").unwrap();
    assert_eq!(
        fgui_model::motion_path::controls("10,5", raw).unwrap(),
        "10,85;90,85"
    );
    let mid = |ws: &Workspace| {
        let snap = ws.doc().unwrap().motion_snapshot(ws).unwrap();
        fgui_render::Transition::read(&snap)
            .remove(0)
            .sample(&snap, 4.)
            .display_elements()[0]
            .attrs["xy"]
            .clone()
    };
    assert_eq!(mid(&ws), "50,65");
    let next = ws.motion_op("path", "arc", 0, "10,45;90,45").unwrap();
    ws.save_motion(next).unwrap();
    assert_eq!(mid(&ws), "50,35");
    let clear = ws.motion_op("clear_path", "arc", 0, "解除").unwrap();
    ws.save_motion(clear).unwrap();
    assert_eq!(mid(&ws), "50,5");
    ws.history(false).unwrap();
    ws.history(false).unwrap();
    assert_eq!(mid(&ws), "50,65");
    assert!(!ws.any_dirty());
}
#[test]
fn timing_labels_repeat_yoyo_survive_reload() {
    let (dir, ws) = fixture();
    let path = dir.path().join("assets/Basic/Panel/A.xml");
    let xml = r#"<component size="100,40"><displayList><graph id="g" type="rect" size="5,5" xy="0,0"/></displayList><transition name="run"><item type="XY" target="g" time="0" duration="10" tween="true" ease="Linear" startValue="0,0" endValue="60,0"/><item type="Visible" target="g" time="1" value="true" label="taken"/></transition></component>"#;
    fs::write(&path, xml).unwrap();
    let mut ws = Workspace::editor(ws.project);
    open(&mut ws, "a1");
    let mut op = ws.motion_op("update", "run", 0, "").unwrap();
    for (k, v) in [("repeat", "-2"), ("yoyo", "yes"), ("label", "taken")] {
        op.attrs = Some(BTreeMap::from([(k.into(), v.into())]));
        assert!(ws.save_motion(op.clone()).is_err());
    }
    assert!(!ws.any_dirty());
    op.attrs = Some(
        [
            ("repeat", "1"),
            ("yoyo", "true"),
            ("label", "start"),
            ("endLabel", "end"),
        ]
        .into_iter()
        .map(|(k, v)| (k.into(), v.into()))
        .collect(),
    );
    ws.save_motion(op).unwrap();
    ws.history(false).unwrap();
    assert!(!ws.any_dirty());
    ws.history(true).unwrap();
    ws.flush_tabs(&[0]).unwrap();
    ws.reload_active().unwrap();
    let snap = ws.doc().unwrap().motion_snapshot(&ws).unwrap();
    let clip = fgui_render::Transition::read(&snap).remove(0);
    assert_eq!(
        clip.label_frames(&snap),
        vec![
            ("start".into(), 0.),
            ("taken".into(), 1.),
            ("end".into(), 10.)
        ]
    );
    assert_eq!(
        clip.sample(&snap, 15.).display_elements()[0].attrs["xy"],
        "30,0"
    );
    assert!(fs::read_to_string(path)
        .unwrap()
        .contains("endLabel=\"end\""));
}
#[test]
fn key_batch_multi_lane_scale_collision_and_history() {
    let (dir, ws) = fixture();
    let path = dir.path().join("assets/Basic/Panel/A.xml");
    let xml = r#"<component size="100,100"><displayList><graph id="g" type="rect" xy="0,0" size="5,5"/></displayList><transition name="move"><item time="2" target="g" type="XY" tween="true" duration="4" startValue="0,0" endValue="40,0"/><item type="Alpha" time="4" target="g" tween="true" duration="6" startValue="0" endValue="1"/><item type="Alpha" time="10" target="g" value="0.8"/></transition></component>"#;
    fs::write(&path, xml).unwrap();
    let mut ws = Workspace::editor(ws.project);
    open(&mut ws, "a1");
    let keys = std::collections::BTreeSet::from([0, 1]);
    assert!(ws.key_batch("move", &keys, -3, 1., None).is_err());
    assert!(ws.key_batch("move", &keys, 6, 1., None).is_err());
    assert!(ws.key_batch("move", &keys, 0, 0.01, None).is_err());
    let (base, ops) = ws.key_batch("move", &keys, 1, 2., Some("QuadIn")).unwrap();
    let clip = fgui_render::Transition::read(&base).remove(0);
    assert_eq!(
        clip.sample(&base, 7.).display_elements()[0].attrs["xy"],
        "10,0"
    );
    assert!(!ws.any_dirty());
    ws.apply_key_batch(ops).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), xml);
    ws.history(false).unwrap();
    assert!(!ws.any_dirty());
    ws.history(true).unwrap();
    ws.flush_tabs(&[0]).unwrap();
    let raw = fs::read_to_string(path).unwrap();
    assert_eq!(raw.matches("ease=\"QuadIn\"").count(), 2);
    for k in ["time=\"3\"", "time=\"7\"", "duration=\"12\""] {
        assert!(raw.contains(k), "{raw}");
    }
}
#[test]
fn key_clip_offsets_and_conflict_are_atomic() {
    let (dir, ws) = fixture();
    let path = dir.path().join("assets/Basic/Panel/A.xml");
    let xml = r#"<component size="100,100"><displayList><graph id="g" type="rect" xy="0,0" size="5,5"/></displayList><transition name="move"><item time="2" target="g" type="XY" value="1,2"/><item type="Alpha" time="4" target="g" value="0.5"/><item type="Alpha" time="10" target="g" value="0.8"/></transition></component>"#;
    fs::write(&path, xml).unwrap();
    let mut ws = Workspace::editor(ws.project);
    open(&mut ws, "a1");
    let snap = ws.doc().unwrap().motion_snapshot(&ws).unwrap();
    let keys = snap
        .doc
        .root
        .elems()
        .find(|e| e.name == "transition")
        .unwrap()
        .elems()
        .take(2)
        .cloned()
        .collect::<Vec<_>>();
    assert!(ws.paste_keys("move", 8, &keys).is_err());
    assert!(!ws.any_dirty());
    ws.paste_keys("move", 12, &keys).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), xml);
    ws.history(false).unwrap();
    assert!(!ws.any_dirty());
    ws.history(true).unwrap();
    ws.flush_tabs(&[0]).unwrap();
    let saved = fs::read_to_string(path).unwrap();
    assert_eq!(saved.matches("<item ").count(), 5);
    assert!(saved.contains("time=\"12\"") && saved.contains("time=\"14\""));
}
#[test]
fn shift_keys_across_tracks_is_atomic() {
    let (dir, ws) = fixture();
    let file = dir.path().join("assets/Basic/Panel/A.xml");
    let base = r#"<component size="100,60"><displayList><graph id="box" xy="0,0" size="10,10"/></displayList><transition name="move" fps="24"><item type="XY" time="0" target="box" value="0,0"/><item type="XY" time="1" target="box" tween="true" duration="8" ease="QuartIn" startValue="0,0" endValue="80,0"/><item type="Alpha" time="3" target="box" value="0.4"/></transition></component>"#;
    fs::write(&file, base).unwrap();
    let mut ws = Workspace::editor(ws.project);
    open(&mut ws, "a1");
    assert!(ws.shift_keys("move", 1, -1).is_err());
    assert!(!ws.any_dirty());
    ws.shift_keys("move", 1, 2).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), base);
    ws.history(false).unwrap();
    assert!(!ws.any_dirty());
    ws.history(true).unwrap();
    ws.flush_tabs(&[0]).unwrap();
    let xml = fs::read_to_string(file).unwrap();
    assert!(
        xml.contains("time=\"3\"") && xml.contains("time=\"5\"") && xml.contains("time=\"0\""),
        "{xml}"
    );
}
#[test]
fn motion_edit_draft_and_history() {
    let (dir, mut ws) = fixture();
    let path = dir.path().join("assets/Basic/Panel/A.xml");
    let xml = r#"<component size="120,60"><displayList><graph id="g" xy="2,2" size="10,10" type="rect"/></displayList></component>"#;
    fs::write(&path, xml).unwrap();
    open(&mut ws, "a1");
    let create = ws.motion_op("create", "", 0, "slide").unwrap();
    ws.save_motion(create).unwrap();
    assert_eq!(ws.doc().unwrap().motion_names, ["slide"]);
    let created = fs::read(&path).unwrap();
    let mut add = ws.motion_op("add", "slide", 0, "").unwrap();
    add.attrs = Some(BTreeMap::from([
        ("target".into(), "g".into()),
        ("type".into(), "XY".into()),
        ("time".into(), "3".into()),
        ("duration".into(), "12".into()),
        ("startValue".into(), "2,2".into()),
        ("endValue".into(), "62,14".into()),
        ("ease".into(), "Linear".into()),
    ]));
    // A 64-unit span makes all polynomial midpoints exact, even after XY truncation.
    for (ease, expected) in [
        ("QuartIn", "6,6"),
        ("QuartOut", "62,62"),
        ("QuintIn", "4,4"),
        ("QuintOut", "64,64"),
        ("QuartInOut", "34,34"),
        ("QuintInOut", "34,34"),
    ] {
        let mut changed = add.clone();
        let attrs = changed.attrs.as_mut().unwrap();
        attrs.insert("ease".into(), ease.into());
        attrs.insert("endValue".into(), "66,66".into());
        let probe = ws.motion_draft(&changed).unwrap();
        let clip = fgui_render::Transition::read(&probe).remove(0);
        assert_eq!(
            clip.sample(&probe, 9.).display_elements()[0].attrs["xy"],
            expected,
            "{ease}"
        );
    }
    let draft = ws.motion_draft(&add).unwrap();
    let clip = fgui_render::Transition::read(&draft).remove(0);
    assert_eq!(
        clip.sample(&draft, 9.).display_elements()[0].attrs["xy"],
        "32,8"
    );
    assert_eq!(fs::read(&path).unwrap(), created);
    assert_eq!(ws.doc().unwrap().undo.len(), 1);
    ws.save_motion(add).unwrap();
    let rename = ws.motion_op("rename", "slide", 0, "slide2").unwrap();
    ws.save_motion(rename).unwrap();
    let saved = fs::read(&path).unwrap();
    let remove = ws.motion_op("delete", "slide2", 0, "删除").unwrap();
    ws.save_motion(remove).unwrap();
    assert!(ws.doc().unwrap().motion_names.is_empty());
    ws.history(false).unwrap();
    assert_eq!(fs::read(&path).unwrap(), saved);
    ws.history(true).unwrap();
    for _ in 0..4 {
        ws.history(false).unwrap();
    }
    assert_eq!(fs::read_to_string(&path).unwrap(), xml);
}
#[test]
fn motion_edit_protects_references_and_other_tracks() {
    let (dir, mut ws) = fixture();
    let path = dir.path().join("assets/Basic/Panel/A.xml");
    let xml = r#"<component size="120,60"><controller name="mode" pages="0,up,1,down"><action type="play_transition" transitionName="show"/></controller><displayList><graph id="g" xy="2,2" size="10,10" type="rect"/></displayList><transition name="show"><item type="Sound" time="0" value="tick"/><item type="Rotation" target="g" label="keep" time="2" tween="true" duration="24" repeat="-1" startValue="0" endValue="360" ease="Linear"/></transition></component>"#;
    fs::write(&path, xml).unwrap();
    open(&mut ws, "a1");
    for (action, value) in [
        ("delete", "删除"),
        ("rename", "other"),
        ("create", "show"),
        ("remove", ""),
    ] {
        let op = ws.motion_op(action, "show", 1, value).unwrap();
        assert!(ws.save_motion(op).is_err());
    }
    let mut op = ws.motion_op("update", "show", 1, "").unwrap();
    for (k, v) in [
        ("duration", "0"),
        ("time", "-1"),
        ("startValue", "NaN"),
        ("ease", "bad"),
    ] {
        op.attrs = Some(BTreeMap::from([(k.into(), v.into())]));
        assert!(ws.motion_draft(&op).is_err());
    }
    assert_eq!(fs::read_to_string(&path).unwrap(), xml);
    op.attrs = Some(BTreeMap::from([
        ("time".into(), "4".into()),
        ("duration".into(), "18".into()),
        ("ease".into(), "QuadIn".into()),
        ("endValue".into(), "180".into()),
    ]));
    ws.save_motion(op.clone()).unwrap();
    let saved = fs::read_to_string(&path).unwrap();
    assert_eq!(
        saved,
        xml.replace("time=\"2\"", "time=\"4\"")
            .replace("24", "18")
            .replace("Linear", "QuadIn")
            .replace("360", "180")
    );
    let remove = ws.motion_op("remove", "show", 1, "删除").unwrap();
    ws.save_motion(remove).unwrap();
    ws.history(false).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), saved);
    let outside = saved.replace("tick", "changed");
    fs::write(&path, &outside).unwrap();
    assert!(ws.save_motion(op).is_err());
    assert!(ws.history(false).is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), outside);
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
fn locate_reveals_nested_document_after_search_and_collapse() {
    let (_dir, mut ws) = fixture();
    open(&mut ws, "a1");
    let i = ws.doc().unwrap().entry;
    ws.toggle("Basic/panel");
    ws.filter("ARROW");
    ws.fold_library(None);
    assert_eq!(ws.rows.len(), 1);
    let row = ws.fold_library(Some(i)).unwrap();
    assert_eq!(ws.rows[row].entry, Some(i));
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
#[test]
#[ignore = "只读真实工程，手动测量拖动时的预览渲染耗时"]
fn drag_preview_timing() {
    let root = std::env::var("FGUI_BENCH_PROJECT").unwrap();
    let project = Project::open(std::path::Path::new(&root)).unwrap();
    let mut renderer = fgui_render::Renderer::default();
    for name in ["RelationLabel.xml", "TimelineView.xml", "LibraryView.xml"] {
        let pkg = project.package("Builder").unwrap();
        let key = &pkg
            .info
            .resources
            .iter()
            .find(|r| r.name == name)
            .unwrap()
            .id;
        let frame = renderer.render(&project, "Builder", key).unwrap();
        let comp = project.load_component(pkg, key).unwrap();
        let rows = comp.display_elements();
        let node = frame
            .hits
            .rects()
            .find_map(|(i, _)| {
                rows.iter()
                    .filter(|e| e.depth == 1)
                    .nth(i)
                    .filter(|e| !e.id.is_empty() && e.attrs.contains_key("xy"))
            })
            .unwrap();
        let [x, y] = pair(&node.attrs["xy"]).unwrap();
        let mut times = vec![];
        for step in 1..=20 {
            let op = SetOp {
                package: "Builder".into(),
                component: key.into(),
                element: node.id.clone(),
                attrs: BTreeMap::from([("xy".into(), format!("{},{y}", x + step as f64))]),
                remove: vec![],
            };
            let now = std::time::Instant::now();
            let output = renderer
                .render_preview(&project, "Builder", key, &[op])
                .unwrap();
            times.push(now.elapsed().as_micros());
            assert_eq!(output.pixels.dimensions(), frame.pixels.dimensions());
        }
        times.sort();
        println!("{name}: median {} us p95 {} us", times[9], times[18]);
    }
}

#[test]
fn component_entry_resolves_same_and_cross_package_and_rejects_plain_nodes() {
    let dir = tempfile::tempdir().unwrap();
    let pkg = dir.path().join("assets/Basic");
    let other = dir.path().join("assets/Icons");
    fs::create_dir_all(pkg.join("Panel")).unwrap();
    fs::create_dir_all(other.join("Widgets")).unwrap();
    fs::write(
        pkg.join("package.xml"),
        r#"<packageDescription id="abcdefgh"><resources><component id="a1" name="A.xml" path="/Panel/"/><component id="b1" name="B.xml" path="/Panel/"/></resources></packageDescription>"#,
    )
    .unwrap();
    fs::write(
        other.join("package.xml"),
        r#"<packageDescription id="ijklmnop"><resources><component id="c1" name="C.xml" path="/Widgets/"/></resources></packageDescription>"#,
    )
    .unwrap();
    fs::write(
        other.join("Widgets/C.xml"),
        r#"<component size="20,20"><displayList><graph id="dot" size="2,2" type="rect"/></displayList></component>"#,
    )
    .unwrap();
    fs::write(
        pkg.join("Panel/B.xml"),
        r#"<component size="50,50"><displayList/></component>"#,
    )
    .unwrap();
    fs::write(
        pkg.join("Panel/A.xml"),
        r#"<component size="120,80"><displayList><component id="same" xy="0,0" src="b1"/><component id="cross" xy="30,0" src="c1" pkg="ijklmnop"/><graph id="plain" xy="60,0" size="5,5" type="rect"/><component id="broken" xy="70,0"/><component id="plain-ref" xy="80,0" src="nope"/></displayList></component>"#,
    )
    .unwrap();
    let mut ws = Workspace::editor(
        Project::open(dir.path())
            .unwrap()
            .with_journal_dir(dir.path().join("logs")),
    );
    open(&mut ws, "a1");
    let b = ws.entries.iter().position(|e| e.id == "b1").unwrap();
    let c = ws.entries.iter().position(|e| e.id == "c1").unwrap();
    assert_eq!(ws.component_entry(0).unwrap(), b);
    assert_eq!(ws.component_entry(1).unwrap(), c);
    for row in [2, 3, 4] {
        assert!(ws.component_entry(row).is_err(), "row {row}");
    }
    // 双击入口只解析目标，不改变当前文档或写入。
    assert_eq!(
        ws.doc().unwrap().entry,
        ws.entries.iter().position(|e| e.id == "a1").unwrap()
    );
    assert!(!ws.any_dirty());
}
#[test]
fn layer_drag_reorder_moves_selected_element_and_undoes_cleanly() {
    let xml = r#"<component size="100,60">
  <displayList>
    <graph id="a" name="a" xy="0,0" size="10,10" type="rect"/>
    <graph id="b" name="b" xy="10,0" size="10,10" type="rect"/>
    <graph id="c" name="c" xy="20,0" size="10,10" type="rect"/>
  </displayList>
</component>"#;
    let (dir, mut ws) = p0_panel(xml);
    let path = dir.path().join("assets/Basic/Panel/A.xml");
    let order = |ws: &Workspace| {
        ws.doc()
            .unwrap()
            .elements
            .iter()
            .filter(|e| e.depth == 1)
            .map(|e| e.id.clone())
            .collect::<Vec<_>>()
    };
    ws.reorder_layer(0, 2).unwrap();
    assert_eq!(order(&ws), ["b", "c", "a"]);
    assert_eq!(ws.doc().unwrap().selection(), vec![2]);
    assert!(ws.doc().unwrap().dirty);
    ws.reorder_layer(0, 1).unwrap();
    assert_eq!(order(&ws), ["c", "b", "a"]);
    assert_eq!(ws.doc().unwrap().selection(), vec![1]);
    ws.history(false).unwrap();
    assert_eq!(order(&ws), ["b", "c", "a"]);
    ws.history(false).unwrap();
    assert_eq!(order(&ws), ["a", "b", "c"]);
    assert!(!ws.any_dirty());
    ws.history(true).unwrap();
    assert_eq!(order(&ws), ["b", "c", "a"]);
    assert_eq!(fs::read_to_string(&path).unwrap(), xml);
    let locked = xml.replace(r#"id="b" name="b""#, r#"id="b" name="b" locked="true""#);
    let (_dir, mut ws) = p0_panel(&locked);
    assert!(ws.reorder_layer(1, 0).is_err());
    assert!(!ws.any_dirty());
    let grouped = xml.replace(r#"id="b" name="b""#, r#"id="b" name="b" group="g""#);
    let (_dir, mut ws) = p0_panel(&grouped);
    assert!(ws.reorder_layer(1, 0).is_err());
    assert!(!ws.any_dirty());
    assert!(ws.reorder_layer(0, 0).is_ok());
    assert!(!ws.any_dirty());
}

#[test]
fn layer_drag_reorders_multi_selection_block_and_undoes() {
    let xml = r#"<component size="100,60">
  <displayList>
    <graph id="a" name="a" xy="0,0" size="10,10" type="rect"/>
    <graph id="b" name="b" xy="10,0" size="10,10" type="rect"/>
    <graph id="c" name="c" xy="20,0" size="10,10" type="rect"/>
    <graph id="d" name="d" xy="30,0" size="10,10" type="rect"/>
  </displayList>
</component>"#;
    let (_dir, mut ws) = p0_panel(xml);
    let order = |ws: &Workspace| {
        ws.doc()
            .unwrap()
            .elements
            .iter()
            .filter(|e| e.depth == 1)
            .map(|e| e.id.clone())
            .collect::<Vec<_>>()
    };
    // 选中 a、b 整块拖到 d 之后：c、d、a、b。
    ws.reorder_layers(&[0, 1], 3, true).unwrap();
    assert_eq!(order(&ws), ["c", "d", "a", "b"]);
    assert_eq!(ws.doc().unwrap().selection(), vec![2, 3]);
    assert!(ws.doc().unwrap().dirty);
    ws.history(false).unwrap();
    assert_eq!(order(&ws), ["a", "b", "c", "d"]);
    assert!(!ws.any_dirty());
    // 单行拖到 a 之前：d、a、b、c。
    ws.reorder_layers(&[3], 0, false).unwrap();
    assert_eq!(order(&ws), ["d", "a", "b", "c"]);
    assert_eq!(ws.doc().unwrap().selection(), vec![0]);
    ws.history(false).unwrap();
    assert_eq!(order(&ws), ["a", "b", "c", "d"]);
    assert!(!ws.any_dirty());
    // 拖到自身块内无变化、不写历史。
    ws.reorder_layers(&[1, 2], 1, false).unwrap();
    assert_eq!(order(&ws), ["a", "b", "c", "d"]);
    assert!(!ws.any_dirty());
    let locked = xml.replace(r#"id="b" name="b""#, r#"id="b" name="b" locked="true""#);
    let (_dir, mut ws) = p0_panel(&locked);
    assert!(ws.reorder_layers(&[1], 0, false).is_err());
    assert!(ws.reorder_layers(&[0, 1], 3, true).is_err());
    assert!(!ws.any_dirty());
}

#[test]
fn marquee_selects_intersecting_roots_and_shift_adds() {
    let (dir, mut ws) = fixture();
    let path = dir.path().join("assets/Basic/Panel/A.xml");
    let xml = r#"<component size="140,80"><displayList><graph id="a" xy="5,5" size="10,10" type="rect"/><graph id="b" xy="35,20" size="20,10" type="rect"/><graph id="c" xy="95,30" size="10,10" type="rect"/></displayList></component>"#;
    fs::write(&path, xml).unwrap();
    open(&mut ws, "a1");
    let mut renderer = fgui_render::Renderer::default();
    let frame = renderer.render(&ws.project, "Basic", "a1").unwrap();
    // 选框只与 b 的左下角相交（b 右缘/上缘均在框外），旧的全包含口径会漏掉它。
    let before = ws.doc().unwrap().selection();
    assert_eq!(
        ws.marquee_preview(&frame.hits, [20., 25.], [40., 30.], false),
        vec![1]
    );
    assert_eq!(ws.doc().unwrap().selection(), before);
    ws.marquee(&frame.hits, [20., 25.], [40., 30.], false);
    assert_eq!(ws.doc().unwrap().selection(), vec![1]);
    assert_eq!(
        ws.marquee_preview(&frame.hits, [0., 0.], [10., 10.], true),
        vec![0, 1]
    );
    ws.marquee(&frame.hits, [0., 0.], [10., 10.], true);
    assert_eq!(ws.doc().unwrap().selection(), vec![0, 1]);
    assert_eq!(fs::read_to_string(&path).unwrap(), xml);
    assert!(!ws.any_dirty());
}
