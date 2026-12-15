use fgui_model::Project;
use fgui_render::Renderer;
use std::{fs, path::Path};

fn fixture(bytes: &[u8], size: &str, list: &str) -> (tempfile::TempDir, Project) {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("assets/P");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("package.xml"),r#"<packageDescription id="abcdefgh"><resources><component id="a" name="Panel.xml" path="/"/><movieclip id="m" name="clip.jta" path="/"/></resources></packageDescription>"#).unwrap();
    fs::write(
        dir.join("Panel.xml"),
        format!(r#"<component size="{size}"><displayList>{list}</displayList></component>"#),
    )
    .unwrap();
    fs::write(dir.join("clip.jta"), bytes).unwrap();
    let project = Project::open(tmp.path()).unwrap();
    (tmp, project)
}

fn sequence() -> Vec<u8> {
    let mut png = std::io::Cursor::new(Vec::new());
    image::RgbaImage::from_pixel(1, 1, image::Rgba([255, 0, 0, 255]))
        .write_to(&mut png, image::ImageFormat::Png)
        .unwrap();
    let mut data = b"\0\x05yytou\0\0\0f".to_vec();
    data.extend([10, 0, 0, 0, 0, 0, 0, 0, 0, 3, 0, 1, 2, 3, 1, 0, 3]);
    for row in [
        [0i16, 0, 0, 1, 1, 0],
        [1, 1, 0, 1, 1, 0],
        [0, 0, 0, 0, 0, -1],
    ] {
        data.extend(row.into_iter().flat_map(i16::to_be_bytes));
    }
    data.extend([0, 1]);
    data.extend((png.get_ref().len() as i32).to_be_bytes());
    data.extend(png.into_inner());
    data
}

#[test]
fn swing_repeat_blank_trimmed_and_stopped_instances() {
    let (_tmp, project) = fixture(
        &sequence(),
        "9,2",
        r#"<movieclip id="n" src="m" size="6,2"/><loader id="b" url="ui://abcdefghm" xy="6,0" frame="1" playing="false"/>"#,
    );
    let mut r = Renderer::default();
    let pkg = &project.packages[0];
    let base = project.load_component(pkg, "a").unwrap();
    for (time, x, next) in [
        (0, 0, 200),
        (199, 0, 200),
        (200, 2, 500),
        (500, 6, 700),
        (700, 2, 1000),
        (1000, 0, 1500),
        (1499, 0, 1500),
        (1500, 2, 1800),
        (200, 2, 500),
    ] {
        let frame = r
            .render_at(
                &project,
                pkg,
                &base,
                &Default::default(),
                &Default::default(),
                time,
            )
            .unwrap();
        assert!(frame.warnings.is_empty(), "{:?}", frame.warnings);
        assert_eq!(r.next_movieclip_ms(), Some(next));
        for px in 0..9 {
            assert_eq!(
                frame.pixels[(px, 0)][0] == 255,
                px == 7 || (x < 6 && (x..x + 2).contains(&px)),
                "t={time}, x={px}"
            );
        }
    }
    let design = r.render(&project, "P", "a").unwrap();
    assert_eq!(design.pixels[(0, 0)][0], 255);
    assert_eq!(r.next_movieclip_ms(), None);
}

#[test]
fn single_frame_clamps_seeks_and_never_schedules_redraw() {
    let bytes = sequence();
    let state = fgui_model::movieclipedit::parse_bytes(&bytes).unwrap();
    let edit = fgui_model::MovieclipEdit {
        fps: state.fps,
        fps_raw: state.fps_raw,
        speed: state.speed,
        repeat_delay: state.repeat_delay,
        swing: true,
        width: state.width,
        height: state.height,
        frames: state.frames[..1].to_vec(),
        textures: state.textures,
    };
    let single = fgui_model::movieclipedit::build_bytes(&bytes, &edit).unwrap();
    let (_tmp, project) = fixture(&single, "3,1", r#"<movieclip id="n" src="m" frame="99"/>"#);
    let pkg = &project.packages[0];
    let clip = fgui_render::MovieClip::load(&pkg.resource_path("m").unwrap()).unwrap();
    assert_eq!(clip.frame_start_ms(99), 0);
    let mut r = Renderer::default();
    let base = project.load_component(pkg, "a").unwrap();
    let frame = r
        .render_at(
            &project,
            pkg,
            &base,
            &Default::default(),
            &Default::default(),
            1000,
        )
        .unwrap();
    assert_eq!(frame.pixels[(0, 0)][0], 255);
    assert_eq!(r.next_movieclip_ms(), None);
}

#[test]
fn corrupt_clip_reports_resource_and_keeps_rendering() {
    let (_tmp, project) = fixture(
        b"bad",
        "4,2",
        r#"<movieclip id="n" src="m"/><graph id="g" type="rect" xy="2,0" size="2,2" lineSize="0"/>"#,
    );
    let frame = Renderer::default().render(&project, "P", "a").unwrap();
    assert_eq!(frame.hits.hit_test(3., 1.), Some(1));
    assert!(
        frame.warnings.iter().any(|s| s.contains("clip.jta")),
        "{:?}",
        frame.warnings
    );
}

#[test]
#[ignore = "set FGUI_UI to the canonical editor UI project"]
fn loading_testview() {
    let root = std::env::var("FGUI_UI").unwrap();
    let bytes = fs::read(Path::new(&root).join("assets/Builder/images/loading.jta")).unwrap();

    let mut r = Renderer::default();
    r.backdrop = Some([153; 3]);
    let (_tmp, project) = fixture(&bytes, "21,19", r#"<movieclip id="n" src="m"/>"#);
    let pkg = &project.packages[0];
    let base = project.load_component(pkg, "a").unwrap();
    for i in 0..6 {
        let frame = r
            .render_at(
                &project,
                pkg,
                &base,
                &Default::default(),
                &Default::default(),
                i * 82,
            )
            .unwrap();
        assert_eq!(r.next_movieclip_ms(), Some((i + 1) * 82));
        assert!(frame.warnings.is_empty(), "{:?}", frame.warnings);
        assert_eq!(frame.hits.rect(0), Some([0, 0, 21, 19]));
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
            "../../refs/runtime-mc/ref/Builder__McProbe__mc_mc_f{i}.png"
        ));
        let reference = image::open(path).unwrap().into_rgb8();
        assert_eq!(frame.pixels.dimensions(), reference.dimensions());
        let max = frame
            .pixels
            .pixels()
            .zip(reference.pixels())
            .flat_map(|(a, b)| (0..3).map(move |c| a[c].abs_diff(b[c])))
            .max()
            .unwrap();
        eprintln!("frame {i}: max RGB error {max}");
        assert!(max <= 12);
    }
}
