//! Official TestView captures: elapsed seconds and the four left edges of
//! 8x8 squares. These data reconstruct all 66 reference images losslessly.
use fgui_model::Project;
use fgui_render::{Renderer, Transition};
use std::fs;

const PARENT: &str = include_str!("fixtures/motion/Parent.xml");
const CHILD: &str = include_str!("fixtures/motion/Child.xml");
const ORIGINAL: &str = include_str!("fixtures/motion/nested.json");
const CONTROL: &str = include_str!("fixtures/motion/control.json");
const FINITE: &str = include_str!("fixtures/motion/finite.json");

fn fixture(
    parent: &str,
    child: &str,
) -> (
    tempfile::TempDir,
    Project,
    fgui_model::Component,
    Transition,
) {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("assets/P");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("package.xml"),
        concat!(
            r#"<packageDescription id="abcdefgh"><resources>"#,
            r#"<component id="a" name="Parent.xml" path="/"/>"#,
            r#"<component id="au3ng" name="MenuBar.xml" path="/"/>"#,
            "</resources></packageDescription>"
        ),
    )
    .unwrap();
    fs::write(dir.join("Parent.xml"), parent).unwrap();
    fs::write(dir.join("MenuBar.xml"), child).unwrap();
    let project = Project::open(tmp.path()).unwrap();
    let pkg = &project.packages[0];
    let base = project.load_component(pkg, "a").unwrap();
    let clip = Transition::read_linked(&project, pkg, &base).remove(0);
    assert_eq!(clip.skipped, 0);
    (tmp, project, base, clip)
}

// Return exact frame counts for the two children, parent yoyo and parent clock.
fn compare(parent: &str, child: &str, trace: &str) -> [usize; 4] {
    let (_tmp, project, base, clip) = fixture(parent, child);
    let pkg = &project.packages[0];
    let samples: [(f64, [u32; 4]); 22] = serde_json::from_str(trace).unwrap();
    let mut renderer = Renderer::default();
    renderer.backdrop = Some([56; 3]);
    let colors = [
        [101, 173, 250, 255],
        [101, 173, 250, 255],
        [56, 214, 176, 255],
        [232, 134, 66, 255],
    ];
    let mut matches = [0; 4];
    let mut forward = Vec::new();
    for n in (0..samples.len()).chain((0..samples.len()).rev()) {
        let (seconds, edges) = samples[n];
        assert_eq!((seconds * 24.).round() as usize, n);
        let frame = seconds * clip.fps;
        let rendered = renderer
            .render_transition(&project, pkg, &base, &Default::default(), &clip, frame)
            .unwrap();
        assert!(rendered.warnings.is_empty());
        assert_eq!(rendered.pixels.dimensions(), (64, 48));
        if forward.len() == samples.len() {
            assert_eq!(rendered.pixels, forward[n], "reverse seek at {frame}");
            continue;
        }
        let mut exact = [true; 4];
        for (x, y, pixel) in rendered.pixels.enumerate_pixels() {
            let row = (y / 12) as usize;
            let left = edges[row];
            let expected = if (2..10).contains(&(y % 12)) && (left..left + 8).contains(&x) {
                colors[row]
            } else {
                [56, 56, 56, 255]
            };
            exact[row] &= pixel.0 == expected;
        }
        for (total, hit) in matches.iter_mut().zip(exact) {
            *total += usize::from(hit);
        }
        forward.push(rendered.pixels);
    }
    matches
}

fn child_at_24() -> String {
    CHILD.replace(r#"fps="12""#, r#"fps="24""#)
}

fn finite_parent() -> String {
    PARENT
        .lines()
        .filter(|l| !l.contains(r#"value="move,0""#))
        .collect::<Vec<_>>()
        .join("\n")
        .replace("move,-1", "move,3")
}

#[test]
fn finite_repeats_and_yoyo_at_24_fps() {
    let parent = finite_parent();
    assert_eq!(compare(&parent, &child_at_24(), FINITE), [22; 4]);
}

fn mixed_counts() -> [[usize; 4]; 2] {
    let swapped = PARENT
        .replace(r#"fps="24""#, r#"fps="12""#)
        .replace("move,-1", "move,4");
    [
        compare(PARENT, CHILD, ORIGINAL),
        compare(&swapped, &child_at_24(), CONTROL),
    ]
}

#[test]
fn sdk_nested_coordinates() {
    // Captured from the SDK at the same timestamps as the independent TestView images.
    let edges: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/motion/sdk-edges.json")).unwrap();
    let swapped = PARENT
        .replace(r#"fps="24""#, r#"fps="12""#)
        .replace("move,-1", "move,4");
    let child = child_at_24();
    let finite = finite_parent();
    for (name, xml, sub) in [
        ("Mixed", PARENT, CHILD),
        ("Control", swapped.as_str(), child.as_str()),
        ("Finite", finite.as_str(), child.as_str()),
    ] {
        assert_eq!(
            compare(xml, sub, &edges[name].to_string()),
            [22; 4],
            "{name}"
        );
    }
}

// Track the independent reference disagreement even when the strict check is skipped.
// The SDK test above still requires the renderer to match every SDK sample exactly.
#[test]
fn official_traces_differ_only_at_known_child_edges() {
    let sdk: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/motion/sdk-edges.json")).unwrap();
    for (name, trace, known) in [
        ("Mixed", ORIGINAL, [14, 18]),
        ("Control", CONTROL, [14, 16]),
    ] {
        let official: [(f64, [i32; 4]); 22] = serde_json::from_str(trace).unwrap();
        let reference: [(f64, [i32; 4]); 22] = serde_json::from_value(sdk[name].clone()).unwrap();
        for (i, ((time, actual), (sdk_time, expected))) in
            official.into_iter().zip(reference).enumerate()
        {
            assert_eq!(time, sdk_time);
            for row in 0..4 {
                let diff = expected[row] - actual[row];
                if row == 1 && known.contains(&i) {
                    assert!((0..=1).contains(&diff), "{name} sample {i}: {diff}");
                } else {
                    assert_eq!(diff, 0, "{name} sample {i} row {row}");
                }
            }
        }
    }
}

#[test]
#[ignore = "Four TestView edges differ by one pixel from both SDK and native playback"]
fn mixed_fps_strict_parity() {
    assert_eq!(mixed_counts(), [[22; 4]; 2]);
}

#[test]
fn sdk_early_limit_repeats_but_single_play_holds() {
    let child = child_at_24();
    let early = PARENT.replace(r#"time="7""#, r#"time="4""#);
    let once = early.replace("move,-1", "move,1");
    for (xml, repeat) in [(&early, true), (&once, false)] {
        let (_tmp, project, base, clip) = fixture(xml, &child);
        let pkg = &project.packages[0];
        assert_eq!(clip.looping, repeat);
        let samples: [(f64, [u32; 4]); 22] = serde_json::from_str(ORIGINAL).unwrap();
        let mut renderer = Renderer::default();
        for (i, (at, _)) in samples.iter().enumerate().take(10).skip(4) {
            let frame = renderer
                .render_transition(
                    &project,
                    pkg,
                    &base,
                    &Default::default(),
                    &clip,
                    at * clip.fps,
                )
                .unwrap();
            let x = frame
                .pixels
                .rows()
                .nth(16)
                .unwrap()
                .position(|px| px.0[2] == 250)
                .unwrap();
            assert_eq!(x, if repeat { [9, 17][i % 2] } else { 24 });
        }
    }
}
