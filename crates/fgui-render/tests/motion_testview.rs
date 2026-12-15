//! Lossless flat-color encoding of two independent FairyGUI TestView runs.
//! Each row is [measured seconds, blended RGB, scaled half-open bounds, tinted RGB].
//! The source captures were checked pixel-for-pixel against this representation.
use fgui_model::Project;
use fgui_render::{Renderer, Transition};
use std::fs;

type Sample = (f64, [u8; 3], [u32; 4], [u8; 3]);
const BACKGROUND: [u8; 3] = [56; 3];
const SCALE: [u8; 3] = [56, 214, 176];

#[test]
fn testview_alpha_scale_and_color_at_measured_times() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("assets/P");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("package.xml"),
        concat!(
            r#"<packageDescription id="abcdefgh"><resources>"#,
            r#"<component id="a" name="Probe.xml" path="/"/>"#,
            "</resources></packageDescription>"
        ),
    )
    .unwrap();
    fs::write(
        dir.join("Probe.xml"),
        include_bytes!("fixtures/motion/Probe.xml"),
    )
    .unwrap();
    let project = Project::open(tmp.path()).unwrap();
    let pkg = &project.packages[0];
    let base = project.load_component(pkg, "a").unwrap();
    let clips = Transition::read_linked(&project, pkg, &base);
    let clip = &clips[0];
    assert_eq!((clip.fps, clip.duration, clip.skipped), (24., 12., 0));
    let mut renderer = Renderer::default();
    renderer.backdrop = Some(BACKGROUND);
    let captures: [Sample; 28] =
        serde_json::from_str(include_str!("fixtures/motion/testview.json")).unwrap();
    for (run, samples) in captures.chunks_exact(14).enumerate() {
        let mut exact_bounds = 0;
        let mut end = None;
        for (n, &(elapsed, fade, bounds, tint)) in samples.iter().enumerate() {
            let frame = elapsed * clip.fps;
            assert_eq!(frame.round() as usize, n);
            let rendered = renderer
                .render_transition(&project, pkg, &base, &Default::default(), clip, frame)
                .unwrap();
            assert!(rendered.warnings.is_empty());
            let pixels = rendered.pixels;
            assert_eq!(pixels.dimensions(), (192, 64));
            let [left, top, right, bottom] = bounds;
            let mut errors = 0;
            for (x, y, pixel) in pixels.enumerate_pixels() {
                assert_eq!(pixel[3], 255);
                let rgb = [pixel[0], pixel[1], pixel[2]];
                let expected = match (x, y) {
                    (8..=55, 8..=55) => fade,
                    (136..=183, 8..=55) => tint,
                    (64..=127, _) => {
                        assert!(rgb == SCALE || rgb == BACKGROUND);
                        let inside = (left..right).contains(&x) && (top..bottom).contains(&y);
                        if inside != (rgb == SCALE) {
                            // Near a half-pixel crossing the callback and render clocks can
                            // straddle a raster boundary. Only the outermost ring may differ.
                            assert!(
                                (left - 1..=right).contains(&x)
                                    && (top - 1..=bottom).contains(&y)
                                    && !((left + 1..right - 1).contains(&x)
                                        && (top + 1..bottom - 1).contains(&y)),
                                "run={run} frame={n} scale error at {x},{y}"
                            );
                            errors += 1;
                        }
                        continue;
                    }
                    _ => BACKGROUND,
                };
                assert!(
                    rgb.iter().zip(expected).all(|(a, b)| a.abs_diff(b) <= 1),
                    "run={run} frame={n} at {x},{y}: {rgb:?} vs {expected:?}"
                );
            }
            assert!(
                errors * 200 <= 192 * 64,
                "run={run} frame={n}: {errors} pixels"
            );
            exact_bounds += usize::from(errors == 0);
            if n == 12 {
                end = Some(pixels);
            } else if n == 13 {
                assert_eq!(end.as_ref(), Some(&pixels));
            }
        }
        assert!(
            exact_bounds >= 12,
            "run={run}: only {exact_bounds}/14 exact scale masks"
        );
    }
}
