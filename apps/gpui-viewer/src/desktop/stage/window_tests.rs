//! Real GPUI window, isolated project, application-local input only.
use super::*;
use crate::input;
use gpui::{
    App, Application, Entity, Focusable, Keystroke, Modifiers, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, PlatformInput, Window, WindowBounds, WindowOptions,
};
use std::{fs, path::Path};

// Windows can report CW_USEDEFAULT as the size of a never-shown window.
struct FixtureWindow(Entity<Editor>);
impl Render for FixtureWindow {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex_none()
            .w(px(1320.))
            .h(px(800.))
            .child(self.0.clone())
    }
}
#[test]
#[ignore = "需要原生图形会话，单独运行"]
fn native_canvas_window() {
    let temp = tempfile::tempdir().unwrap();
    let assets = temp.path().join("assets/Basic");
    fs::create_dir_all(&assets).unwrap();
    fs::write(assets.join("package.xml"),r#"<packageDescription id="abcdefgh"><resources><component id="a1" name="A.xml" path="/"/><image id="i1" name="sample.png" path="/"/><font id="glyph19" name="sample.fnt" path="/"/><component id="z1" name="Z.xml" path="/"/><sound id="s1" name="tone.wav" path="/"/><movieclip id="m1" name="sample.jta" path="/"/><component id="rt" name="Runtime.xml" path="/"/><component id="panel" name="Panel.xml" path="/"/><component id="sl" name="Slider.xml" path="/"/><component id="pg" name="Progress.xml" path="/"/><component id="cb" name="Choice.xml" path="/"/><component id="form" name="Form.xml" path="/"/><component id="opts" name="Settings.xml" path="/"/></resources></packageDescription>"#).unwrap();
    let mut jta = b"\0\x05yytou\0\0\0f".to_vec();
    jta.extend([10, 0, 0, 0, 0, 0, 0, 0, 0, 9, 0, 7, 1, 0, 0, 0, 2]);
    for row in [[0i16, 0, 0, 9, 7, 0], [0, 0, 0, 0, 0, -1]] {
        jta.extend(row.into_iter().flat_map(i16::to_be_bytes));
    }
    let settings = r##"<component size="120,160" overflow="scroll"><controller name="mode" pages="a,First,b,Second"/><displayList>
        <component id="slider" src="sl" size="100,16" xy="5,10"><Slider value="25" max="100"/></component>
        <component id="meter" src="pg" size="100,16" xy="5,35"><ProgressBar value="25" max="100"/></component>
        <component id="pick" src="cb" size="100,20" xy="5,80"><ComboBox title="A" selectionController="mode"><item title="A"/><item title="B"/></ComboBox></component>
        <graph id="light" type="rect" xy="5,55" size="12,10" fillColor="#ffff00"><gearDisplay controller="mode" pages="b"/></graph>
        <graph id="end" type="rect" xy="5,210" size="10,10" fillColor="#ffffff"/>
    </displayList></component>"##;
    fs::write(assets.join("Settings.xml"), settings).unwrap();

    image::RgbaImage::new(9, 7)
        .save(assets.join("sample.png"))
        .unwrap();
    fs::write(assets.join("sample.fnt"),"info creator=UIBuilder size=10 colored=true\ncommon lineHeight=10\nchar id=48 img=i1 x=0 y=0 width=8 height=10 xoffset=0 yoffset=0 xadvance=9\n").unwrap();
    let png = fs::read(assets.join("sample.png")).unwrap();
    jta.extend([0, 1]);
    jta.extend((png.len() as i32).to_be_bytes());
    jta.extend(png);
    fs::write(assets.join("sample.jta"), jta).unwrap();
    fs::write(assets.join("Z.xml"),r#"<component size="30,20"><displayList><graph id="box" type="rect" size="5,5"/></displayList><transition name="pulse" frameRate="12"><item type="Alpha" time="0" target="box" tween="true" duration="12" startValue="1" endValue="0"/></transition></component>"#).unwrap();
    let mut wav=b"RIFF\x64\x06\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0\x40\x1f\0\0\x80\x3e\0\0\x02\0\x10\0data\x40\x06\0\0".to_vec();
    // Long silent PCM keeps all voices observable during the concurrency assertions.
    let bytes = 80000u32;
    wav[4..8].copy_from_slice(&(bytes + 36).to_le_bytes());
    wav[40..44].copy_from_slice(&bytes.to_le_bytes());
    wav.resize(44 + bytes as usize, 0);
    fs::write(assets.join("tone.wav"), wav).unwrap();
    fs::write(assets.join("Runtime.xml"),r##"<component size="40,20" extention="Button"><controller name="button" pages="0,up,1,down,2,over,3,selectedOver"/><displayList><graph id="fill" type="rect" size="40,20" fillColor="#ff0000"><gearColor controller="button" pages="1,2,3" values="#00ff00|#0000ff|#ffffff"/></graph></displayList><Button mode="Radio"/></component>"##).unwrap();
    fs::write(assets.join("Panel.xml"),r##"<component size="75,40"><controller name="local" pages="0,off,1,on"><action type="play_transition" transitionName="slide" toPage="1" stopOnExit="true"/></controller><controller name="highlight" pages="0,up,1,down"/><displayList><graph id="lit" xy="1,1" size="6,6" type="rect" fillColor="#ff00ff"><gearDisplay controller="highlight" pages="1"/></graph><component id="same" src="rt" xy="10,5"><Button controller="local" page="1" sound="ui://abcdefghs1" soundVolume="0.2"/></component><graph id="marker" xy="55,5" size="10,10" type="rect" fillColor="#ffff00"><gearDisplay controller="local" pages="1"/></graph><graph id="swatch" type="rect" xy="5,27" size="10,9" fillColor="#0000ff"/></displayList><transition name="slide" fps="24"><item type="Sound" time="0" value="ui://abcdefghs1,40"/><item type="XY" time="0" target="swatch" value="55,27"/><item type="XY" time="240" target="swatch" value="45,27"/></transition></component>"##).unwrap();
    for (file, kind) in [("Slider.xml", "Slider"), ("Progress.xml", "ProgressBar")] {
        fs::write(assets.join(file),format!(r##"<component size="100,16" extention="{kind}"><displayList><graph id="bar" name="bar" xy="0,0" size="100,10" type="rect" fillColor="#00ff00"/></displayList><{kind}/></component>"##)).unwrap();
    }
    fs::write(assets.join("Choice.xml"),r##"<component size="100,20" extention="ComboBox"><displayList><graph id="bg" type="rect" size="100,20" fillColor="#556677"/><text id="title" name="title" size="80,20" text="Low"/></displayList><ComboBox/></component>"##).unwrap();
    fs::write(assets.join("Form.xml"),r#"<component size="120,90"><displayList><text id="n" xy="2,2" size="110,26" input="true" restrict="0-9" maxLength="4"/><text id="code" xy="2,36" size="110,26" input="true" restrict="A-Z0-9_"/></displayList></component>"#).unwrap();
    let file = assets.join("A.xml");
    fs::write(&file,r##"<component size="200,100"><controller name="mode" pages="a,First,z,Hidden"/><displayList><graph id="n1" name="box" xy="30,20" size="40,30" type="rect" lineSize="0" fillColor="#0099ff"><gearDisplay controller="mode" pages="a"/></graph></displayList></component>"##).unwrap();
    let project = fgui_model::Project::open(temp.path())
        .unwrap()
        .with_journal_dir(temp.path().join("logs"));
    let passed = Rc::new(Cell::new(false));
    let done = passed.clone();
    Application::new().run(move |cx| {
        input::bind(cx);
        let window = cx
            .open_window(
                WindowOptions {
                    show: false,
                    focus: false,
                    window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                        point(px(32.), px(32.)),
                        size(px(1320.), px(800.)),
                    ))),
                    ..Default::default()
                },
                |window, cx| {
                    let editor = cx.new(|cx| Editor::new(Workspace::new(project), window, cx));
                    cx.new(|_| FixtureWindow(editor))
                },
            )
            .unwrap();
        cx.update_window(window.into(), |root, window, cx| {
            let editor = root.downcast::<FixtureWindow>().unwrap().read(cx).0.clone();
            exercise(&editor, window, cx, &file);
            editor.update(cx, |this, cx| {
                let index = this
                    .ws
                    .entries
                    .iter()
                    .position(|v| v.id == "glyph19")
                    .unwrap();
                this.open_font(index, cx);
                this.probe_glyph_edit(cx);
            });
            redraw(window, cx);
            editor.update(cx, |this, cx| this.probe_glyph_return(window, cx));
            redraw(window, cx);
            // Exercise the desktop policy against an isolated component with predictable contents.
            let root = file.parent().unwrap().parent().unwrap().parent().unwrap();
            let project = fgui_model::Project::open(root)
                .unwrap()
                .with_journal_dir(root.join("logs"));
            let buffered = cx.new(|cx| Editor::new(Workspace::editor(project), window, cx));
            buffered.update(cx, |this, cx| {
                let entry = this.ws.entries.iter().position(|e| e.id == "a1").unwrap();
                this.open_tab(entry, cx);
                let before = fs::read(&file).unwrap();
                this.ws.insert(Insert::Text, [4, 5]).unwrap();
                this.ws.nudge([2, 3]).unwrap();
                this.edit_attribute("rotation", "0", window, cx);
                this.value.update(cx, |v, cx| v.set("15".into(), cx));
                this.stage_attribute(cx);
                assert!(this.editing.is_none(), "{}", this.status);
                assert!(this.dirty_tab(this.ws.active, cx));
                this.close_tab(cx);
                assert!(this.prompt.is_some());
                this.prompt = None;
                assert!(!this.can_close_editor(cx));
                this.prompt = None;
                assert_eq!(fs::read(&file).unwrap(), before);
                this.project_action("保存", window, cx);
                assert!(!this.ws.any_dirty(), "{}", this.status);
                let saved = fs::read_to_string(&file).unwrap();
                assert!(saved.contains(r#"rotation="15""#));
                this.ws.history(false).unwrap();
                assert_eq!(fs::read_to_string(&file).unwrap(), saved);
                this.ws.history(true).unwrap();
                assert!(!this.ws.any_dirty());
                this.ws.history(false).unwrap();
                this.ws.history(false).unwrap();
                this.ws.history(false).unwrap();
                this.save_all(cx);
                assert_eq!(fs::read(&file).unwrap(), before);
            });
            done.set(true);
        })
        .unwrap();
        cx.quit();
    });
    assert!(passed.get(), "窗口回归未完成");
}

fn redraw(window: &mut Window, cx: &mut App) {
    window.refresh();
    window.draw(cx).clear();
}
fn key(window: &mut Window, cx: &mut App, k: &str) {
    window.dispatch_keystroke(Keystroke::parse(k).unwrap(), cx);
    redraw(window, cx);
}
fn pointer(window: &mut Window, cx: &mut App, position: Point<Pixels>, phase: &str) {
    let button = MouseButton::Left;
    let modifiers = Modifiers {
        alt: true,
        ..Default::default()
    };
    let event = match phase {
        "down" => PlatformInput::MouseDown(MouseDownEvent {
            button,
            position,
            modifiers,
            click_count: 1,
            first_mouse: false,
        }),
        "up" => PlatformInput::MouseUp(MouseUpEvent {
            button,
            position,
            modifiers,
            click_count: 1,
        }),
        "drag" => PlatformInput::MouseMove(MouseMoveEvent {
            position,
            modifiers,
            pressed_button: Some(button),
        }),
        _ => unreachable!(),
    };
    // GPUI 0.2.2 的原生鼠标分发返回私有类型。使用与窗口绑定相同的处理函数。
    let root = window
        .root::<FixtureWindow>()
        .flatten()
        .unwrap()
        .read(cx)
        .0
        .clone();
    root.update(cx, |editor, cx| match event {
        PlatformInput::MouseDown(e) => editor.canvas_down(&e, window, cx),
        PlatformInput::MouseMove(e) => editor.canvas_move(&e, cx),
        PlatformInput::MouseUp(e) => editor.release(coords(e.position), e.modifiers.alt, cx),
        _ => unreachable!(),
    });
    redraw(window, cx);
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn library_mouse(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let assets = temp.path().join("assets/Basic");
    fs::create_dir_all(&assets).unwrap();
    let manifest = assets.join("package.xml");
    let mut xml = String::from(r#"<packageDescription id="abcdefgh"><resources>"#);
    for i in 0..6 {
        let name = format!("Item{i}.xml");
        fs::write(
            assets.join(&name),
            r#"<component size="80,80"><displayList/></component>"#,
        )
        .unwrap();
        xml.push_str(&format!(r#"<component id="c{i}" name="{name}" path="/"/>"#));
    }
    xml.push_str("</resources></packageDescription>");
    fs::write(&manifest, &xml).unwrap();
    let project = fgui_model::Project::open(temp.path())
        .unwrap()
        .with_journal_dir(temp.path().join("logs"));
    let (editor, cx) = cx.add_window_view(|window, cx| {
        let mut v = Editor::new(Workspace::new(project), window, cx);
        assert!(v.skin.is_some(), "{}", v.status);
        v.ws.set_split_library(true);
        v
    });
    cx.simulate_resize(size(px(1320.), px(800.)));
    cx.run_until_parked();
    let click =
        |cx: &mut gpui::VisualTestContext, name: &'static str, control: bool, shift: bool| {
            let bounds = cx
                .debug_bounds(name)
                .unwrap_or_else(|| panic!("not visible: {name}"));
            cx.simulate_click(
                bounds.center(),
                Modifiers {
                    control,
                    shift,
                    ..Default::default()
                },
            );
            cx.run_until_parked();
        };
    let check = |cx: &mut gpui::VisualTestContext, expected: &[usize]| {
        editor.read_with(cx, |v, _| {
            let split = v.ws.split_library.as_ref().unwrap();
            assert_eq!(
                split.marked,
                expected.iter().map(|&i| split.files[i]).collect(),
                "{}",
                v.status
            );
        });
    };
    click(cx, "小", false, false);
    editor.read_with(cx, |v, _| assert_eq!(v.thumbnail_size, Some(30)));
    click(cx, "file-0", true, false);
    check(cx, &[0]);
    click(cx, "file-2", false, true);
    check(cx, &[0, 1, 2]);
    click(cx, "file-1", true, false);
    check(cx, &[0, 2]);
    click(cx, "file-3", true, true);
    check(cx, &[0, 1, 2, 3]);
    click(cx, "全选", false, false);
    check(cx, &[0, 1, 2, 3, 4, 5]);
    click(cx, "清空", false, false);
    check(cx, &[]);
    click(cx, "file-0", true, false);
    click(cx, "file-2", false, true);
    click(cx, "导出", false, false);
    check(cx, &[]);
    let p = fgui_model::Project::open(temp.path()).unwrap();
    for i in 0..6 {
        assert_eq!(
            p.package("Basic")
                .unwrap()
                .resource_by_id(&format!("c{i}"))
                .unwrap()
                .exported,
            i < 3
        );
    }
    click(cx, "全选", false, false);
    click(cx, "取消导出", false, false);
    check(cx, &[]);
    assert_eq!(fs::read_to_string(&manifest).unwrap(), xml);
    let file = cx.debug_bounds("file-2").unwrap().center();
    cx.simulate_mouse_move(file, None, Modifiers::default());
    cx.simulate_mouse_down(file, MouseButton::Right, Modifiers::default());
    cx.simulate_mouse_up(file, MouseButton::Right, Modifiers::default());
    cx.run_until_parked();
    let command = cx.debug_bounds("context-open").expect("component menu");
    cx.simulate_mouse_move(command.center(), None, Modifiers::default());
    cx.simulate_click(command.center(), Modifiers::default());
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        let id = &v.ws.entries[v.ws.doc().unwrap().entry].id;
        assert_eq!(id, "c2");
        assert!(v.popup.is_none());
        println!("POINTER library open={id} file={file:?}");
    });
    assert_eq!(fs::read_to_string(manifest).unwrap(), xml);
}
#[gpui::test]
#[ignore = "requires Builder UI and isolated REA_PARITY_POINTER project"]
async fn pointer_menu_window(cx: &mut gpui::TestAppContext) {
    let path = std::path::PathBuf::from(std::env::var_os("REA_PARITY_POINTER").unwrap());
    assert!(path.join("probe.tsv").is_file());
    let project = fgui_model::Project::open(&path).unwrap();
    let (editor, cx) = cx.add_window_view(|window, cx| {
        let mut v = Editor::new(Workspace::editor(project), window, cx);
        assert!(v.skin.is_some(), "{}", v.status);
        let i = v.ws.entries.iter().position(|e| e.id == "au3n2s").unwrap();
        v.ws.open(i).unwrap();
        v
    });
    cx.simulate_resize(size(px(1320.), px(800.)));
    cx.run_until_parked();
    let (pos, row) = editor.read_with(cx, |v, _| {
        let s = &v.preview.stage;
        let [x, y, w, h] = s.hits.rect(1).unwrap();
        let center = s
            .transform()
            .rect([x as f32, y as f32, w as f32, h as f32])
            .center();
        let [x, y] = s.transform().local(coords(center));
        (center, s.hits.hit_test(x, y).unwrap())
    });
    let right_at = |cx: &mut gpui::VisualTestContext, p| {
        cx.simulate_mouse_move(p, None, Modifiers::default());
        cx.simulate_mouse_down(p, MouseButton::Right, Modifiers::default());
        cx.simulate_mouse_up(p, MouseButton::Right, Modifiers::default());
        cx.run_until_parked();
        assert!(
            editor.read_with(cx, |v, _| v.popup.is_some()),
            "no popup at {p:?}"
        );
    };
    let closed = |cx: &mut gpui::VisualTestContext| {
        cx.run_until_parked();
        assert!(editor.read_with(cx, |v, _| v.popup.is_none()));
    };
    right_at(cx, pos);
    let copy = cx
        .debug_bounds("context-copy")
        .expect("missing canvas copy item");
    println!("POINTER right={pos:?} copy={copy:?} row={row}");
    assert_eq!(
        editor.read_with(cx, |v, _| v.ws.doc().unwrap().selection()),
        vec![row]
    );
    cx.simulate_mouse_move(copy.center(), None, Modifiers::default());
    cx.simulate_click(copy.center(), Modifiers::default());
    closed(cx);
    editor.read_with(cx, |v, _| {
        assert_eq!(v.status, "已复制选区");
        assert!(v.ws.has_clipboard());
        assert!(!v.ws.any_dirty());
    });
    right_at(cx, pos);
    cx.simulate_keystrokes("escape");
    closed(cx);
    cx.simulate_keystrokes("ctrl-a");
    cx.run_until_parked();
    let selection = editor.read_with(cx, |v, _| v.ws.doc().unwrap().selection());
    assert!(selection.len() > 1 && selection.contains(&row));
    right_at(cx, pos);
    assert_eq!(
        editor.read_with(cx, |v, _| v.ws.doc().unwrap().selection()),
        selection
    );
    cx.simulate_click(point(px(5.), px(6.)), Modifiers::default());
    closed(cx);
    let blank = editor.read_with(cx, |v, _| {
        v.preview.stage.bounds.get().origin + point(px(12.), px(12.))
    });
    right_at(cx, blank);
    let del = cx.debug_bounds("context-delete").unwrap();
    cx.simulate_click(del.center(), Modifiers::default());
    cx.run_until_parked();
    assert!(editor.read_with(cx, |v, _| v.popup.is_some() && !v.ws.any_dirty()));
    cx.simulate_keystrokes("escape");
    closed(cx);
    println!("POINTER selected={} blank={blank:?} clean", selection.len());
    let tool = cx.debug_bounds("rail-text").expect("text tool missing");
    cx.simulate_mouse_move(tool.center(), None, Modifiers::default());
    cx.run_until_parked();
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(850));
    cx.run_until_parked();
    assert!(cx.debug_bounds("文本").is_some(), "missing tooltip");
    println!("POINTER tooltip={:?}", cx.debug_bounds("文本"));
    cx.simulate_mouse_move(pos, None, Modifiers::default());
    cx.run_until_parked();
    let layer = cx.debug_bounds("layer-0").expect("layer row missing");
    right_at(cx, layer.center());
    cx.simulate_keystrokes("escape");
    closed(cx);
    println!("POINTER layer={layer:?}");
    cx.simulate_mouse_move(layer.center(), None, Modifiers::default());
    cx.simulate_click(layer.center(), Modifiers::default());
    cx.run_until_parked();
    assert_eq!(
        editor.read_with(cx, |v, _| v.ws.doc().unwrap().selection()),
        vec![0]
    );
    let before_ids = editor.read_with(cx, |v, _| {
        v.ws.doc()
            .unwrap()
            .elements
            .iter()
            .filter(|e| e.depth == 1)
            .map(|e| e.id.clone())
            .collect::<Vec<_>>()
    });
    right_at(cx, layer.center());
    let top = cx.debug_bounds("context-top").expect("missing top");
    println!("POINTER top={top:?}");
    cx.simulate_mouse_move(top.center(), None, Modifiers::default());
    cx.simulate_click(top.center(), Modifiers::default());
    closed(cx);
    editor.read_with(cx, |v, _| {
        let doc = v.ws.doc().unwrap();
        assert!(doc.dirty, "{}", v.status);
        assert_eq!(
            doc.elements
                .iter()
                .filter(|e| e.depth == 1)
                .last()
                .unwrap()
                .id,
            before_ids[0]
        );
    });
    editor.update_in(cx, |v, _, cx| v.history(false, cx));
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        let doc = v.ws.doc().unwrap();
        assert_eq!(
            doc.elements
                .iter()
                .filter(|e| e.depth == 1)
                .map(|e| e.id.clone())
                .collect::<Vec<_>>(),
            before_ids
        );
        assert!(!doc.dirty);
        println!(
            "POINTER layer move-top and undo restored {} children",
            before_ids.len()
        );
    });
    editor.update_in(cx, |v, _, cx| {
        let i = v.ws.entries.iter().position(|e| e.id == "pstgu6v").unwrap();
        v.open_tab(i, cx);
        cx.notify();
    });
    cx.run_until_parked();
    let tab = cx.debug_bounds("pointer-tab-au3n2s").expect("tab missing");
    let left = editor.read_with(cx, |v, _| {
        v.ws.tabs
            .iter()
            .take_while(|d| v.ws.entries[d.entry].id != "au3n2s")
            .map(|d| d.entry)
            .collect::<Vec<_>>()
    });
    right_at(cx, tab.center());
    let right = cx.debug_bounds("context-close-right").unwrap();
    cx.simulate_click(right.center(), Modifiers::default());
    closed(cx);
    editor.read_with(cx, |v, _| {
        assert_eq!(v.ws.tabs.len(), left.len() + 1);
        assert_eq!(
            v.ws.tabs
                .iter()
                .take(left.len())
                .map(|d| d.entry)
                .collect::<Vec<_>>(),
            left
        );
        assert_eq!(v.ws.entries[v.ws.doc().unwrap().entry].id, "au3n2s");
        println!(
            "POINTER close-right preserved {} left and target",
            left.len()
        );
    });
    editor.update_in(cx, |v, _, cx| {
        let i = v.ws.entries.iter().position(|e| e.id == "pstgu6v").unwrap();
        v.open_tab(i, cx);
        v.ws.select_only(0);
        v.ws.save("text", "unsaved-menu-test").unwrap();
        cx.notify();
    });
    cx.run_until_parked();
    let dirty_tab = cx
        .debug_bounds("pointer-tab-pstgu6v")
        .expect("dirty tab missing");
    println!("POINTER dirty={dirty_tab:?} old={tab:?}");
    right_at(cx, dirty_tab.center());
    let all = cx.debug_bounds("context-close-all").unwrap();
    cx.simulate_mouse_move(all.center(), None, Modifiers::default());
    cx.simulate_click(all.center(), Modifiers::default());
    closed(cx);
    editor.read_with(cx, |v, _| {
        assert_eq!(v.ws.tabs.len(), left.len() + 2);
        assert!(v.ws.any_dirty());
        assert_eq!(
            v.ws.doc().unwrap().elements[0].attrs["text"],
            "unsaved-menu-test"
        );
        println!("POINTER dirty close-all: {}", v.status);
    });
}

#[gpui::test]
#[ignore = "requires Builder UI and isolated REA_PARITY_POINTER project"]
async fn reveal_source_window(cx: &mut gpui::TestAppContext) {
    let path = std::path::PathBuf::from(std::env::var_os("REA_PARITY_POINTER").unwrap());
    assert!(path.join("probe.tsv").is_file());
    let project = fgui_model::Project::open(&path).unwrap();
    let (editor, cx) = cx.add_window_view(|window, cx| {
        let mut v = Editor::new(Workspace::editor(project), window, cx);
        let i = v.ws.entries.iter().position(|e| e.id == "pstgu6v").unwrap();
        v.ws.open(i).unwrap();
        v
    });
    cx.simulate_resize(size(px(1320.), px(800.)));
    cx.run_until_parked();
    for split in [false, true] {
        editor.update_in(cx, |v, _, cx| {
            v.ws.set_split_library(split);
            v.ws.scope_library(Some("Builder".into()));
            v.ws.fold_library(None);
            v.ws.select_only(0);
            cx.notify();
        });
        cx.run_until_parked();
        let pos = editor.read_with(cx, |v, _| {
            let s = &v.preview.stage;
            let doc = v.ws.doc().unwrap();
            let i = doc
                .elements
                .iter()
                .filter(|el| el.depth == 1)
                .position(|el| el.id == "n72")
                .unwrap();
            let r = s.hits.rect(i).unwrap();
            let pt = s.transform().rect(r.map(|n| n as f32)).center();
            let [x, y] = s.transform().local(coords(pt));
            assert_eq!(s.hits.hit_test(x, y), Some(i));
            pt
        });

        // debug_bounds and the previous frame may retain old tooltip entities.
        // Force a new frame and check whether it paints the text hint.
        let draws_text = |cx: &mut gpui::VisualTestContext| {
            let before = crate::desktop::pointer::text_paints();
            cx.update(|window, cx| redraw(window, cx));
            crate::desktop::pointer::text_paints() > before
        };
        let tool = cx.debug_bounds("rail-text").expect("text tool");
        cx.simulate_mouse_move(tool.center(), None, Modifiers::default());
        cx.run_until_parked();
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(850));
        cx.run_until_parked();
        assert!(cx.debug_bounds("文本").is_some());
        assert!(draws_text(cx), "no tooltip paint after dwell");
        cx.simulate_mouse_move(pos, None, Modifiers::default());
        cx.run_until_parked();
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(850));
        cx.run_until_parked();
        assert!(!draws_text(cx), "tooltip still painted after exit");
        println!("REVEAL tooltip=文本 over=true out=false");
        cx.simulate_mouse_move(pos, None, Modifiers::default());
        cx.simulate_mouse_down(pos, MouseButton::Right, Modifiers::default());
        cx.simulate_mouse_up(pos, MouseButton::Right, Modifiers::default());
        cx.run_until_parked();
        let reveal = cx
            .debug_bounds("context-reveal")
            .expect("missing showInLib command");
        cx.simulate_mouse_move(reveal.center(), None, Modifiers::default());
        cx.simulate_click(reveal.center(), Modifiers::default());
        cx.run_until_parked();
        editor.read_with(cx, |v, _| {
            let j = v.project_tools.selected.expect("no resource selected");
            let url = v.ws.resource_url(&v.ws.entries[j]);
            assert_eq!(url, "ui://nk9ejx23p06b7x");
            assert!(v.ws.rows.iter().any(|row| row.entry == Some(j)));
            if let Some(s) = &v.ws.split_library {
                assert_eq!(s.marked.len(), 1);
                assert!(s.marked.contains(&j));
            }
            let doc = v.ws.doc().unwrap();
            assert_eq!(v.ws.entries[doc.entry].id, "pstgu6v");
            assert_eq!(doc.elements[doc.node].id, "n72");
            assert!(!v.ws.any_dirty() && v.popup.is_none());
            println!(
                "REVEAL split={split} pos={pos:?} url={url} path={}",
                v.ws.entries[j].path
            );
        });
        // Re-open the source from the actual visible row, not the in-memory entry index.
        let label = if split {
            "reveal-file-nk9ejx23p06b7x"
        } else {
            "reveal-tree-nk9ejx23p06b7x"
        };
        let bounds = cx.debug_bounds(label).expect("source row not rendered");
        cx.simulate_mouse_move(bounds.center(), None, Modifiers::default());
        cx.simulate_mouse_down(bounds.center(), MouseButton::Right, Modifiers::default());
        cx.simulate_mouse_up(bounds.center(), MouseButton::Right, Modifiers::default());
        cx.run_until_parked();
        let open = cx.debug_bounds("context-open").expect("source row not hit");
        cx.simulate_mouse_move(open.center(), None, Modifiers::default());
        cx.simulate_click(open.center(), Modifiers::default());
        cx.run_until_parked();
        editor.update_in(cx, |v, _, cx| {
            let src = &v.ws.entries[v.ws.doc().unwrap().entry];
            assert_eq!(v.ws.resource_url(src), "ui://nk9ejx23p06b7x");
            println!("REVEAL opened={} row={bounds:?}", src.path);
            let i = v.ws.entries.iter().position(|e| e.id == "pstgu6v").unwrap();
            v.open_tab(i, cx);
            cx.notify();
        });
        cx.run_until_parked();
    }
}

#[gpui::test]
#[ignore = "requires Builder UI and isolated REA_PARITY_POINTER project"]
async fn library_context_window(cx: &mut gpui::TestAppContext) {
    let root = std::path::PathBuf::from(std::env::var_os("REA_PARITY_POINTER").unwrap());
    assert!(root.join("probe.tsv").is_file());
    // Never write to the supplied probe. Exercise catalog changes on a throwaway copy.
    let tmp = tempfile::tempdir().unwrap();
    fn copy_dir(src: &Path, dst: &Path) {
        fs::create_dir_all(dst).unwrap();
        for child in fs::read_dir(src).unwrap() {
            let child = child.unwrap();
            let kind = child.file_type().unwrap();
            let to = dst.join(child.file_name());
            if kind.is_dir() {
                copy_dir(&child.path(), &to)
            } else if kind.is_file() {
                fs::copy(child.path(), to).unwrap();
            }
        }
    }
    copy_dir(&root.join("assets/Basic"), &tmp.path().join("assets/Basic"));
    let project = fgui_model::Project::open(tmp.path()).unwrap();
    let (editor, cx) = cx.add_window_view(|window, cx| {
        let mut v = Editor::new(Workspace::editor(project), window, cx);
        v.ws.set_split_library(false);
        v
    });
    cx.simulate_resize(size(px(1320.), px(800.)));
    cx.run_until_parked();
    editor.update_in(cx, |v, _, cx| {
        let i = v.ws.entries.iter().position(|e| e.id == "p06b7x").unwrap();
        v.reveal_resource(i, cx);
    });
    cx.run_until_parked();
    let right = |cx: &mut gpui::VisualTestContext, label: &'static str| {
        let pos = cx
            .debug_bounds(label)
            .unwrap_or_else(|| panic!("missing {label}"))
            .center();
        cx.simulate_mouse_move(pos, None, Modifiers::default());
        cx.simulate_mouse_down(pos, MouseButton::Right, Modifiers::default());
        cx.simulate_mouse_up(pos, MouseButton::Right, Modifiers::default());
        cx.run_until_parked();
        assert!(
            editor.read_with(cx, |v, _| v.popup.is_some()),
            "no popup: {label}"
        );
        println!("LIBRARY {label} {pos:?}");
    };
    let choose = |cx: &mut gpui::VisualTestContext, label: &'static str| {
        let pos = cx
            .debug_bounds(label)
            .unwrap_or_else(|| panic!("missing {label}"))
            .center();
        cx.simulate_mouse_move(pos, None, Modifiers::default());
        cx.simulate_click(pos, Modifiers::default());
        cx.run_until_parked();
    };
    right(cx, "reveal-tree-nk9ejx23p06b7x");
    choose(cx, "context-rename");
    editor.read_with(cx, |v, cx| {
        assert_eq!(v.editing.as_ref().unwrap().0, "重命名资源");
        assert_eq!(
            v.value.read(cx).content.as_ref(),
            "ColorInputWithPreset.xml"
        );
        assert!(!v.ws.any_dirty());
        println!("LIBRARY rename={}", v.value.read(cx).content);
    });
    editor.update_in(cx, |v, _, cx| {
        assert!(v.leave(cx));
    });
    cx.run_until_parked();
    right(cx, "library-Basic/ColorPicker/ColorInput.xml");
    editor.read_with(cx, |v, _| {
        assert_eq!(
            v.ws.entries[v.project_tools.selected.unwrap()].id,
            "au3n5y",
            "right-click kept previous selection"
        )
    });
    choose(cx, "context-rename");
    editor.read_with(cx, |v, cx| {
        assert_eq!(v.value.read(cx).content.as_ref(), "ColorInput.xml");
        println!("LIBRARY adjacent={}", v.value.read(cx).content);
    });
    editor.update_in(cx, |v, _, cx| {
        assert!(v.leave(cx));
    });
    cx.run_until_parked();
    let input = |cx: &mut gpui::VisualTestContext, value: &'static str| {
        editor.update_in(cx, |v, _, cx| {
            v.value.update(cx, |field, cx| field.set(value.into(), cx))
        });
        cx.run_until_parked();
        choose(cx, "apply-library-input");
        editor.read_with(cx, |v, _| {
            assert!(v.editing.is_none(), "apply failed: {}", v.status)
        });
    };
    right(cx, "library-Basic/ColorPicker");
    choose(cx, "context-new-component");
    editor.read_with(cx, |v, _| {
        assert_eq!(v.editing.as_ref().unwrap().0, "新建组件")
    });
    input(cx, "ContextChild");
    editor.read_with(cx, |v, _| {
        let created = &v.ws.entries[v.ws.doc().unwrap().entry];
        assert_eq!(created.path, "Basic/ColorPicker/ContextChild.xml");
        println!("LIBRARY created={}", created.path);
    });
    let scroll = |cx: &mut gpui::VisualTestContext, key: &str| {
        editor.update_in(cx, |v, _, cx| {
            let row = v.ws.rows.iter().position(|r| r.key == key).unwrap();
            v.library_scroll
                .scroll_to_item(row, gpui::ScrollStrategy::Center);
            cx.notify();
        });
        cx.run_until_parked();
    };
    scroll(cx, "Basic/ColorPicker");
    right(cx, "library-Basic/ColorPicker");
    choose(cx, "context-new-folder");
    editor.read_with(cx, |v, cx| {
        assert_eq!(v.editing.as_ref().unwrap().0, "新建目录");
        assert_eq!(v.value.read(cx).content.as_ref(), "/ColorPicker/");
        assert!(
            v.project_tools.package.is_none(),
            "context changed publish target"
        );
    });
    input(cx, "/ColorPicker/ChildFolder");
    assert!(tmp
        .path()
        .join("assets/Basic/ColorPicker/ChildFolder")
        .is_dir());
    println!("LIBRARY folder=Basic/ColorPicker/ChildFolder");
    scroll(cx, "Basic");
    right(cx, "library-Basic");
    choose(cx, "context-new-folder");
    editor.read_with(cx, |v, cx| {
        assert_eq!(v.value.read(cx).content.as_ref(), "/")
    });
    input(cx, "/PackageFolder");
    assert!(tmp.path().join("assets/Basic/PackageFolder").is_dir());
    println!("LIBRARY package=Basic/PackageFolder");
    editor.update_in(cx, |v, _, cx| {
        let i = v.ws.entries.iter().position(|e| e.id == "au3n3t").unwrap();
        v.reveal_resource(i, cx);
    });
    cx.run_until_parked();
    right(cx, "reveal-tree-nk9ejx23au3n3t");
    choose(cx, "context-rename");
    editor.read_with(cx, |v, cx| {
        assert_eq!(v.value.read(cx).content.as_ref(), "hue_arrow.png");
        println!("LIBRARY image={}", v.value.read(cx).content);
    });
    let reopened = Workspace::editor(fgui_model::Project::open(tmp.path()).unwrap());
    assert!(reopened
        .entries
        .iter()
        .any(|e| e.path == "Basic/ColorPicker/ContextChild.xml"));
    for path in ["Basic/ColorPicker/ChildFolder", "Basic/PackageFolder"] {
        assert!(
            reopened.rows.iter().any(|row| row.key == path),
            "missing {path}"
        );
    }
    println!("LIBRARY reopen=component+folders");
    choose(cx, "cancel-library-input");
    right(cx, "reveal-tree-nk9ejx23au3n3t");
    choose(cx, "context-new-component");
    editor.read_with(cx, |v, _| {
        assert_eq!(v.editing.as_ref().unwrap().0, "新建组件")
    });
    choose(cx, "cancel-library-input");
    editor.read_with(cx, |v, _| {
        assert!(v.editing.is_none());
        assert!(v.project_tools.package.is_none());
        assert!(
            v.project_tools.create_at.is_none(),
            "cancel retained image folder"
        );
    });
    editor.update_in(cx, |v, w, cx| v.project_action("新建组件", w, cx));
    cx.run_until_parked();
    input(cx, "AfterCancel");
    assert!(tmp
        .path()
        .join("assets/Basic/ColorPicker/AfterCancel.xml")
        .is_file());
    assert!(!tmp
        .path()
        .join("assets/Basic/ColorPicker/images/AfterCancel.xml")
        .exists());
    println!("LIBRARY cancel=Basic/ColorPicker/AfterCancel.xml");
}

#[gpui::test]
#[ignore = "requires Builder UI and isolated REA_PARITY_POINTER project"]
async fn image_hover_window(cx: &mut gpui::TestAppContext) {
    let path = std::path::PathBuf::from(std::env::var_os("REA_PARITY_POINTER").unwrap());
    assert!(path.join("probe.tsv").is_file());
    let project = fgui_model::Project::open(&path).unwrap();
    let (editor, cx) =
        cx.add_window_view(|window, cx| Editor::new(Workspace::editor(project), window, cx));
    cx.simulate_resize(size(px(1320.), px(800.)));
    cx.run_until_parked();
    editor.update_in(cx, |v, _, cx| {
        v.ws.set_split_library(false);
        let i = v.ws.entries.iter().position(|e| e.id == "au3n3t").unwrap();
        v.reveal_resource(i, cx);
    });
    cx.run_until_parked();
    let dwell = |cx: &mut gpui::VisualTestContext, label: &'static str| {
        let pos = cx
            .debug_bounds(label)
            .unwrap_or_else(|| panic!("no {label}"))
            .center();
        cx.simulate_mouse_move(pos, None, Modifiers::default());
        cx.run_until_parked();
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(850));
        cx.run_until_parked();
    };
    let paints = |cx: &mut gpui::VisualTestContext| {
        use crate::desktop::pointer::take_preview_paints;
        take_preview_paints();
        cx.update(|window, cx| redraw(window, cx));
        take_preview_paints()
    };
    for (row, name) in [
        ("reveal-tree-nk9ejx23au3n3t", "hue_arrow.png"),
        (
            "library-Basic/ColorPicker/images/color_table.png",
            "color_table.png",
        ),
    ] {
        dwell(cx, row);
        let frame = paints(cx);
        assert_eq!(frame, [name]);
        // Ask for the same asset after paint. A cold lookup returns None rather than
        // waiting for a new decode, so a placeholder alone cannot satisfy the test.
        let file = path.join("assets/Basic/ColorPicker/images").join(name);
        let gpui::ImageSource::Resource(resource) = gpui::ImageSource::from(file.clone()) else {
            unreachable!()
        };
        cx.update(|window, cx| {
            let decoded = window
                .get_asset::<gpui::ImgResourceLoader>(&resource, cx)
                .expect("preview did not load the expected resource")
                .expect("preview PNG failed to decode");
            let size = decoded.size(0);
            let expected = image::open(&file).unwrap().into_rgba8();
            assert_eq!(
                (size.width.0 as u32, size.height.0 as u32),
                expected.dimensions()
            );
            let mut bgra = expected.clone().into_raw();
            for pixel in bgra.chunks_exact_mut(4) {
                pixel.swap(0, 2);
            }
            assert_eq!(
                decoded.as_bytes(0).unwrap(),
                bgra.as_slice(),
                "preview PNG pixels"
            );
            println!(
                "HOVER decoded={name} {}x{} bgra=equal",
                expected.width(),
                expected.height()
            );
        });
        let bounds = cx
            .debug_bounds(if name == "hue_arrow.png" {
                "preview-hue_arrow.png"
            } else {
                "preview-color_table.png"
            })
            .expect("missing preview");
        assert!(bounds.size.width > px(0.) && bounds.size.height == px(144.));
        println!("HOVER {name} {bounds:?}");
    }
    cx.simulate_mouse_move(point(px(700.), px(400.)), None, Modifiers::default());
    cx.run_until_parked();
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(850));
    cx.run_until_parked();
    assert!(paints(cx).is_empty());
    println!("HOVER exit=hidden selection=au3n3t");
    editor.read_with(cx, |v, _| {
        assert_eq!(v.ws.entries[v.project_tools.selected.unwrap()].id, "au3n3t");
        assert!(!v.ws.any_dirty());
    });
}

#[gpui::test]
#[ignore = "requires Builder UI and isolated REA_PARITY_POINTER project"]
async fn stage_hover_window(cx: &mut gpui::TestAppContext) {
    let path = std::path::PathBuf::from(std::env::var_os("REA_PARITY_POINTER").unwrap());
    assert!(path.join("probe.tsv").is_file());
    let project = fgui_model::Project::open(&path).unwrap();
    let (editor, cx) = cx.add_window_view(|window, cx| {
        let mut v = Editor::new(Workspace::editor(project), window, cx);
        let i = v.ws.entries.iter().position(|e| e.id == "pstgu6v").unwrap();
        v.ws.open(i).unwrap();
        v
    });
    cx.simulate_resize(size(px(1320.), px(800.)));
    cx.run_until_parked();
    editor.update_in(cx, |v, _, cx| {
        v.ws.clear_selection();
        cx.notify();
    });
    cx.run_until_parked();
    let (pos, row) = editor.read_with(cx, |v, _| {
        let s = &v.preview.stage;
        let doc = v.ws.doc().unwrap();
        let index = doc
            .elements
            .iter()
            .filter(|el| el.depth == 1)
            .position(|el| el.id == "n72")
            .unwrap();
        let r = s.hits.rect(index).unwrap();
        let pt = s.transform().rect(r.map(|n| n as f32)).center();
        let [x, y] = s.transform().local(coords(pt));
        assert_eq!(s.hits.hit_test(x, y), Some(index));
        (pt, doc.row(index).unwrap())
    });
    let hover = |cx: &mut gpui::VisualTestContext, pos| {
        cx.simulate_mouse_move(pos, None, Modifiers::default());
        cx.run_until_parked();
        editor.read_with(cx, |v, _| {
            let doc = v.ws.doc().unwrap();
            assert!(doc.selection().is_empty() && !doc.dirty);
        });
    };
    editor.update_in(cx, |v, _, cx| {
        let idx =
            v.ws.doc()
                .unwrap()
                .layer_rows("")
                .iter()
                .position(|&(_, i)| i == row)
                .unwrap();
        v.preview
            .stage
            .scroll
            .scroll_to_item(idx, gpui::ScrollStrategy::Center);
        cx.notify();
    });
    cx.run_until_parked();
    let painted = |cx: &mut gpui::VisualTestContext| {
        HOVER_PAINT.with(|p| p.set(None));
        cx.update(|w, cx| redraw(w, cx));
        HOVER_PAINT.with(|p| p.take())
    };
    hover(cx, pos);
    let bounds = painted(cx).expect("no canvas hover outline");
    assert_eq!(bounds.center(), pos);

    assert!(
        cx.debug_bounds("hover-layer-n72").is_some(),
        "no linked layer highlight"
    );
    println!("STAGE canvas={pos:?} row={row} selection=0 dirty=false");
    let layer = cx.debug_bounds("hover-layer-n72").unwrap().center();
    let outside = point(px(6.), px(6.));
    hover(cx, outside);
    assert!(painted(cx).is_none(), "canvas outline survived exit");
    hover(cx, layer);
    assert_eq!(
        painted(cx),
        Some(bounds),
        "layer did not highlight matching bounds"
    );
    hover(cx, outside);
    assert!(painted(cx).is_none(), "layer outline survived exit");
    println!("STAGE layer={layer:?} bounds={bounds:?} exit=clear");
}

#[gpui::test]
#[ignore = "requires Builder UI and isolated REA_PARITY_POINTER project"]
async fn resize_handles_window(cx: &mut gpui::TestAppContext) {
    let path = std::path::PathBuf::from(std::env::var_os("REA_PARITY_POINTER").unwrap());
    assert!(path.join("probe.tsv").is_file());
    let project = fgui_model::Project::open(&path).unwrap();
    let (editor, cx) = cx.add_window_view(|window, cx| {
        let mut v = Editor::new(Workspace::editor(project), window, cx);
        let i = v.ws.entries.iter().position(|e| e.id == "pstgu6v").unwrap();
        v.ws.open(i).unwrap();
        v
    });
    cx.simulate_resize(size(px(1320.), px(800.)));
    cx.run_until_parked();
    editor.update_in(cx, |v, _, cx| {
        v.ws.clear_selection();
        cx.notify();
    });
    cx.run_until_parked();
    let (index, row, orig, rect) = editor.read_with(cx, |v, _| {
        let s = &v.preview.stage;
        let doc = v.ws.doc().unwrap();
        let index = doc
            .elements
            .iter()
            .filter(|el| el.depth == 1)
            .position(|e| e.id == "n71")
            .unwrap();
        let row = doc.row(index).unwrap();
        let r = s.hits.rect(index).unwrap();
        println!(
            "FIXTURE id={} name={} box={r:?}",
            doc.elements[row].id, doc.elements[row].name
        );
        (index, row, r, s.transform().rect(r.map(|x| x as f32)))
    });
    let pos = rect.center();
    cx.simulate_mouse_move(pos, None, Modifiers::default());
    cx.simulate_click(pos, Modifiers::default());
    cx.run_until_parked();
    let read_box = |cx: &mut gpui::VisualTestContext| {
        editor.read_with(cx, |v, _| {
            let doc = v.ws.doc().unwrap();
            assert_eq!(doc.node, row);
            v.preview.stage.hits.rect(index).unwrap()
        })
    };
    assert_eq!(read_box(cx), orig);
    let mut free = Modifiers::default();
    free.alt = true;
    for [dx, dy] in [
        [-1i32, -1i32],
        [0, -1],
        [1, -1],
        [1, 0],
        [1, 1],
        [0, 1],
        [-1, 1],
        [-1, 0],
    ] {
        let from = point(
            pos.x + rect.size.width * (dx as f32 * 0.5),
            pos.y + rect.size.height * (dy as f32 * 0.5),
        );
        let to = point(from.x + px((dx * 4) as f32), from.y + px((dy * 4) as f32));
        cx.simulate_mouse_move(from, None, Modifiers::default());
        cx.run_until_parked();
        HANDLE_PAINT.with(|p| p.set(None));
        cx.update(|window, cx| redraw(window, cx));
        let (edge, cursor) = HANDLE_PAINT
            .with(|p| p.take())
            .expect("missing painted grip");
        assert_eq!(edge, [dx, dy]);
        assert!(!editor.read_with(cx, |v, _| v.ws.doc().unwrap().dirty));
        cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::default());
        cx.simulate_mouse_move(to, Some(MouseButton::Left), free);
        cx.simulate_mouse_up(to, MouseButton::Left, free);
        cx.run_until_parked();
        let actual = read_box(cx);
        assert_eq!(
            actual,
            [
                orig[0] + dx.min(0) * 4,
                orig[1] + dy.min(0) * 4,
                orig[2] + dx.abs() * 4,
                orig[3] + dy.abs() * 4
            ]
        );
        editor.update_in(cx, |v, _, cx| v.history(false, cx));
        cx.run_until_parked();
        assert_eq!(read_box(cx), orig);
        println!("HANDLE {dx},{dy} {cursor:?} actual={actual:?} undo=ok");
    }
    // At 1/4 scale the old first-matching corner stole the east midpoint.
    editor.update_in(cx, |v, _, cx| {
        v.preview.stage.view.zoom = 0.25;
        cx.notify();
    });
    cx.run_until_parked();
    let east = editor.read_with(cx, |v, _| {
        let r = v.preview.stage.transform().rect(orig.map(|n| n as f32));
        point(r.right(), r.center().y)
    });
    let feedback = |cx: &mut gpui::VisualTestContext, at| {
        cx.simulate_mouse_move(at, None, Modifiers::default());
        cx.run_until_parked();
        HANDLE_PAINT.with(|p| p.set(None));
        cx.update(|w, cx| redraw(w, cx));
        HANDLE_PAINT.with(|p| p.take())
    };
    assert_eq!(
        feedback(cx, east),
        Some(([1, 0], gpui::CursorStyle::ResizeLeftRight))
    );
    assert_eq!(feedback(cx, point(px(6.), px(6.))), None);
    assert_eq!(
        feedback(cx, east),
        Some(([1, 0], gpui::CursorStyle::ResizeLeftRight))
    );
    let end = point(east.x + px(4.), east.y);
    cx.simulate_mouse_down(east, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_move(end, Some(MouseButton::Left), free);
    cx.simulate_mouse_up(end, MouseButton::Left, free);
    cx.run_until_parked();
    let resized = read_box(cx);
    assert_eq!(resized, [orig[0], orig[1], orig[2] + 16, orig[3]]);
    editor.update_in(cx, |v, _, cx| v.history(false, cx));
    cx.run_until_parked();
    assert_eq!(read_box(cx), orig);
    println!("ZOOM 25% east={resized:?} exit=clear undo=ok");
}

#[gpui::test]
#[ignore = "requires Builder UI and isolated REA_PARITY_POINTER project"]
async fn resize_inherited_window(cx: &mut gpui::TestAppContext) {
    let tmp = isolated_builder_panel();
    let path = tmp
        .path()
        .join("assets/Builder/inspectors/ImagePropsPanel.xml");
    let child = tmp
        .path()
        .join("assets/Basic/ColorPicker/ColorInputWithPreset.xml");
    let child_before = fs::read(&child).unwrap();
    let original = fs::read(&path).unwrap();
    let project = fgui_model::Project::open(tmp.path()).unwrap();
    let (editor, cx) = cx.add_window_view(|window, cx| {
        let mut v = Editor::new(Workspace::editor(project), window, cx);
        let i = v.ws.entries.iter().position(|e| e.id == "pstgu6v").unwrap();
        v.ws.open(i).unwrap();
        v.ws.clear_selection();
        v
    });
    cx.simulate_resize(size(px(1320.), px(800.)));
    cx.run_until_parked();
    let (index, row, r) = editor.read_with(cx, |v, _| {
        let doc = v.ws.doc().unwrap();
        let s = &v.preview.stage;
        let i = doc
            .elements
            .iter()
            .filter(|e| e.depth == 1)
            .position(|e| e.id == "n72")
            .unwrap();
        let bounds = s.hits.rect(i).unwrap();
        assert_eq!(bounds, [87, 6, 55, 16]);
        (
            i,
            doc.row(i).unwrap(),
            s.transform().rect(bounds.map(|n| n as f32)),
        )
    });
    let check = |cx: &mut gpui::VisualTestContext, raw: Option<&str>, w: i32| {
        editor.read_with(cx, |v, _| {
            let doc = v.ws.doc().unwrap();
            assert_eq!(doc.node, row);
            assert_eq!(doc.elements[row].attrs.get("size").map(String::as_str), raw);
            assert_eq!(v.preview.stage.hits.rect(index), Some([87, 6, w, 16]));
        });
    };
    cx.simulate_mouse_move(r.center(), None, Modifiers::default());
    cx.simulate_click(r.center(), Modifiers::default());
    cx.run_until_parked();
    check(cx, None, 55);
    let east = point(r.right(), r.center().y);
    cx.simulate_mouse_move(east, None, Modifiers::default());
    cx.run_until_parked();
    HANDLE_PAINT.with(|p| p.set(None));
    cx.update(|w, cx| redraw(w, cx));
    assert_eq!(
        HANDLE_PAINT.with(|p| p.take()),
        Some(([1, 0], gpui::CursorStyle::ResizeLeftRight)),
        "missing inherited grip"
    );
    cx.simulate_click(east, Modifiers::default());
    cx.run_until_parked();
    check(cx, None, 55);
    assert!(!editor.read_with(cx, |v, _| v.ws.any_dirty()));
    let end = point(east.x + px(8.), east.y);
    let free = Modifiers {
        alt: true,
        ..Default::default()
    };
    cx.simulate_mouse_down(east, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_move(end, Some(MouseButton::Left), free);
    cx.simulate_mouse_up(end, MouseButton::Left, free);
    cx.run_until_parked();
    check(cx, Some("63,16"), 63);
    assert_eq!(fs::read(&path).unwrap(), original);
    println!("INHERIT n72 55x16 -> 63x16 disk=unchanged");
    editor.update_in(cx, |v, _, cx| v.history(false, cx));
    cx.run_until_parked();
    check(cx, None, 55);
    editor.update_in(cx, |v, _, cx| v.history(true, cx));
    cx.run_until_parked();
    check(cx, Some("63,16"), 63);
    editor.update_in(cx, |v, _, cx| {
        v.ws.flush_tabs(&[v.ws.active]).unwrap();
        cx.notify();
    });
    let mut reopened = Workspace::editor(fgui_model::Project::open(tmp.path()).unwrap());
    let file = reopened
        .entries
        .iter()
        .position(|e| e.id == "pstgu6v")
        .unwrap();
    reopened.open(file).unwrap();
    let node = reopened
        .doc()
        .unwrap()
        .elements
        .iter()
        .find(|e| e.id == "n72")
        .unwrap();
    assert_eq!(node.attrs["size"], "63,16");
    assert_eq!(node.attrs["pkg"], "nk9ejx23");
    assert_eq!(node.attrs["src"], "p06b7x");
    assert_eq!(fs::read(&child).unwrap(), child_before);
    println!("INHERIT undo=omitted redo=63,16 reopen=63,16 source=unchanged");
}

#[gpui::test]
#[ignore = "requires isolated --context fixture and Builder UI"]
async fn context_targets_window(cx: &mut gpui::TestAppContext) {
    let root = std::path::PathBuf::from(std::env::var_os("REA_PARITY_POINTER").unwrap());
    assert!(root.join("probe.tsv").is_file());
    let project = fgui_model::Project::open(&root).unwrap();
    let (editor, cx) = cx.add_window_view(|w, cx| {
        let mut v = Editor::new(Workspace::editor(project), w, cx);
        let i = v.ws.entries.iter().position(|e| e.id == "pstgu6v").unwrap();
        v.ws.open(i).unwrap();
        v.ws.clear_selection();
        v
    });
    cx.simulate_resize(size(px(1320.), px(800.)));
    cx.run_until_parked();
    let at = |x: f32| {
        editor.read_with(cx, |v, _| {
            v.preview.stage.transform().rect([x, 200., 0., 0.]).origin
        })
    };
    let (overlap, solo, one, two) = (at(20.), at(88.), at(136.), at(177.));
    let ids = |cx: &mut gpui::VisualTestContext| {
        editor.read_with(cx, |v, _| {
            let d = v.ws.doc().unwrap();
            d.selection()
                .into_iter()
                .map(|i| d.elements[d.row(i).unwrap()].id.clone())
                .collect::<Vec<_>>()
        })
    };
    let right = |cx: &mut gpui::VisualTestContext, pt| {
        cx.simulate_mouse_move(pt, None, Modifiers::default());
        cx.simulate_mouse_down(pt, MouseButton::Right, Modifiers::default());
        cx.simulate_mouse_up(pt, MouseButton::Right, Modifiers::default());
        cx.run_until_parked();
        assert!(editor.read_with(cx, |v, _| v.popup.is_some()));
    };
    let disabled = |cx: &mut gpui::VisualTestContext, name: &'static str| {
        let pt = cx.debug_bounds(name).unwrap().center();
        cx.simulate_mouse_move(pt, None, Modifiers::default());
        cx.simulate_click(pt, Modifiers::default());
        cx.run_until_parked();
        assert!(
            editor.read_with(cx, |v, _| v.popup.is_some() && !v.ws.any_dirty()),
            "enabled {name}"
        );
    };
    let escape = |cx: &mut gpui::VisualTestContext| {
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
    };
    cx.simulate_mouse_move(overlap, None, Modifiers::default());
    cx.run_until_parked();
    let hovered = editor.read_with(cx, |v, _| {
        v.preview
            .stage
            .hover_row()
            .map(|i| v.ws.doc().unwrap().elements[i].id.clone())
    });
    assert_eq!(
        hovered.as_deref(),
        Some("ctxback"),
        "locked overlay intercepted hover"
    );
    cx.simulate_click(overlap, Modifiers::default());
    cx.run_until_parked();
    assert_eq!(ids(cx), ["ctxback"]);
    right(cx, overlap);
    assert_eq!(ids(cx), ["ctxback"]);
    disabled(cx, "context-paste");
    escape(cx);
    println!("CTX overlap hover=click=right=ctxback paste=disabled");
    right(cx, solo);
    assert!(
        ids(cx).is_empty(),
        "locked background retained a stale selection"
    );
    disabled(cx, "context-delete");
    disabled(cx, "context-copy");
    escape(cx);
    cx.simulate_mouse_move(solo, None, Modifiers::default());
    cx.simulate_click(solo, Modifiers::default());
    cx.run_until_parked();
    assert!(ids(cx).is_empty());
    println!("CTX locked-only background=empty");
    cx.simulate_mouse_move(one, None, Modifiers::default());
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        let i = v.preview.stage.hover_row().expect("no group hover");
        assert_eq!(v.ws.doc().unwrap().elements[i].id, "ctxgroup");
    });
    cx.simulate_click(one, Modifiers::default());
    cx.run_until_parked();
    assert_eq!(ids(cx), ["ctxgroup"]);
    right(cx, two);
    assert_eq!(ids(cx), ["ctxgroup"]);
    disabled(cx, "context-delete");
    disabled(cx, "context-cut");
    escape(cx);
    println!("CTX member=ctxone sibling=ctxtwo target=ctxgroup");
    cx.simulate_keystrokes("ctrl-a");
    cx.run_until_parked();
    let all = ids(cx);
    assert!(!all
        .iter()
        .any(|id| matches!(id.as_str(), "ctxlock" | "ctxsolo" | "ctxone" | "ctxtwo")));
    assert!(all.iter().any(|id| id == "ctxgroup"));
    right(cx, one);
    assert_eq!(ids(cx), all);
    disabled(cx, "context-delete");
    disabled(cx, "context-cut");
    escape(cx);
    println!("CTX multi group-protected count={}", all.len());
    editor.update_in(cx, |v, _, cx| {
        let d = v.ws.doc().unwrap();
        let row = d.elements.iter().position(|e| e.id == "ctxlock").unwrap();
        let offset = d
            .layer_rows("")
            .iter()
            .position(|&(_, i)| i == row)
            .unwrap();
        v.preview
            .stage
            .scroll
            .scroll_to_item(offset, gpui::ScrollStrategy::Center);
        cx.notify();
    });
    cx.run_until_parked();
    let pt = cx
        .debug_bounds("context-layer-ctxlock")
        .expect("locked layer")
        .center();
    right(cx, pt);
    assert_eq!(ids(cx), ["ctxlock"]);
    for name in [
        "context-delete",
        "context-cut",
        "context-copy",
        "context-down",
        "context-up",
    ] {
        disabled(cx, name);
    }
    escape(cx);
    println!(
        "CTX layer=ctxlock blocked=delete,cut,copy,down,up all={} clean",
        all.len()
    );
}

fn isolated_builder_panel() -> tempfile::TempDir {
    let root = std::path::PathBuf::from(std::env::var_os("REA_PARITY_POINTER").unwrap());
    assert!(root.join("probe.tsv").is_file());
    let tmp = tempfile::tempdir().unwrap();
    fn copy_dir(src: &Path, dst: &Path) {
        fs::create_dir_all(dst).unwrap();
        for child in fs::read_dir(src).unwrap() {
            let child = child.unwrap();
            let kind = child.file_type().unwrap();
            let to = dst.join(child.file_name());
            if kind.is_dir() {
                copy_dir(&child.path(), &to)
            } else if kind.is_file() {
                fs::copy(child.path(), to).unwrap();
            }
        }
    }
    copy_dir(&root.join("assets/Basic"), &tmp.path().join("assets/Basic"));

    copy_dir(
        &root.join("assets/Builder"),
        &tmp.path().join("assets/Builder"),
    );
    tmp
}

#[gpui::test]
#[ignore = "requires unmodified ImagePropsPanel and Builder UI"]
async fn exchange_position_window(cx: &mut gpui::TestAppContext) {
    let tmp = isolated_builder_panel();
    let path = tmp
        .path()
        .join("assets/Builder/inspectors/ImagePropsPanel.xml");
    let original = fs::read(&path).unwrap();
    let project = fgui_model::Project::open(tmp.path()).unwrap();
    let (editor, cx) = cx.add_window_view(|window, cx| {
        let mut v = Editor::new(Workspace::editor(project), window, cx);
        let i = v.ws.entries.iter().position(|e| e.id == "pstgu6v").unwrap();
        v.ws.open(i).unwrap();
        v.ws.clear_selection();
        v
    });
    cx.simulate_resize(size(px(1320.), px(800.)));
    cx.run_until_parked();
    let center = |id: &str| {
        editor.read_with(cx, |v, _| {
            let d = v.ws.doc().unwrap();
            let stage = &v.preview.stage;
            let i = d
                .elements
                .iter()
                .filter(|e| e.depth == 1)
                .position(|e| e.id == id)
                .unwrap();
            stage
                .transform()
                .rect(stage.hits.rect(i).unwrap().map(|v| v as f32))
                .center()
        })
    };
    let (a, b) = (center("n71"), center("n76"));
    let menu = |cx: &mut gpui::VisualTestContext, pt| {
        cx.simulate_mouse_move(pt, None, Modifiers::default());
        cx.simulate_mouse_down(pt, MouseButton::Right, Modifiers::default());
        cx.simulate_mouse_up(pt, MouseButton::Right, Modifiers::default());
        cx.run_until_parked();
        let command = cx
            .debug_bounds("context-exchange")
            .expect("missing exchange command")
            .center();
        cx.simulate_mouse_move(command, None, Modifiers::default());
        cx.simulate_click(command, Modifiers::default());
        cx.run_until_parked();
    };
    menu(cx, a);
    assert!(
        editor.read_with(cx, |v, _| v.popup.is_some() && !v.ws.any_dirty()),
        "single selection must disable exchange"
    );
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    cx.simulate_mouse_move(b, None, Modifiers::default());
    cx.simulate_click(
        b,
        Modifiers {
            shift: true,
            ..Default::default()
        },
    );
    cx.run_until_parked();
    let check = |cx: &mut gpui::VisualTestContext, xy: [&str; 2]| {
        editor.read_with(cx, |v, _| {
            let doc = v.ws.doc().unwrap();
            assert_eq!(doc.selection().len(), 2);
            for (k, (id, size)) in [("n71", "80,19"), ("n76", "42,20")].iter().enumerate() {
                let row = doc.elements.iter().position(|e| e.id == *id).unwrap();
                assert!(doc.selected(row));
                let attrs = &doc.elements[row].attrs;
                assert_eq!(attrs["xy"], xy[k]);
                assert_eq!(attrs["size"], *size);
            }
        })
    };
    check(cx, ["4,6", "87,30"]);
    menu(cx, b);
    check(cx, ["87,30", "4,6"]);
    assert!(editor.read_with(cx, |v, _| v.popup.is_none() && v.ws.any_dirty()));
    assert_eq!(fs::read(&path).unwrap(), original);
    println!(
        "EXCHANGE single=disabled n71=87,30 n76=4,6 sizes=unchanged selection=2 disk=unchanged"
    );
    editor.update_in(cx, |v, _, cx| v.history(false, cx));
    cx.run_until_parked();
    check(cx, ["4,6", "87,30"]);
    editor.update_in(cx, |v, _, cx| v.history(true, cx));
    cx.run_until_parked();
    check(cx, ["87,30", "4,6"]);
    editor.update_in(cx, |v, _, cx| {
        v.ws.flush_tabs(&[v.ws.active]).unwrap();
        cx.notify();
    });
    let mut reopened = Workspace::editor(fgui_model::Project::open(tmp.path()).unwrap());
    let i = reopened
        .entries
        .iter()
        .position(|e| e.id == "pstgu6v")
        .unwrap();
    reopened.open(i).unwrap();
    for (id, xy) in [("n71", "87,30"), ("n76", "4,6")] {
        assert_eq!(
            reopened
                .doc()
                .unwrap()
                .elements
                .iter()
                .find(|e| e.id == id)
                .unwrap()
                .attrs["xy"],
            xy
        );
    }
    println!("EXCHANGE undo=one-step redo=ok reopen=ok");
}

#[gpui::test]
#[ignore = "requires unmodified Builder UI probe"]
async fn replace_instance_window(cx: &mut gpui::TestAppContext) {
    let tmp = isolated_builder_panel();
    let path = tmp
        .path()
        .join("assets/Builder/inspectors/ImagePropsPanel.xml");
    let original = fs::read(&path).unwrap();
    let project = fgui_model::Project::open(tmp.path()).unwrap();
    let (editor, cx) = cx.add_window_view(|window, cx| {
        let mut v = Editor::new(Workspace::editor(project), window, cx);
        let i = v.ws.entries.iter().position(|e| e.id == "pstgu6v").unwrap();
        v.ws.open(i).unwrap();
        v.ws.clear_selection();
        v
    });
    cx.simulate_resize(size(px(1320.), px(800.)));
    cx.run_until_parked();
    let pt = editor.read_with(cx, |v, _| {
        let d = v.ws.doc().unwrap();
        let stage = &v.preview.stage;
        let i = d
            .elements
            .iter()
            .filter(|e| e.depth == 1)
            .position(|e| e.id == "n76")
            .unwrap();
        stage
            .transform()
            .rect(stage.hits.rect(i).unwrap().map(|v| v as f32))
            .center()
    });
    let click = |cx: &mut gpui::VisualTestContext, label: &'static str| {
        let center = cx
            .debug_bounds(label)
            .unwrap_or_else(|| panic!("missing {label}"))
            .center();
        cx.simulate_mouse_move(center, None, Modifiers::default());
        cx.simulate_click(center, Modifiers::default());
        cx.run_until_parked();
    };
    let open = |cx: &mut gpui::VisualTestContext| {
        cx.simulate_mouse_move(pt, None, Modifiers::default());
        cx.simulate_mouse_down(pt, MouseButton::Right, Modifiers::default());
        cx.simulate_mouse_up(pt, MouseButton::Right, Modifiers::default());
        cx.run_until_parked();
        click(cx, "context-replace");
    };
    let check = |cx: &mut gpui::VisualTestContext, src: &str, file: &str| {
        editor.read_with(cx, |v, _| {
            let doc = v.ws.doc().unwrap();
            assert_eq!(doc.selection().len(), 1);
            let e = &doc.elements[doc.node];
            assert_eq!(e.id, "n76");
            assert_eq!(e.name, "brightness");
            assert_eq!(e.attrs["size"], "42,20");
            assert_eq!(e.attrs["xy"], "87,30");
            assert_eq!(e.attrs["src"], src);
            assert_eq!(e.attrs["fileName"], file);
            assert_eq!(e.attrs["pkg"], "nk9ejx23");
        })
    };
    open(cx);
    click(cx, "replace-cancel");
    check(cx, "au3n69", "Input/NumericInput.xml");
    assert!(!editor.read_with(cx, |v, _| v.ws.any_dirty()));
    editor.update_in(cx, |v, _, _| {
        let i = v.ws.doc().unwrap().entry;
        assert!(v.ws.replace_instance(i).unwrap_err().contains("循环引用"));
        assert!(!v.ws.any_dirty());
    });
    open(cx);
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(!editor.read_with(cx, |v, _| v.replacing || v.ws.any_dirty()));
    println!("REPLACE self=blocked escape=clean");
    open(cx);
    assert!(editor.read_with(cx, |v, _| v.replacing));
    cx.simulate_input("au3n5y");
    cx.run_until_parked();
    editor.read_with(cx, |v, cx| {
        assert_eq!(v.replace_query.read(cx).content.to_string(), "au3n5y")
    });
    cx.run_until_parked();
    click(cx, "replace-nk9ejx23au3n5y");
    assert!(!editor.read_with(cx, |v, _| v.replacing));
    check(cx, "au3n5y", "ColorPicker/ColorInput.xml");
    assert_eq!(fs::read(&path).unwrap(), original);
    println!("REPLACE cancel=clean n76 brightness 87,30 42,20 ui://nk9ejx23au3n5y disk=unchanged");
    editor.update_in(cx, |v, _, cx| v.history(false, cx));
    cx.run_until_parked();
    check(cx, "au3n69", "Input/NumericInput.xml");
    editor.update_in(cx, |v, _, cx| v.history(true, cx));
    cx.run_until_parked();
    check(cx, "au3n5y", "ColorPicker/ColorInput.xml");
    editor.update_in(cx, |v, _, cx| {
        v.ws.flush_tabs(&[v.ws.active]).unwrap();
        cx.notify();
    });
    let mut reopened = Workspace::editor(fgui_model::Project::open(tmp.path()).unwrap());
    let i = reopened
        .entries
        .iter()
        .position(|e| e.id == "pstgu6v")
        .unwrap();
    reopened.open(i).unwrap();
    let e = reopened
        .doc()
        .unwrap()
        .elements
        .iter()
        .find(|e| e.id == "n76")
        .unwrap();
    assert_eq!(e.attrs["src"], "au3n5y");
    assert_eq!(e.attrs["fileName"], "ColorPicker/ColorInput.xml");
    println!("REPLACE undo=ok redo=ok reopen=ColorPicker/ColorInput.xml");
    let inherited = |cx: &mut gpui::VisualTestContext, width: f32, src: &str| {
        editor.read_with(cx, |v, _| {
            let doc = v.ws.doc().unwrap();
            let row = doc.elements.iter().position(|e| e.id == "n72").unwrap();
            let e = &doc.elements[row];
            assert!(!e.attrs.contains_key("size"));
            assert_eq!(e.attrs["src"], src);
            let i = doc
                .elements
                .iter()
                .filter(|e| e.depth == 1)
                .position(|e| e.id == "n72")
                .unwrap();
            let rect = v.preview.stage.hits.rect(i).unwrap().map(|n| n as f32);
            assert_eq!(rect, [87., 6., width, 16.]);
            v.preview.stage.transform().rect(rect).center()
        })
    };
    cx.run_until_parked();
    let point = inherited(cx, 55., "p06b7x");
    cx.simulate_mouse_move(point, None, Modifiers::default());
    cx.simulate_mouse_down(point, MouseButton::Right, Modifiers::default());
    cx.simulate_mouse_up(point, MouseButton::Right, Modifiers::default());
    cx.run_until_parked();
    click(cx, "context-replace");
    cx.simulate_input("au3n5y");
    cx.run_until_parked();
    click(cx, "replace-nk9ejx23au3n5y");
    inherited(cx, 30., "au3n5y");
    editor.update_in(cx, |v, _, cx| v.history(false, cx));
    cx.run_until_parked();
    inherited(cx, 55., "p06b7x");
    editor.update_in(cx, |v, _, cx| v.history(true, cx));
    cx.run_until_parked();
    inherited(cx, 30., "au3n5y");
    editor.update_in(cx, |v, _, cx| {
        v.ws.flush_tabs(&[v.ws.active]).unwrap();
        cx.notify();
    });
    let mut second = Workspace::editor(fgui_model::Project::open(tmp.path()).unwrap());
    second.open(i).unwrap();
    let e = second
        .doc()
        .unwrap()
        .elements
        .iter()
        .find(|e| e.id == "n72")
        .unwrap();
    assert_eq!(e.attrs["src"], "au3n5y");
    assert!(!e.attrs.contains_key("size"));
    println!("REPLACE n72 inherited=55x16->30x16 undo=55x16 redo=30x16 reopen=size-omitted");
    // Cross the package boundary twice; verify each saved version from a cold project.
    let choose = |cx: &mut gpui::VisualTestContext, query: &str, row: &'static str| {
        open(cx);
        cx.simulate_input(query);
        cx.run_until_parked();
        click(cx, row);
        assert!(!editor.read_with(cx, |v, _| v.replacing));
    };
    let verify_ref = |ws: &Workspace, local: bool| {
        let doc = ws.doc().unwrap();
        let node = doc.elements.iter().find(|e| e.id == "n76").unwrap();
        assert_eq!(node.name, "brightness");
        assert_eq!(node.attrs["xy"], "87,30");
        assert_eq!(node.attrs["size"], "42,20");
        let (src, file, pkg) = if local {
            ("au3n2s", "inspectors/TextPropsPanel.xml", None)
        } else {
            ("au3n5y", "ColorPicker/ColorInput.xml", Some("nk9ejx23"))
        };
        assert_eq!(node.attrs["src"], src);
        assert_eq!(node.attrs["fileName"], file);
        assert_eq!(node.attrs.get("pkg").map(String::as_str), pkg);
    };
    for (local, query, row) in [
        (true, "au3n2s", "replace-2pshu6oiau3n2s"),
        (false, "au3n5y", "replace-nk9ejx23au3n5y"),
    ] {
        let before = fs::read(&path).unwrap();
        choose(cx, query, row);
        let verify = |cx: &mut gpui::VisualTestContext, expected: bool| {
            editor.read_with(cx, |v, _| {
                verify_ref(&v.ws, expected);
                let current = v.ws.doc().unwrap();
                assert_eq!(current.elements[current.node].id, "n76");
                let index = v.instance_source().unwrap();
                assert_eq!(
                    v.ws.entries[index].id,
                    if expected { "au3n2s" } else { "au3n5y" }
                );
            })
        };
        verify(cx, local);
        editor.update_in(cx, |v, _, cx| v.history(false, cx));
        cx.run_until_parked();
        verify(cx, !local);
        editor.update_in(cx, |v, _, cx| v.history(true, cx));
        cx.run_until_parked();
        verify(cx, local);
        assert_eq!(fs::read(&path).unwrap(), before);
        editor.update_in(cx, |v, _, cx| {
            v.ws.flush_tabs(&[v.ws.active]).unwrap();
            cx.notify();
        });
        cx.run_until_parked();
        let mut fresh = Workspace::editor(fgui_model::Project::open(tmp.path()).unwrap());
        let entry = fresh
            .entries
            .iter()
            .position(|e| e.id == "pstgu6v")
            .unwrap();
        fresh.open(entry).unwrap();
        verify_ref(&fresh, local);
        println!(
            "REPLACE n76 src={query} pkg={} undo=ok redo=ok disk=deferred reopen=ok",
            if local { "omitted" } else { "nk9ejx23" }
        );
    }
}

#[gpui::test]
#[ignore = "requires unmodified Builder UI probe"]
async fn replace_button_window(cx: &mut gpui::TestAppContext) {
    let tmp = isolated_builder_panel();
    let path = tmp
        .path()
        .join("assets/Builder/inspectors/ImagePropsPanel.xml");
    let original = fs::read(&path).unwrap();
    let (editor, cx) = button_test_window(&tmp, cx);
    let replace = |cx: &mut gpui::VisualTestContext, id: &str, query: &str, row: &'static str| {
        choose_replacement(&editor, cx, id, query, row)
    };
    replace(cx, "n74", "rm0l7v", "replace-nk9ejx23rm0l7v");
    let verify = |cx: &mut gpui::VisualTestContext, src: &str| {
        editor.read_with(cx, |v, _| {
            let doc = v.ws.doc().unwrap();
            let e = &doc.elements[doc.node];
            assert_eq!(e.id, "n74");
            assert_eq!(e.name, "flipVT");
            assert_eq!(e.attrs["src"], src);
            assert_eq!(e.attrs["xy"], "145,57");
            assert_eq!(e.attrs["size"], "47,19");
        })
    };
    verify(cx, "rm0l7v");
    editor.update_in(cx, |v, _, cx| v.history(false, cx));
    cx.run_until_parked();
    verify(cx, "dp4f7u");
    editor.update_in(cx, |v, _, cx| v.history(true, cx));
    cx.run_until_parked();
    verify(cx, "rm0l7v");
    assert_eq!(fs::read(&path).unwrap(), original);
    editor.update_in(cx, |v, _, cx| {
        v.ws.flush_tabs(&[v.ws.active]).unwrap();
        cx.notify();
    });
    let saved = fs::read_to_string(&path).unwrap();
    let block = saved
        .split_once("id=\"n74\"")
        .unwrap()
        .1
        .split_once("</component>")
        .unwrap()
        .0;
    for attr in [
        "src=\"rm0l7v\"",
        "fileName=\"Button/Checkbox_as.xml\"",
        "title=\"上下\"",
        "target=\"n73\"",
        "sidePair=\"left-right\"",
    ] {
        assert!(block.contains(attr), "missing {attr}: {block}");
    }
    println!("BUTTON n74=rm0l7v title=上下 relation=n73:left-right undo=ok redo=ok disk=deferred");
    let reopen = |expected: &str| {
        let mut fresh = Workspace::editor(fgui_model::Project::open(tmp.path()).unwrap());
        let i = fresh
            .entries
            .iter()
            .position(|e| e.id == "pstgu6v")
            .unwrap();
        fresh.open(i).unwrap();
        let nodes = &fresh.doc().unwrap().elements;
        for (id, src, title) in [("n73", "rm0l7v", "左右"), ("n74", expected, "上下")] {
            let row = nodes.iter().position(|e| e.id == id).unwrap();
            assert_eq!(nodes[row].attrs["src"], src);
            let mut children = nodes[row + 1..].iter().take_while(|e| e.depth > 1);
            assert!(children
                .clone()
                .any(|e| e.kind == "Button" && e.attrs["title"] == title));
            if id == "n74" {
                assert!(children.any(|e| e.kind == "relation"
                    && e.attrs["target"] == "n73"
                    && e.attrs["sidePair"] == "left-right"));
            }
        }
    };
    let save = |cx: &mut gpui::VisualTestContext| {
        editor.update_in(cx, |v, _, cx| {
            v.ws.flush_tabs(&[v.ws.active]).unwrap();
            cx.notify();
        });
        cx.run_until_parked();
    };
    cx.run_until_parked();
    replace(cx, "n73", "rm0l7v", "replace-nk9ejx23rm0l7v");
    save(cx);
    reopen("rm0l7v");
    println!("BUTTON n73=rm0l7v title=左右 dependent=n74 reopen=ok");
    replace(cx, "n74", "au3n5y", "replace-nk9ejx23au3n5y");
    verify(cx, "au3n5y");
    save(cx);
    reopen("au3n5y");
    println!("BUTTON n74=au3n5y title=上下 relation=n73:left-right reopen=ok");
    let before = fs::read(&path).unwrap();
    replace(cx, "n74", "au3n2s", "replace-2pshu6oiau3n2s");
    editor.read_with(cx, |v, _| {
        assert!(!v.ws.any_dirty());
        assert!(v.status.contains("按钮"), "{}", v.status);
    });
    verify(cx, "au3n5y");
    assert_eq!(before, fs::read(&path).unwrap());
    println!("BUTTON plain=TextPropsPanel blocked=button-override clean");
}

#[gpui::test]
#[ignore = "requires unmodified Builder UI probe"]
async fn replace_bindings_window(cx: &mut gpui::TestAppContext) {
    let tmp = isolated_builder_panel();
    let path = tmp
        .path()
        .join("assets/Builder/inspectors/ImagePropsPanel.xml");
    let fixture = fs::read_to_string(&path)
        .unwrap()
        .replace(
            r#"<component id="n74""#,
            r#"<component id="n74" controller="button,1""#,
        )
        .replace(
            r#"<Button title="上下"/>"#,
            r#"<Button title="上下" icon="ui://nk9ejx23au3n3t"/>"#,
        );
    fs::write(&path, fixture.as_bytes()).unwrap();
    let original = fs::read(&path).unwrap();
    let (editor, cx) = button_test_window(&tmp, cx);
    let replace = |cx: &mut gpui::VisualTestContext, id: &str, query: &str, row: &'static str| {
        choose_replacement(&editor, cx, id, query, row)
    };
    let save = |cx: &mut gpui::VisualTestContext| {
        editor.update_in(cx, |v, _, cx| {
            v.ws.flush_tabs(&[v.ws.active]).unwrap();
            cx.notify();
        });
        cx.run_until_parked();
    };
    let verify = |ws: &Workspace, src: &str| {
        let doc = ws.doc().unwrap();
        let row = doc.elements.iter().position(|e| e.id == "n74").unwrap();
        let node = &doc.elements[row];
        assert_eq!(node.attrs["src"], src);
        assert_eq!(node.attrs["controller"], "button,1");
        let mut children = doc.elements[row + 1..].iter().take_while(|e| e.depth > 1);
        assert!(children.clone().any(|e| e.kind == "Button"
            && e.attrs["title"] == "上下"
            && e.attrs["icon"] == "ui://nk9ejx23au3n3t"));
        assert!(children.any(|e| e.kind == "relation"
            && e.attrs["target"] == "n73"
            && e.attrs["sidePair"] == "left-right"));
    };
    editor.read_with(cx, |v, _| verify(&v.ws, "dp4f7u"));
    replace(cx, "n74", "rm0l7v", "replace-nk9ejx23rm0l7v");
    editor.read_with(cx, |v, _| verify(&v.ws, "rm0l7v"));
    editor.update_in(cx, |v, _, cx| v.history(false, cx));
    cx.run_until_parked();
    editor.read_with(cx, |v, _| verify(&v.ws, "dp4f7u"));
    editor.update_in(cx, |v, _, cx| v.history(true, cx));
    cx.run_until_parked();
    assert_eq!(fs::read(&path).unwrap(), original);
    save(cx);
    let mut fresh = Workspace::editor(fgui_model::Project::open(tmp.path()).unwrap());
    let i = fresh
        .entries
        .iter()
        .position(|e| e.id == "pstgu6v")
        .unwrap();
    fresh.open(i).unwrap();
    verify(&fresh, "rm0l7v");
    println!("BIND n74=rm0l7v controller=button,1 icon=ui://nk9ejx23au3n3t title=上下 relation=n73 undo=ok redo=ok reopen=ok");
    let before = fs::read(&path).unwrap();
    replace(cx, "n74", "au3n2s", "replace-2pshu6oiau3n2s");
    editor.read_with(cx, |v, _| {
        verify(&v.ws, "rm0l7v");
        assert!(!v.ws.any_dirty());
        assert!(v.status.contains("控制器"), "{}", v.status);
    });
    assert_eq!(fs::read(&path).unwrap(), before);
    println!("BIND missing-controller=blocked clean");
}

fn button_test_window<'a>(
    tmp: &tempfile::TempDir,
    cx: &'a mut gpui::TestAppContext,
) -> (Entity<Editor>, &'a mut gpui::VisualTestContext) {
    let project = fgui_model::Project::open(tmp.path()).unwrap();
    let (editor, cx) = cx.add_window_view(|window, cx| {
        let mut v = Editor::new(Workspace::editor(project), window, cx);
        let i = v.ws.entries.iter().position(|e| e.id == "pstgu6v").unwrap();
        v.ws.open(i).unwrap();
        v.ws.clear_selection();
        v
    });
    cx.simulate_resize(size(px(1320.), px(800.)));
    cx.run_until_parked();
    (editor, cx)
}
fn choose_replacement(
    editor: &Entity<Editor>,
    cx: &mut gpui::VisualTestContext,
    id: &str,
    query: &str,
    row: &'static str,
) {
    let click = |cx: &mut gpui::VisualTestContext, label: &'static str| {
        let center = cx
            .debug_bounds(label)
            .unwrap_or_else(|| panic!("missing {label}"))
            .center();
        cx.simulate_mouse_move(center, None, Modifiers::default());
        cx.simulate_click(center, Modifiers::default());
        cx.run_until_parked();
    };
    let replace = |cx: &mut gpui::VisualTestContext, id: &str, query: &str, row: &'static str| {
        let pt = editor.read_with(cx, |v, _| {
            let d = v.ws.doc().unwrap();
            let stage = &v.preview.stage;
            let i = d
                .elements
                .iter()
                .filter(|e| e.depth == 1)
                .position(|e| e.id == id)
                .unwrap();
            stage
                .transform()
                .rect(stage.hits.rect(i).unwrap().map(|v| v as f32))
                .center()
        });

        cx.simulate_mouse_move(pt, None, Modifiers::default());
        cx.simulate_mouse_down(pt, MouseButton::Right, Modifiers::default());
        cx.simulate_mouse_up(pt, MouseButton::Right, Modifiers::default());
        cx.run_until_parked();
        click(cx, "context-replace");

        assert!(
            editor.read_with(cx, |v, _| v.replacing),
            "{id} replacement unavailable"
        );
        cx.simulate_input(query);
        cx.run_until_parked();
        click(cx, row);
        assert!(!editor.read_with(cx, |v, _| v.replacing));
    };
    replace(cx, id, query, row);
}

#[gpui::test]
#[ignore = "requires unmodified Builder UI probe"]
async fn extract_component_window(cx: &mut gpui::TestAppContext) {
    run_extract_window(cx, false);
}

#[gpui::test]
#[ignore = "requires unmodified Builder UI probe"]
async fn extract_inherited_window(cx: &mut gpui::TestAppContext) {
    run_extract_window(cx, true);
}

#[gpui::test]
#[ignore = "requires unmodified Builder UI probe"]
async fn extract_rotation_window(cx: &mut gpui::TestAppContext) {
    run_transform_window(cx, false, Some(("rotation", "30")));
}
#[gpui::test]
#[ignore = "requires unmodified Builder UI probe"]
async fn extract_scale_window(cx: &mut gpui::TestAppContext) {
    run_transform_window(cx, false, Some(("scale", "1.5,2")));
}
fn run_extract_window(cx: &mut gpui::TestAppContext, inherited: bool) {
    run_transform_window(cx, inherited, None);
}
fn run_transform_window(
    cx: &mut gpui::TestAppContext,
    inherited: bool,
    transform: Option<(&str, &str)>,
) {
    let second = if inherited { "n72" } else { "n76" };
    let local = if inherited { "83,0" } else { "83,24" };
    let initial = if inherited { "87,6" } else { "87,30" };
    let dimensions = if inherited { "138,19" } else { "125,44" };
    let source_id = if inherited { "p06b7x" } else { "au3n69" };

    let tmp = isolated_builder_panel();
    let source_path = tmp
        .path()
        .join("assets/Basic/ColorPicker/ColorInputWithPreset.xml");
    let source_bytes = fs::read(&source_path).unwrap();
    let path = tmp
        .path()
        .join("assets/Builder/inspectors/ImagePropsPanel.xml");
    if let Some((key, value)) = transform {
        let xml = fs::read_to_string(&path).unwrap();
        let tag = r#"<component id="n76""#;
        assert_eq!(xml.matches(tag).count(), 1);
        fs::write(
            &path,
            xml.replacen(tag, &format!(r#"{tag} {key}="{value}""#), 1),
        )
        .unwrap();
    }
    let original = fs::read(&path).unwrap();
    let project = fgui_model::Project::open(tmp.path()).unwrap();
    let (editor, cx) = cx.add_window_view(|window, cx| {
        let mut v = Editor::new(Workspace::editor(project), window, cx);
        let i = v.ws.entries.iter().position(|e| e.id == "pstgu6v").unwrap();
        v.ws.open(i).unwrap();
        v.ws.clear_selection();
        v
    });
    cx.simulate_resize(size(px(1320.), px(800.)));
    cx.run_until_parked();
    let center = |id: &str| {
        editor.read_with(cx, |v, _| {
            let d = v.ws.doc().unwrap();
            let stage = &v.preview.stage;
            let i = d
                .elements
                .iter()
                .filter(|e| e.depth == 1)
                .position(|e| e.id == id)
                .unwrap();
            stage
                .transform()
                .rect(stage.hits.rect(i).unwrap().map(|v| v as f32))
                .center()
        })
    };
    let (a, b) = (center("n71"), center(second));

    let click = |cx: &mut gpui::VisualTestContext, label: &'static str| {
        let pos = cx
            .debug_bounds(label)
            .unwrap_or_else(|| panic!("missing {label}"))
            .center();
        cx.simulate_mouse_move(pos, None, Modifiers::default());
        cx.simulate_click(pos, Modifiers::default());
        cx.run_until_parked();
    };
    let open = |cx: &mut gpui::VisualTestContext| {
        cx.simulate_mouse_move(b, None, Modifiers::default());
        cx.simulate_mouse_down(b, MouseButton::Right, Modifiers::default());
        cx.simulate_mouse_up(b, MouseButton::Right, Modifiers::default());
        cx.run_until_parked();
        click(cx, "context-extract");
    };
    let child = path.with_file_name("Component1.xml");
    let registry = tmp.path().join("assets/Builder/package.xml");
    let before = fs::read(&registry).unwrap();
    cx.simulate_click(a, Modifiers::default());
    cx.run_until_parked();
    cx.simulate_mouse_move(b, None, Modifiers::default());
    cx.simulate_click(
        b,
        Modifiers {
            shift: true,
            ..Default::default()
        },
    );
    cx.run_until_parked();
    assert_eq!(
        editor.read_with(cx, |v, _| v.ws.doc().unwrap().selection().len()),
        2
    );
    open(cx);
    click(cx, "extract-cancel");
    assert!(!child.exists());
    assert_eq!(fs::read(&registry).unwrap(), before);
    assert!(editor.read_with(cx, |v, _| !v.ws.any_dirty()
        && v.ws.doc().unwrap().selection().len() == 2));
    open(cx);
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(editor.read_with(cx, |v, _| v.extracting.is_none() && !v.ws.any_dirty()));
    open(cx);
    // A conflicting file appears while the dialog is open. Do not overwrite it.
    fs::write(&child, b"external child").unwrap();
    click(cx, "extract-confirm");
    assert!(editor.read_with(cx, |v, _| v
        .extracting
        .as_ref()
        .is_some_and(|(_, msg)| !msg.is_empty())
        && !v.ws.any_dirty()));
    assert_eq!(fs::read(&child).unwrap(), b"external child");
    assert_eq!(fs::read(&registry).unwrap(), before);
    fs::remove_file(&child).unwrap();
    fs::write(
        &path,
        [original.as_slice(), b"\n<!-- external -->"].concat(),
    )
    .unwrap();
    click(cx, "extract-confirm");
    assert!(!child.exists());
    assert_eq!(fs::read(&registry).unwrap(), before);
    assert!(editor.read_with(cx, |v, _| v.extracting.is_some() && !v.ws.any_dirty()));
    fs::write(&path, &original).unwrap();
    println!("EXTRACT escape=clean conflict=preserved external-parent=blocked registry=unchanged");
    click(cx, "extract-confirm");
    editor.read_with(cx, |v, cx| {
        assert!(
            child.exists(),
            "status={} dialog={:?} name={}",
            v.status,
            v.extracting,
            v.extract_name.read(cx).content
        )
    });
    let child_bytes = fs::read(&child).unwrap();
    let check = |cx: &mut gpui::VisualTestContext| {
        editor.read_with(cx, |v, _| {
            let doc = v.ws.doc().unwrap();
            assert!(v.ws.any_dirty());
            assert_eq!(doc.selection().len(), 1);
            let node = &doc.elements[doc.node];
            assert_eq!(node.id, "n71");
            assert_eq!(node.kind, "component");
            assert_eq!(node.attrs["xy"], "4,6");
            assert_eq!(node.attrs["fileName"], "inspectors/Component1.xml");
            assert!(!node.attrs.contains_key("size"));
            assert!(!doc.elements.iter().any(|e| e.id == second));
            assert_eq!(
                v.ws.entries[v.instance_source().unwrap()].id,
                node.attrs["src"]
            );
        })
    };
    check(cx);
    assert_eq!(fs::read(&path).unwrap(), original);
    println!("EXTRACT cancel=clean created=Component1.xml parent=draft n71=4,6 selection=1");
    editor.update_in(cx, |v, _, cx| v.history(false, cx));
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        let doc = v.ws.doc().unwrap();
        assert!(doc
            .elements
            .iter()
            .any(|e| e.id == "n71" && e.kind == "text"));
        assert!(doc
            .elements
            .iter()
            .any(|e| e.id == second && e.attrs["xy"] == initial));
    });
    editor.update_in(cx, |v, _, cx| v.history(true, cx));
    cx.run_until_parked();
    check(cx);
    editor.update_in(cx, |v, _, cx| {
        v.ws.flush_tabs(&[v.ws.active]).unwrap();
        cx.notify();
    });
    assert_eq!(fs::read(&child).unwrap(), child_bytes);
    let project = fgui_model::Project::open(tmp.path()).unwrap();
    let pkg = project.package("Builder").unwrap();
    let parent = project
        .load_component(pkg, "pstgu6v")
        .unwrap()
        .display_elements();
    let instance = parent.iter().find(|e| e.id == "n71").unwrap();
    let extracted = project.load_component(pkg, &instance.attrs["src"]).unwrap();
    assert_eq!(extracted.doc.root.attr("size"), Some(dimensions));
    let nodes = extracted.display_elements();
    assert_eq!(nodes.len(), 2);
    assert_eq!(nodes[0].id, "n71");
    assert_eq!(nodes[0].attrs["text"], "颜色");
    assert_eq!(nodes[0].attrs["xy"], "0,0");
    assert_eq!(nodes[1].id, second);
    assert_eq!(nodes[1].attrs["xy"], local);
    assert_eq!(nodes[1].attrs["pkg"], "nk9ejx23");
    assert_eq!(nodes[1].attrs["src"], source_id);
    if let Some((key, value)) = transform {
        assert_eq!(nodes[1].attrs[key], value);
        assert_eq!(nodes[1].attrs["size"], "42,20");
        println!(
            "TRANSFORM {key}={value} component=125x44 n76=83,24 size=42,20 history=ok reopen=ok"
        );
    }
    if inherited {
        assert!(!nodes[1].attrs.contains_key("size"));
        assert_eq!(fs::read(&source_path).unwrap(), source_bytes);
        println!("INHERITED extract=138x19 n72=83,0 size=omitted source=unchanged undo=ok redo=ok reopen=ok");
    } else {
        println!("EXTRACT undo=ok redo=ok reopen=125x44 n71=0,0 n76=83,24 pkg=nk9ejx23");
    }
}

#[gpui::test]
#[ignore = "requires unmodified Builder UI probe"]
async fn extract_rollback_window(_cx: &mut gpui::TestAppContext) {
    let tmp = isolated_builder_panel();
    let project = fgui_model::Project::open(tmp.path()).unwrap();
    let package = tmp.path().join("assets/Builder");
    let registry = package.join("package.xml");
    let before = fs::read(&registry).unwrap();
    let child = package.join("inspectors/Rejected.xml");
    let err = project
        .create_extracted_component(
            "Builder",
            "pstgu6v",
            "Rejected",
            [4, 6],
            [125, 44],
            &["n71".into(), "n76".into()],
            |_, _| {
                assert!(child.exists());
                assert_ne!(fs::read(&registry).unwrap(), before);
                Err("parent failed".to_owned())
            },
        )
        .unwrap_err();
    assert!(err.to_string().contains("parent failed"));
    assert_eq!(fs::read(&registry).unwrap(), before);
    assert!(!child.exists());
    let mut ws = Workspace::editor(project);
    let idx = ws.entries.iter().position(|e| e.id == "pstgu6v").unwrap();
    ws.open(idx).unwrap();
    let row = ws
        .doc()
        .unwrap()
        .elements
        .iter()
        .position(|e| e.id == "n73")
        .unwrap();
    ws.select_only(row);
    assert!(!ws.can_extract_component());
    assert!(ws.extract_component("Rejected").is_err());
    assert!(!ws.any_dirty());
    assert!(!child.exists());
    assert_eq!(fs::read(&registry).unwrap(), before);
    println!("EXTRACT rejected-parent=rolled-back reference=blocked");
}

#[gpui::test]
#[ignore = "requires unmodified Builder UI probe"]
async fn extract_relations_window(cx: &mut gpui::TestAppContext) {
    relation_window(cx, false);
}
#[gpui::test]
#[ignore = "requires unmodified Builder UI probe"]
async fn extract_layout_window(cx: &mut gpui::TestAppContext) {
    relation_window(cx, true);
}
fn relation_window(cx: &mut gpui::TestAppContext, layout: bool) {
    let tmp = isolated_builder_panel();
    let path = tmp
        .path()
        .join("assets/Builder/inspectors/ImagePropsPanel.xml");
    if layout {
        let raw = fs::read_to_string(&path).unwrap().replace("\r\n", "\n");
        let before = r#"<component id="n73" name="flipHZ" src="dp4f7u" fileName="Button/EmCheckbox_as.xml" pkg="nk9ejx23" xy="87,57" size="47,19">
      <Button title="左右"/>
    </component>"#;
        let after = r#"<component id="n73" name="flipHZ" src="au3n69" fileName="Input/NumericInput.xml" pkg="nk9ejx23" xy="87,57" size="47,19"/>"#;
        assert_eq!(raw.matches(before).count(), 1);
        fs::write(&path, raw.replace(before, after)).unwrap();
    }
    let original = fs::read(&path).unwrap();
    let project = fgui_model::Project::open(tmp.path()).unwrap();
    let (editor, cx) = cx.add_window_view(|window, cx| {
        let mut v = Editor::new(Workspace::editor(project), window, cx);
        let i = v.ws.entries.iter().position(|e| e.id == "pstgu6v").unwrap();
        v.ws.open(i).unwrap();
        v.ws.clear_selection();
        v
    });
    cx.simulate_resize(size(px(1320.), px(800.)));
    cx.run_until_parked();
    let center = |id: &str| {
        editor.read_with(cx, |v, _| {
            let d = v.ws.doc().unwrap();
            let stage = &v.preview.stage;
            let i = d
                .elements
                .iter()
                .filter(|e| e.depth == 1)
                .position(|e| e.id == id)
                .unwrap();
            stage
                .transform()
                .rect(stage.hits.rect(i).unwrap().map(|v| v as f32))
                .center()
        })
    };
    let (a, b) = (center("n73"), center("n74"));

    let click = |cx: &mut gpui::VisualTestContext, label: &'static str| {
        let pos = cx
            .debug_bounds(label)
            .unwrap_or_else(|| panic!("missing {label}"))
            .center();
        cx.simulate_mouse_move(pos, None, Modifiers::default());
        cx.simulate_click(pos, Modifiers::default());
        cx.run_until_parked();
    };
    let open = |cx: &mut gpui::VisualTestContext| {
        cx.simulate_mouse_move(b, None, Modifiers::default());
        cx.simulate_mouse_down(b, MouseButton::Right, Modifiers::default());
        cx.simulate_mouse_up(b, MouseButton::Right, Modifiers::default());
        cx.run_until_parked();
        click(cx, "context-extract");
    };

    let registry = tmp.path().join("assets/Builder/package.xml");
    let before = fs::read(&registry).unwrap();
    for (id, point) in [("n73", a), ("n74", b)] {
        editor.update_in(cx, |v, _, cx| {
            v.ws.clear_selection();
            cx.notify();
        });
        cx.run_until_parked();
        let first = editor.read_with(cx, |v, _| {
            let doc = v.ws.doc().unwrap();
            let stage = &v.preview.stage;
            let i = doc
                .elements
                .iter()
                .filter(|e| e.depth == 1)
                .position(|e| e.id == "n71")
                .unwrap();
            stage
                .transform()
                .rect(stage.hits.rect(i).unwrap().map(|v| v as f32))
                .center()
        });
        cx.simulate_mouse_move(first, None, Modifiers::default());
        cx.simulate_click(first, Modifiers::default());
        cx.run_until_parked();
        cx.simulate_mouse_move(point, None, Modifiers::default());
        cx.simulate_click(
            point,
            Modifiers {
                shift: true,
                ..Default::default()
            },
        );
        cx.run_until_parked();
        cx.simulate_mouse_down(point, MouseButton::Right, Modifiers::default());
        cx.simulate_mouse_up(point, MouseButton::Right, Modifiers::default());
        cx.run_until_parked();
        click(cx, "context-extract");
        editor.update_in(cx, |v, _, _| {
            let doc = v.ws.doc().unwrap();
            assert_eq!(doc.selection().len(), 2);
            assert!(doc
                .elements
                .iter()
                .enumerate()
                .any(|(i, e)| e.id == id && doc.selected(i)));
            assert!(v.popup.is_some() && v.extracting.is_none());
            assert!(v.ws.extract_component("Rejected").is_err());
            assert!(!v.ws.any_dirty());
        });
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        assert_eq!(fs::read(&path).unwrap(), original);
        assert_eq!(fs::read(&registry).unwrap(), before);
        assert!(!path.with_file_name("Rejected.xml").exists());
        println!(
            "REL boundary=n71+{id} menu=disabled execution=blocked parent=clean registry=unchanged"
        );
    }
    editor.update_in(cx, |v, _, cx| {
        v.ws.clear_selection();
        cx.notify();
    });
    cx.run_until_parked();
    cx.simulate_click(a, Modifiers::default());
    cx.run_until_parked();
    cx.simulate_mouse_move(b, None, Modifiers::default());
    cx.simulate_click(
        b,
        Modifiers {
            shift: true,
            ..Default::default()
        },
    );
    cx.run_until_parked();
    assert_eq!(
        editor.read_with(cx, |v, _| v.ws.doc().unwrap().selection().len()),
        2
    );
    editor.read_with(cx, |v, _| {
        assert!(!v.ws.doc().unwrap().can_remove_selection())
    });
    open(cx);
    assert!(
        editor.read_with(cx, |v, _| v.extracting.is_some()),
        "internal relation extraction disabled"
    );
    click(cx, "extract-confirm");
    editor.read_with(cx, |v, _| {
        assert!(v.ws.any_dirty(), "{} {:?}", v.status, v.extracting)
    });
    assert_eq!(fs::read(&path).unwrap(), original);
    let assert_link = |nodes: &[fgui_model::ElementInfo], xy: &str| {
        let row = nodes.iter().position(|e| e.id == "n74").unwrap();
        assert_eq!(nodes[row].attrs["xy"], xy);
        assert!(nodes.iter().any(|e| e.id == "n73"));
        let children = nodes[row + 1..].iter().take_while(|e| e.depth > 1);
        assert!(children.clone().any(|e| e.kind == "relation"
            && e.attrs["target"] == "n73"
            && e.attrs["sidePair"] == "left-right"));
        assert!(children
            .clone()
            .any(|e| e.kind == "Button" && e.attrs["title"] == "上下"));
    };
    editor.update_in(cx, |v, _, cx| v.history(false, cx));
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        assert_link(&v.ws.doc().unwrap().elements, "145,57")
    });
    editor.update_in(cx, |v, _, cx| v.history(true, cx));
    cx.run_until_parked();
    editor.update_in(cx, |v, _, cx| {
        v.ws.flush_tabs(&[v.ws.active]).unwrap();
        cx.notify();
    });
    let project = fgui_model::Project::open(tmp.path()).unwrap();
    let pkg = project.package("Builder").unwrap();
    let parent = project
        .load_component(pkg, "pstgu6v")
        .unwrap()
        .display_elements();
    assert!(!parent.iter().any(|e| e.id == "n74"));
    let instance = parent.iter().find(|e| e.id == "n73").unwrap();
    assert_eq!(instance.attrs["xy"], "87,57");
    let extracted = project.load_component(pkg, &instance.attrs["src"]).unwrap();
    assert_eq!(extracted.doc.root.attr("size"), Some("105,19"));
    let nodes = extracted.display_elements();
    assert_link(&nodes, "58,0");
    println!("REL internal=n74->n73 side=left-right size=105x19 n74=58,0 title=上下 undo=ok redo=ok reopen=ok");
    if !layout {
        return;
    }
    let child_id = instance.attrs["src"].clone();
    let child_path = extracted.path.clone();
    let before_child = fs::read(&child_path).unwrap();
    editor.update_in(cx, |v, _, cx| {
        let idx = v.ws.entries.iter().position(|e| e.id == child_id).unwrap();
        v.ws.open(idx).unwrap();
        let index =
            v.ws.doc()
                .unwrap()
                .elements
                .iter()
                .position(|e| e.id == "n73")
                .unwrap();
        v.ws.select_only(index);
        cx.notify();
    });
    cx.run_until_parked();
    let measure = |cx: &mut gpui::VisualTestContext, width: i32, x: i32| {
        editor.read_with(cx, |v, _| {
            let doc = v.ws.doc().unwrap();
            let stage = &v.preview.stage;
            let left = doc.elements.iter().find(|e| e.id == "n73").unwrap();
            assert_eq!(left.attrs["size"], format!("{width},19"), "{}", v.status);
            assert_link(&doc.elements, &format!("{x},0"));
            let follower = doc.elements.iter().find(|e| e.id == "n74").unwrap();
            assert_eq!(follower.attrs["size"], "47,19");
            assert_eq!(x - width, 11);
            // HitMap clips the follower to the child's 105px viewport.
            assert_eq!(stage.hits.rect(1).unwrap(), [x, 0, (105 - x).min(47), 19]);
            let tr = stage.transform();
            let a = tr.rect([0., 0., width as f32, 19.]);
            (point(a.right(), a.center().y), tr.scale)
        })
    };
    let (handle, scale) = measure(cx, 47, 58);
    let alt = Modifiers {
        alt: true,
        ..Default::default()
    };
    let end = point(handle.x + px(12. * scale), handle.y);
    cx.simulate_mouse_move(handle, None, Modifiers::default());
    cx.simulate_mouse_down(handle, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_move(end, Some(MouseButton::Left), alt);
    cx.simulate_mouse_up(end, MouseButton::Left, alt);
    cx.run_until_parked();
    measure(cx, 59, 70);
    assert_eq!(fs::read(&child_path).unwrap(), before_child);
    editor.update_in(cx, |v, _, cx| v.history(false, cx));
    cx.run_until_parked();
    measure(cx, 47, 58);
    editor.update_in(cx, |v, _, cx| v.history(true, cx));
    cx.run_until_parked();
    measure(cx, 59, 70);
    editor.update_in(cx, |v, _, cx| {
        v.ws.flush_tabs(&[v.ws.active]).unwrap();
        cx.notify();
    });
    let reopened = fgui_model::Project::open(tmp.path()).unwrap();
    let child = reopened
        .load_component(reopened.package("Builder").unwrap(), &child_id)
        .unwrap();
    assert_link(&child.display_elements(), "70,0");
    assert_eq!(child.display_elements()[0].attrs["size"], "59,19");
    println!("LAYOUT n73=47->59 n74=58->70 gap=11 hit=ok undo=ok redo=ok reopen=ok");
}

#[gpui::test]
#[ignore = "requires unmodified Builder UI probe"]
async fn extract_group_window(cx: &mut gpui::TestAppContext) {
    group_window(cx, "plain");
}
#[gpui::test]
#[ignore = "requires unmodified Builder UI probe"]
async fn extract_nested_group_window(cx: &mut gpui::TestAppContext) {
    group_window(cx, "nested");
}
#[gpui::test]
#[ignore = "requires unmodified Builder UI probe"]
async fn extract_horizontal_group_window(cx: &mut gpui::TestAppContext) {
    group_window(cx, "horizontal");
}
#[gpui::test]
#[ignore = "requires unmodified Builder UI probe"]
async fn extract_vertical_group_window(cx: &mut gpui::TestAppContext) {
    group_window(cx, "vertical");
}
fn group_window(cx: &mut gpui::TestAppContext, mode: &str) {
    let vertical = mode == "vertical";
    let bounds = if vertical { "47,43" } else { "105,19" };
    let second = if vertical { "0,24" } else { "58,0" };
    let group_id = if mode == "nested" {
        "innerGroup"
    } else {
        "ctxgroup"
    };
    let tmp = isolated_builder_panel();
    let path = tmp
        .path()
        .join("assets/Builder/inspectors/ImagePropsPanel.xml");
    let mut raw = fs::read_to_string(&path).unwrap();
    for id in ["n73", "n74"] {
        let tag = format!(r#"<component id="{id}""#);
        raw = raw.replacen(&tag, &format!(r#"{tag} group="{group_id}""#), 1);
    }
    raw = raw.replace(
        "</displayList>",
        r#"  <group id="ctxgroup" name="checks" xy="87,57" size="105,19"/>
  </displayList>"#,
    );
    if mode == "nested" {
        raw = raw.replace(
            r#"<group id="ctxgroup""#,
            r#"<group id="innerGroup" name="inner" xy="87,57" size="105,19" group="ctxgroup"/>
    <group id="ctxgroup""#,
        );
    } else if mode == "horizontal" {
        raw = raw.replace(
            r#"<group id="ctxgroup""#,
            r#"<group advanced="true" layout="hz" colGap="11" id="ctxgroup""#,
        );
    }
    if vertical {
        raw = raw
            .replace(r#"xy="145,57""#, r#"xy="87,81""#)
            .replace("left-right", "top-bottom")
            .replace(
                r#"<group id="ctxgroup""#,
                r#"<group advanced="true" layout="vt" lineGap="5" id="ctxgroup""#,
            )
            .replace(r#"size="105,19""#, r#"size="47,43""#);
    }
    fs::write(&path, raw.as_bytes()).unwrap();
    let reg = tmp.path().join("assets/Builder/package.xml");
    let before = fs::read(&reg).unwrap();
    for locked in [false, true] {
        let xml = if locked {
            raw.replacen("id=\"n74\"", "id=\"n74\" locked=\"true\"", 1)
        } else {
            raw.clone()
        };
        fs::write(&path, &xml).unwrap();
        let mut ws = Workspace::editor(fgui_model::Project::open(tmp.path()).unwrap());
        let idx = ws.entries.iter().position(|e| e.id == "pstgu6v").unwrap();
        ws.open(idx).unwrap();
        let id = if locked { "ctxgroup" } else { "n73" };
        let row = ws
            .doc()
            .unwrap()
            .elements
            .iter()
            .position(|e| e.id == id)
            .unwrap();
        ws.select_only(row);
        assert!(!ws.can_extract_component());
        assert!(ws.extract_component("BlockedGroup").is_err());
        assert!(!ws.any_dirty());
        assert_eq!(fs::read_to_string(&path).unwrap(), xml);
        assert_eq!(fs::read(&reg).unwrap(), before);
        assert!(!path.with_file_name("BlockedGroup.xml").exists());
    }
    fs::write(&path, &raw).unwrap();
    println!("GROUP member-only=blocked locked-member=blocked registry=unchanged");
    let project = fgui_model::Project::open(tmp.path()).unwrap();
    let (editor, cx) = cx.add_window_view(|window, cx| {
        let mut v = Editor::new(Workspace::editor(project), window, cx);
        let i = v.ws.entries.iter().position(|e| e.id == "pstgu6v").unwrap();
        v.ws.open(i).unwrap();
        v.ws.clear_selection();
        v
    });
    cx.simulate_resize(size(px(1320.), px(800.)));
    cx.run_until_parked();
    let center = |id: &str| {
        editor.read_with(cx, |v, _| {
            let d = v.ws.doc().unwrap();
            let stage = &v.preview.stage;
            let i = d
                .elements
                .iter()
                .filter(|e| e.depth == 1)
                .position(|e| e.id == id)
                .unwrap();
            stage
                .transform()
                .rect(stage.hits.rect(i).unwrap().map(|v| v as f32))
                .center()
        })
    };
    let a = center("n73");
    // In the vertical fixture n86 occludes the second member. Right-click the exposed first member.
    let b = if vertical { a } else { center("n74") };

    let click = |cx: &mut gpui::VisualTestContext, label: &'static str| {
        let pos = cx
            .debug_bounds(label)
            .unwrap_or_else(|| panic!("missing {label}"))
            .center();
        cx.simulate_mouse_move(pos, None, Modifiers::default());
        cx.simulate_click(pos, Modifiers::default());
        cx.run_until_parked();
    };
    let open = |cx: &mut gpui::VisualTestContext| {
        cx.simulate_mouse_move(b, None, Modifiers::default());
        cx.simulate_mouse_down(b, MouseButton::Right, Modifiers::default());
        cx.simulate_mouse_up(b, MouseButton::Right, Modifiers::default());
        cx.run_until_parked();
        editor.read_with(cx, |v, _| {
            let doc = v.ws.doc().unwrap();
            assert_eq!(doc.elements[doc.node].id, "ctxgroup");
        });
        click(cx, "context-extract");
    };

    cx.simulate_click(a, Modifiers::default());
    cx.run_until_parked();
    assert!(editor.read_with(cx, |v, _| v.ws.doc().unwrap().group_selected()));
    open(cx);
    assert!(
        editor.read_with(cx, |v, _| v.extracting.is_some()),
        "group extraction disabled"
    );
    click(cx, "extract-confirm");
    assert_eq!(fs::read_to_string(&path).unwrap(), raw);
    let check = |cx: &mut gpui::VisualTestContext| {
        editor.read_with(cx, |v, _| {
            let doc = v.ws.doc().unwrap();
            let e = &doc.elements[doc.node];
            assert_eq!(e.id, "n73", "{} {:?}", v.status, v.extracting);
            assert_eq!(e.kind, "component");
            assert_eq!(e.attrs["xy"], "87,57");
            assert_eq!(e.attrs["fileName"], "inspectors/Component1.xml");
            assert!(!doc
                .elements
                .iter()
                .any(|e| e.attrs.get("group").is_some_and(|g| g == "ctxgroup")));
        })
    };
    check(cx);
    editor.update_in(cx, |v, _, cx| v.history(false, cx));
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        let doc = v.ws.doc().unwrap();
        assert_eq!(
            doc.elements
                .iter()
                .filter(|e| e.attrs.get("group").is_some_and(|s| s == group_id))
                .count(),
            2
        );
        assert!(doc
            .elements
            .iter()
            .any(|e| e.id == "ctxgroup" && e.kind == "group"));
    });
    editor.update_in(cx, |v, _, cx| v.history(true, cx));
    cx.run_until_parked();
    check(cx);
    editor.update_in(cx, |v, _, cx| {
        v.ws.flush_tabs(&[v.ws.active]).unwrap();
        cx.notify();
    });
    let project = fgui_model::Project::open(tmp.path()).unwrap();
    let pkg = project.package("Builder").unwrap();
    let parent = project
        .load_component(pkg, "pstgu6v")
        .unwrap()
        .display_elements();
    let instance = parent.iter().find(|e| e.id == "n73").unwrap();
    let extracted = project.load_component(pkg, &instance.attrs["src"]).unwrap();
    assert_eq!(extracted.doc.root.attr("size"), Some(bounds));
    let nodes = extracted.display_elements();
    for (id, xy) in [("n73", "0,0"), ("n74", second)] {
        let member = nodes.iter().find(|e| e.id == id).unwrap();
        assert_eq!(member.attrs["xy"], xy);
        assert_eq!(
            member.attrs.get("group").map(String::as_str),
            Some(group_id)
        );
    }
    assert!(!parent.iter().any(|e| e.id == "ctxgroup" || e.id == "n74"));
    let group = nodes
        .iter()
        .find(|e| e.id == "ctxgroup" && e.kind == "group")
        .unwrap();
    assert_eq!(group.attrs["xy"], "0,0");
    assert_eq!(group.attrs["size"], bounds);
    if mode == "nested" {
        let inner = nodes.iter().find(|e| e.id == "innerGroup").unwrap();
        assert_eq!(inner.attrs["group"], "ctxgroup");
        assert_eq!(inner.attrs["xy"], "0,0");
    } else if mode != "plain" {
        assert_eq!(group.attrs["advanced"], "true");
        assert_eq!(group.attrs["layout"], if vertical { "vt" } else { "hz" });
        assert_eq!(
            group.attrs[if vertical { "lineGap" } else { "colGap" }],
            if vertical { "5" } else { "11" }
        );
    }
    assert!(nodes.iter().any(|e| e.kind == "relation"
        && e.attrs["target"] == "n73"
        && e.attrs["sidePair"] == if vertical { "top-bottom" } else { "left-right" }));
    if mode == "plain" {
        println!("GROUP instance=n73 size=105x19 members=0,0;58,0 group=preserved relation=ok undo=ok redo=ok reopen=ok");
    } else {
        println!("GROUP mode={mode} size={bounds} n74={second} hierarchy=ok relation=ok history=ok reopen=ok");
    }
}

fn exercise(editor: &Entity<Editor>, window: &mut Window, cx: &mut App, file: &Path) {
    redraw(window, cx);
    redraw(window, cx);
    let dpi = window.scale_factor();
    println!("viewport {:?}", window.viewport_size());
    let t = editor.read(cx).preview.stage.transform();
    println!(
        "native scale={dpi}, canvas={:?}, fit={}",
        editor.read(cx).preview.stage.bounds.get(),
        t.scale
    );
    assert!(t.scale > 0.5);
    let area = editor.read(cx).preview.stage.bounds.get().size;
    if std::env::var_os("FGUI_UI").is_some_and(|s| !s.is_empty()) {
        assert!(editor.read(cx).skin.is_some(), "{}", editor.read(cx).status);
        let snapshot = fs::read(file).unwrap();
        editor.update(cx, |this, cx| this.reload_ui(window, cx));
        redraw(window, cx);
        assert_eq!(editor.read(cx).status, "已重新加载 Builder 工作台");
        assert_eq!(fs::read(file).unwrap(), snapshot);
        assert_eq!(editor.read(cx).preview.stage.bounds.get().size, area);
    }
    assert!(
        area.width > px(600.) && area.height > px(450.),
        "canvas too small: {area:?}"
    );
    editor.update(cx, |this, cx| this.toggle_panels(cx));
    redraw(window, cx);
    let wide = editor.read(cx).preview.stage.bounds.get().size;
    assert!(wide.width > area.width + px(400.));
    editor.update(cx, |this, cx| this.toggle_panels(cx));
    redraw(window, cx);
    assert_eq!(editor.read(cx).preview.stage.bounds.get().size, area);
    let pt = |x: f32, y: f32, dpi: f32| {
        let logical = |k: usize, v: f32| px(((t.origin[k] + v * t.scale) * dpi).round() / dpi);
        point(logical(0, x), logical(1, y))
    };
    use crate::desktop::docks::{Browser, Inspect};
    for (browser, page) in [
        (Browser::Controllers, Inspect::Gear),
        (Browser::Motions, Inspect::Relations),
        (Browser::Layers, Inspect::Source),
        (Browser::Layers, Inspect::Console),
        (Browser::Layers, Inspect::References),
        (Browser::Layers, Inspect::Plugins),
        (Browser::Layers, Inspect::Design),
    ] {
        editor.update(cx, |this, cx| {
            this.switch_browser(browser, cx);
            this.switch_inspector(page, cx);
        });
        redraw(window, cx);
        assert_eq!(editor.read(cx).inspect_page(), page);
        assert_eq!(editor.read(cx).preview.stage.bounds.get().size, area);
    }
    let before_switch = fs::read(file).unwrap();
    for phase in 0..=4 {
        editor.update(cx, |this, cx| this.probe_plugin_window(phase, cx));
        redraw(window, cx);
    }
    assert_eq!(fs::read(file).unwrap(), before_switch);
    editor.update(cx, |this, cx| {
        this.ws.switch_page("mode", "z").unwrap();
        cx.notify();
    });
    redraw(window, cx);
    assert_eq!(editor.read(cx).preview.stage.hits.rect(0), None);
    assert_eq!(fs::read(file).unwrap(), before_switch);
    editor.update(cx, |this, cx| {
        this.ws.switch_page("mode", "a").unwrap();
        cx.notify();
    });
    redraw(window, cx);
    assert!(editor.read(cx).preview.stage.hits.rect(0).is_some());
    if editor.read(cx).skin.is_some() {
        let original = fs::read(file).unwrap();
        let pan = editor.read(cx).preview.stage.view.pan;
        let bounds = editor.read(cx).preview.stage.bounds.get();
        let start = bounds.center();
        let end = gpui::point(start.x + gpui::px(17.), start.y + gpui::px(13.));
        editor.update(cx, |this, cx| {
            this.preview.stage.hand_tool = true;
            cx.notify();
        });
        redraw(window, cx);
        assert!(
            editor.read(cx).preview.stage.hand_tool,
            "hand tool lost on redraw"
        );
        pointer(window, cx, start, "down");
        assert!(
            matches!(
                editor.read(cx).preview.stage.gesture,
                Some(super::Gesture::Pan { .. })
            ),
            "hand tool did not start a pan"
        );
        pointer(window, cx, end, "drag");
        assert_ne!(
            editor.read(cx).preview.stage.view.pan,
            pan,
            "drag was not applied"
        );
        pointer(window, cx, end, "up");
        redraw(window, cx);
        assert_ne!(
            editor.read(cx).preview.stage.view.pan,
            pan,
            "pan lost after release"
        );
        assert_eq!(fs::read(file).unwrap(), original);
        editor.update(cx, |this, cx| {
            this.preview.stage.hand_tool = false;
            this.preview.stage.view.pan = pan;
            cx.notify();
        });
        redraw(window, cx);
    }
    let click = pt(50., 35., dpi);
    pointer(window, cx, click, "down");
    pointer(window, cx, click, "up");
    assert!(
        editor.read(cx).canvas_focus.is_focused(window),
        "canvas focus"
    );
    key(window, cx, "right");
    key(window, cx, "shift-down");
    assert!(fs::read_to_string(file).unwrap().contains(r#"xy="31,30""#));
    // Exercise the very same menu dispatch and form used for an empty package.
    // Return to the original tab without disturbing its selection or history.
    let original_tab = editor.read(cx).ws.doc().unwrap().entry;
    let before_create = fs::read(file).unwrap();
    redraw(window, cx);
    editor.update(cx, |this, cx| {
        let doc = this.ws.doc().unwrap();
        let index = doc.selection()[0];
        let stage = &this.preview.stage;
        let [x, y, w, h] = stage.hits.rect(index).unwrap();
        let t = stage.transform();
        let center = [x as f32 + w as f32 / 2., y as f32 + h as f32 / 2.];
        let at = |x, y| {
            let p = t.rect([x, y, 1., 1.]).origin;
            [f32::from(p.x), f32::from(p.y)]
        };
        let from = at(center[0] + w as f32 * 0.25, center[1]);
        let to = at(center[0], center[1] + h as f32 * 0.25);
        this.toggle_transform(cx);
        let rect = this.preview.stage.hits.rect(index).unwrap();
        let grip = rotation_grip(rect, t);
        let down = |pt: [f32; 2]| MouseDownEvent {
            button: MouseButton::Left,
            position: point(px(pt[0]), px(pt[1])),
            modifiers: Modifiers::default(),
            click_count: 1,
            first_mouse: false,
        };
        this.ws.set_graph_shape("regular").unwrap();
        let regular = fs::read(file).unwrap();
        let right = at(center[0] + 15., center[1]);
        let reduced = at(center[0] + 9., center[1]);
        this.canvas_down(&down(right), window, cx);
        this.preview
            .stage
            .update(Some(MouseButton::Left), reduced, false);
        assert_eq!(
            this.preview.stage.changes().unwrap()[0].attrs["distances"],
            "0.6,1,1"
        );
        assert_eq!(fs::read(file).unwrap(), regular);
        this.cancel_drag(cx);
        this.release(reduced, false, cx);
        assert_eq!(fs::read(file).unwrap(), regular);
        this.canvas_down(&down(right), window, cx);
        this.release(reduced, false, cx);
        assert!(fs::read_to_string(file)
            .unwrap()
            .contains(r#"distances="0.6,1,1""#));
        this.ws.history(false).unwrap();
        assert_eq!(fs::read(file).unwrap(), regular);
        this.ws.history(false).unwrap();
        this.ws.set_graph_shape("polygon").unwrap();
        let triangle = fs::read(file).unwrap();
        let top = at(center[0], y as f32);
        let moved = at(center[0] + 6., y as f32 + 5.);
        let mut double = down(top);
        double.click_count = 2;
        this.canvas_down(&double, window, cx);
        assert_eq!(this.editing.as_ref().unwrap().0, "顶点坐标:1");
        assert!(this.leave(cx));
        let snap = at(center[0] + 17., y as f32 + 6.);
        this.canvas_down(&down(top), window, cx);
        this.preview
            .stage
            .update(Some(MouseButton::Left), snap, false);
        assert_eq!(
            this.preview.stage.changes().unwrap()[0].attrs["points"],
            "40,6,40,30,0,30"
        );
        assert!(matches!(&this.preview.stage.gesture,Some(Gesture::Vertex(d)) if d.snapped==[true,false]));
        this.preview
            .stage
            .update(Some(MouseButton::Left), snap, true);
        assert_eq!(
            this.preview.stage.changes().unwrap()[0].attrs["points"],
            "37,6,40,30,0,30"
        );
        assert!(matches!(&this.preview.stage.gesture,Some(Gesture::Vertex(d)) if d.snapped==[false,false]));
        this.cancel_drag(cx);
        let mut delete = down(top);
        delete.modifiers.alt = true;
        this.canvas_down(&delete, window, cx);
        assert_eq!(fs::read(file).unwrap(), triangle);
        let midpoint = at(center[0] - 10., y as f32 + 15.);
        let mut add = down(midpoint);
        add.modifiers.shift = true;
        this.canvas_down(&add, window, cx);
        let quad = fs::read_to_string(file).unwrap();
        assert!(
            quad.contains(r#"points="20,0,40,30,0,30,10,15""#),
            "{}: {quad}",
            this.status
        );
        let mut delete = down(midpoint);
        delete.modifiers.alt = true;
        this.canvas_down(&delete, window, cx);
        assert_eq!(fs::read(file).unwrap(), triangle);
        this.ws.history(false).unwrap();
        assert_eq!(fs::read_to_string(file).unwrap(), quad);
        this.ws.history(false).unwrap();
        assert_eq!(fs::read(file).unwrap(), triangle);
        this.canvas_down(&down(top), window, cx);
        this.preview
            .stage
            .update(Some(MouseButton::Left), moved, false);
        let preview = this.preview.stage.changes().unwrap();
        assert_eq!(preview[0].attrs["points"], "26,5,40,30,0,30");
        assert_eq!(fs::read(file).unwrap(), triangle);
        this.cancel_drag(cx);
        this.release(moved, false, cx);
        assert_eq!(fs::read(file).unwrap(), triangle);
        this.canvas_down(&down(top), window, cx);
        this.release(moved, false, cx);
        assert!(fs::read_to_string(file)
            .unwrap()
            .contains(r#"points="26,5,40,30,0,30""#));
        this.ws.history(false).unwrap();
        assert_eq!(fs::read(file).unwrap(), triangle);
        this.ws.history(false).unwrap();
        assert_eq!(fs::read(file).unwrap(), before_create);
        this.canvas_down(&down(grip), window, cx);
        assert!(
            matches!(this.preview.stage.gesture, Some(Gesture::Rotate(_))),
            "{}",
            this.status
        );
        this.cancel_drag(cx);
        let pivot = pivot_point(rect, t, pivot_value(this.ws.doc().unwrap()));
        this.canvas_down(&down(pivot), window, cx);
        assert!(matches!(
            this.preview.stage.gesture,
            Some(Gesture::Pivot(_))
        ));
        this.release(at(center[0], center[1]), false, cx);
        assert!(fs::read_to_string(file).unwrap().contains("pivot="));
        this.ws.history(false).unwrap();
        assert_eq!(fs::read(file).unwrap(), before_create);
        this.toggle_transform(cx);
        this.start_rotation(from).unwrap();
        this.preview
            .stage
            .update(Some(MouseButton::Left), to, false);
        assert!(this.preview.stage.offset().is_some());
        assert_eq!(fs::read(file).unwrap(), before_create);
        this.cancel_drag(cx);
        this.start_rotation(from).unwrap();
        this.release(to, false, cx);
        assert!(
            fs::read_to_string(file).unwrap().contains("rotation="),
            "{}",
            this.status
        );
        this.ws.history(false).unwrap();
        assert_eq!(fs::read(file).unwrap(), before_create);
    });
    redraw(window, cx);
    for (action, name) in [("新建包", "WindowPack"), ("新建组件", "WindowCard")] {
        editor.update(cx, |this, cx| this.project_action(action, window, cx));
        redraw(window, cx);
        assert!(editor.read(cx).value.focus_handle(cx).is_focused(window));
        editor.update(cx, |this, cx| {
            this.value.update(cx, |f, cx| f.set(name.to_owned(), cx));
            this.project_action("保存", window, cx);
            assert!(this.editing.is_none(), "{}", this.status);
        });
        redraw(window, cx);
    }
    editor.update(cx, |this, cx| {
        let entry = this.ws.doc().unwrap().entry;
        assert_eq!(this.ws.entries[entry].path, "WindowPack/WindowCard.xml");
        assert!(this
            .ws
            .project
            .root
            .join("assets/WindowPack/WindowCard.xml")
            .is_file());
        this.ws.close();
        this.project_tools.package = None;
        assert_eq!(this.ws.doc().unwrap().entry, original_tab);
        cx.notify();
    });
    redraw(window, cx);
    assert_eq!(fs::read(file).unwrap(), before_create);
    // Give the second document an independent, editable object. A bad input in
    // either tab must block the first write without dropping the other draft.
    editor.update(cx,|this,cx|{
        let other=this.ws.entries.iter().position(|e|e.path=="WindowPack/WindowCard.xml").unwrap();
        let second=this.ws.project.root.join("assets/WindowPack/WindowCard.xml");
        let original2=r#"<component size="80,60"><displayList><graph id="sample" xy="1,2" size="20,10" type="rect"/></displayList></component>"#;
        fs::write(&second,original2).unwrap();
        this.edit_attribute("alpha","1",window,cx);this.value.update(cx,|v,cx|v.set("0.65".into(),cx));this.stage_attribute(cx);assert_eq!(this.staged_count(),1,"{}",this.status);assert!(this.ws.nudge([2,0]).is_err());assert_eq!(this.ws.doc().unwrap().pending.len(),1);
        assert_eq!(fs::read(file).unwrap(),before_create);assert!(!this.can_close_editor(cx));
        this.edit_attribute("xy","31,30",window,cx);
        this.value.update(cx,|v,cx|v.set("35,32".into(),cx));
        this.open_tab(other,cx);assert_eq!(fs::read(file).unwrap(),before_create);
        this.edit_attribute("xy","1,2",window,cx);this.value.update(cx,|v,cx|v.set("invalid".into(),cx));
        this.save_all(cx);assert_eq!(fs::read(file).unwrap(),before_create);assert!(!this.can_close_editor(cx));
        this.value.update(cx,|v,cx|v.set("4,6".into(),cx));
        this.open_tab(original_tab,cx);assert_eq!(this.value.read(cx).content.as_ref(),"35,32");
        fs::write(&second,format!("{original2} ")).unwrap();this.save_all(cx);
        assert_eq!(fs::read(file).unwrap(),before_create);assert!(this.changed_input(cx));
        fs::write(&second,original2).unwrap();this.save_all(cx);assert!(this.can_close_editor(cx),"{}",this.status);
        assert!(fs::read_to_string(&second).unwrap().contains(r#"xy="4,6""#));
        assert!(fs::read_to_string(file).unwrap().contains(r#"xy="35,32""#));
        assert!(fs::read_to_string(file).unwrap().contains(r#"alpha="0.65""#));
        this.ws.history(false).unwrap();assert_eq!(fs::read(file).unwrap(),before_create);
        this.open_tab(other,cx);this.ws.history(false).unwrap();assert_eq!(fs::read_to_string(second).unwrap(),original2);
        this.close_tab(cx);assert_eq!(this.ws.doc().unwrap().entry,original_tab);
    });
    redraw(window, cx);
    let search = editor.read(cx).search.clone();
    if editor.read(cx).skin.is_some() {
        editor.update(cx, |this, cx| this.open_resource_search(window, cx));
        assert_eq!(
            editor.read(cx).docks.library,
            crate::desktop::docks::LibraryPage::Search
        );
    } else {
        window.focus(&search.focus_handle(cx));
    }
    redraw(window, cx);
    let snapshot = fs::read(file).unwrap();
    key(window, cx, "left");
    assert!(search.focus_handle(cx).is_focused(window));
    assert_eq!(fs::read(file).unwrap(), snapshot);
    if editor.read(cx).skin.is_some() {
        editor.update(cx, |this, cx| {
            let entry = this.ws.doc().unwrap().entry;
            this.docks.favorites.insert(entry);
            this.docks.library = crate::desktop::docks::LibraryPage::Favorites;
            cx.notify();
        });
        redraw(window, cx);
        editor.update(cx, |this, cx| {
            this.docks.library = crate::desktop::docks::LibraryPage::Resources;
            this.ws.set_split_library(true);
            this.thumbnail_size = Some(70);
            let entry = this.ws.doc().unwrap().entry;
            let row = this.ws.fold_library(Some(entry)).unwrap();
            this.scroll_resource(row);
            assert!(this
                .ws
                .split_library
                .as_ref()
                .unwrap()
                .files
                .contains(&entry));
            cx.notify();
        });
        redraw(window, cx);
        editor.update(cx, |this, cx| {
            assert!(f32::from(this.file_scroll.0.borrow().base_handle.bounds().size.width) > 0.);
            assert!(
                f32::from(
                    this.folder_scroll
                        .0
                        .borrow()
                        .base_handle
                        .bounds()
                        .size
                        .width
                ) > 0.
            );
            this.thumbnail_size = Some(30);
            let entry = this.ws.doc().unwrap().entry;
            let row = this.ws.fold_library(Some(entry)).unwrap();
            this.scroll_resource(row);
            cx.notify();
        });
        redraw(window, cx);
        editor.update(cx, |this, cx| {
            assert!(
                this.file_columns() > 1,
                "small thumbnails should form a grid at dock width {}",
                this.library_width
            );
            let list = this.file_scroll.0.borrow().base_handle.bounds();
            assert!(f32::from(list.size.height) > 0.);
            this.thumbnail_size = None;
            this.ws.set_split_library(false);
            this.docks.favorites.clear();
            let selected = this.ws.doc().unwrap().node;
            this.layer_search.update(cx, |field, cx| {
                field.set("no-matching-layer-987".into(), cx)
            });
            assert_eq!(this.ws.doc().unwrap().node, selected);
            window.focus(&this.layer_search.focus_handle(cx));
            cx.notify();
        });
        redraw(window, cx);
        key(window, cx, "left");
        assert!(editor
            .read(cx)
            .layer_search
            .focus_handle(cx)
            .is_focused(window));
        editor.update(cx, |this, cx| {
            this.layer_search
                .update(cx, |field, cx| field.set(String::new(), cx));
            window.focus(&this.canvas_focus);
        });
        redraw(window, cx);
        assert_eq!(editor.read(cx).preview.stage.bounds.get().size, area);
        assert_eq!(fs::read(file).unwrap(), snapshot);
    }
    let value = editor.read(cx).value.clone();
    editor.update(cx, |this, cx| {
        this.editing = Some(("xy".into(), "31,30".into()));
        this.value
            .update(cx, |field, cx| field.set("31,30".into(), cx));
        cx.notify();
    });
    redraw(window, cx);
    window.focus(&value.focus_handle(cx));
    redraw(window, cx);
    key(window, cx, "left");
    assert!(value.focus_handle(cx).is_focused(window));
    assert_eq!(fs::read(file).unwrap(), snapshot);
    let start = pt(51., 45., dpi);
    pointer(window, cx, start, "down");
    pointer(window, cx, start, "up");
    assert!(
        editor.read(cx).canvas_focus.is_focused(window),
        "unchanged property must return focus"
    );
    let end = pt(61., 50., dpi);
    pointer(window, cx, start, "down");
    pointer(window, cx, end, "drag");
    assert!(editor.read(cx).preview.live.is_some(), "live drag");
    assert_eq!(fs::read(file).unwrap(), snapshot);
    key(window, cx, "escape");
    pointer(window, cx, end, "up");
    assert_eq!(fs::read(file).unwrap(), snapshot);
    for (i, scale) in [dpi, 1.25, 1.5, 2.0].into_iter().enumerate() {
        let x = 51. + i as f32 * 10.;
        let from = pt(x, 45., scale);
        let to = pt(x + 10., 45., scale);
        pointer(window, cx, from, "down");
        pointer(window, cx, to, "drag");
        pointer(window, cx, to, "up");
        let xy = format!("{},30", 41 + i * 10);
        assert_eq!(
            editor.read(cx).ws.doc().unwrap().elements[0].attrs["xy"],
            xy,
            "scale={scale}"
        );
        assert!(fs::read_to_string(file)
            .unwrap()
            .contains(&format!("xy=\"{xy}\"")));
    }
    key(window, cx, "ctrl-c");
    key(window, cx, "ctrl-v");
    assert_eq!(editor.read(cx).ws.doc().unwrap().elements.len(), 4);
    let before_group = fs::read(file).unwrap();
    key(window, cx, "ctrl-a");
    assert_eq!(editor.read(cx).ws.doc().unwrap().selection(), vec![0, 1]);
    assert_eq!(fs::read(file).unwrap(), before_group);
    redraw(window, cx);
    key(window, cx, "ctrl-g");
    assert!(editor.read(cx).ws.doc().unwrap().group_selected());
    key(window, cx, "right");
    let doc = editor.read(cx).ws.doc().unwrap();
    assert_eq!(doc.elements[0].attrs["xy"], "72,30");
    assert_eq!(doc.elements[2].attrs["xy"], "82,40");
    key(window, cx, "ctrl-shift-g");
    assert_eq!(editor.read(cx).ws.doc().unwrap().selection(), vec![0, 1]);
    for _ in 0..3 {
        editor.update(cx, |this, cx| this.history(false, cx));
        redraw(window, cx);
    }
    assert_eq!(fs::read(file).unwrap(), before_group);
    editor.update(cx, |this, cx| {
        this.ws.select_only(2);
        cx.notify();
    });
    redraw(window, cx);
    key(window, cx, "delete");
    assert_eq!(editor.read(cx).ws.doc().unwrap().elements.len(), 2);
    let resource = editor
        .read(cx)
        .ws
        .entries
        .iter()
        .position(|e| e.id == "i1")
        .unwrap();
    let before = fs::read(file).unwrap();
    editor.update(cx, |this, cx| {
        this.drop_resource(resource, [-5., -5.], window, cx)
    });
    assert_eq!(fs::read(file).unwrap(), before);
    // At 1:1 a rounded half-pixel can land in the next cell. Use the first
    // representable device pixel inside the intended cell, including fractional DPI.
    let drop_at = [0, 1].map(|i| ((t.origin[i] + [23., 16.][i] * t.scale) * dpi).ceil() / dpi);
    assert_eq!(t.local(drop_at).map(f32::floor), [23., 16.]);
    editor.update(cx, |this, cx| {
        this.drop_resource(resource, drop_at, window, cx)
    });
    redraw(window, cx);
    let doc = editor.read(cx).ws.doc().unwrap();
    assert_eq!(doc.elements.len(), 3);
    assert_eq!(doc.elements[doc.node].attrs["xy"], "23,16");
    assert_eq!(doc.elements[doc.node].attrs["size"], "9,7");
    editor.update(cx, |this, cx| this.history(false, cx));
    redraw(window, cx);
    assert_eq!(fs::read(file).unwrap(), before);
    editor.update(cx, |this, cx| {
        this.ws.select_only(0);
        this.ws.bind_gear("gearXY", Some("mode")).unwrap();
        cx.notify();
    });
    redraw(window, cx);
    let before = fs::read(file).unwrap();
    let from = pt(91., 45., dpi);
    let to = pt(101., 50., dpi);
    pointer(window, cx, from, "down");
    pointer(window, cx, to, "drag");
    assert_eq!(fs::read(file).unwrap(), before);
    assert_eq!(
        editor.read(cx).preview.live.as_ref().unwrap().hits.rect(0),
        Some([81, 35, 40, 30])
    );
    pointer(window, cx, to, "up");
    let doc = editor.read(cx).ws.doc().unwrap();
    assert_eq!(doc.elements[0].attrs["xy"], "71,30");
    assert_eq!(doc.gear_value("gearXY").unwrap().1, "81,35");
    key(window, cx, "right");
    assert_eq!(
        editor
            .read(cx)
            .ws
            .doc()
            .unwrap()
            .gear_value("gearXY")
            .unwrap()
            .1,
        "82,35"
    );
    let original = fs::read(file).unwrap();
    editor.update(cx, |this, cx| {
        this.control_action("", "新建控制器", window, cx)
    });
    redraw(window, cx);
    editor.update(cx, |this, cx| {
        this.value
            .update(cx, |field, cx| field.set("window_mode".into(), cx));
        this.apply(cx);
    });
    redraw(window, cx);
    assert!(editor
        .read(cx)
        .ws
        .doc()
        .unwrap()
        .pages
        .contains_key("window_mode"));
    editor.update(cx, |this, cx| {
        this.control_action("window_mode", "新增页", window, cx)
    });
    redraw(window, cx);
    editor.update(cx, |this, cx| {
        this.value
            .update(cx, |field, cx| field.set("Second".into(), cx));
        this.apply(cx);
    });
    redraw(window, cx);
    let page = editor.read(cx).ws.doc().unwrap().pages["window_mode"].clone();
    assert_ne!(page, "0");
    editor.update(cx, |this, cx| {
        this.control_action("window_mode", "设为默认", window, cx)
    });
    redraw(window, cx);
    assert_eq!(
        editor
            .read(cx)
            .ws
            .doc()
            .unwrap()
            .controllers
            .iter()
            .find(|c| c.name == "window_mode")
            .unwrap()
            .default,
        page
    );
    for _ in 0..3 {
        editor.update(cx, |this, cx| this.history(false, cx));
        redraw(window, cx);
    }
    assert_eq!(fs::read(file).unwrap(), original);
    let before_size = fs::read(file).unwrap();
    editor.update(cx, |this, cx| {
        this.start_size(window, cx);
        this.value
            .update(cx, |input, cx| input.set("250,120".into(), cx));
    });
    redraw(window, cx);
    assert!(matches!(&editor.read(cx).layout_frame,Some((key,Ok(_))) if key=="250,120"));
    assert_eq!(fs::read(file).unwrap(), before_size);
    editor.update(cx, |this, cx| this.apply(cx));
    redraw(window, cx);
    assert_eq!(editor.read(cx).preview.stage.image, [250., 120.]);
    editor.update(cx, |this, cx| this.history(false, cx));
    redraw(window, cx);
    assert_eq!(fs::read(file).unwrap(), before_size);
    // Switch the isolated fixture to a list only after the earlier editor round trips.
    let list_xml = r#"<component size="200,100"><displayList><list id="items" xy="0,0" size="180,90"><item title="One"/><item title="Two"/></list></displayList></component>"#;
    fs::write(file, list_xml).unwrap();
    editor.update(cx, |this, cx| {
        let entry = this.ws.doc().unwrap().entry;
        this.ws.close();
        this.ws.open(entry).unwrap();
        this.ws.pick_item(1).unwrap();
        this.switch_inspector(Inspect::Items, cx);
    });
    redraw(window, cx);
    assert_eq!(editor.read(cx).inspect_page(), Inspect::Items);
    assert_eq!(fs::read_to_string(file).unwrap(), list_xml);
    editor.update(cx, |this, cx| this.list_action("标题", window, cx));
    redraw(window, cx);
    editor.update(cx, |this, cx| {
        this.value
            .update(cx, |field, cx| field.set("第二项".into(), cx));
        this.switch_browser(Browser::Motions, cx);
        this.switch_inspector(Inspect::Design, cx);
        assert!(this.editing.is_some());
        assert_eq!(this.docks.browser, Browser::Layers);
        assert_eq!(this.inspect_page(), Inspect::Items);
        this.apply(cx);
    });
    redraw(window, cx);
    assert_eq!(
        editor.read(cx).ws.doc().unwrap().list_items()[1].attrs["title"],
        "第二项"
    );
    editor.update(cx, |this, cx| this.history(false, cx));
    redraw(window, cx);
    assert_eq!(fs::read_to_string(file).unwrap(), list_xml);
    let motion_xml = r#"<component size="200,100"><displayList><graph id="g" xy="20,0" size="10,10" type="rect"/></displayList><transition name="reveal" frameRate="30"><item type="XY" time="0" target="g" tween="true" ease="Linear" duration="30" startValue="-,0" endValue="-,60"/><item type="Visible" time="30" target="g" value="false"/></transition><transition name="fade"><item type="Alpha" time="0" target="g" value="0.25"/><item type="Rotation" time="0" target="g" tween="true" duration="24" ease="Linear" startValue="0" endValue="360" repeat="-1"/></transition></component>"#;
    fs::write(file, motion_xml).unwrap();
    editor.update(cx, |this, cx| {
        let entry = this.ws.doc().unwrap().entry;
        this.ws.close();
        this.ws.open(entry).unwrap();
        this.open_motion(0, cx);
    });
    redraw(window, cx);
    editor.update(cx, |this, cx| {
        let player = this.motion.as_mut().unwrap();
        let now = std::time::Instant::now();
        player.toggle(now);
        player.advance(now + std::time::Duration::from_millis(500));
        assert_eq!(player.frame, 15.);
        player.toggle(now + std::time::Duration::from_millis(500));
        assert!(player.started.is_none());
        let b = player.bounds.get();
        assert!(b.size.width > px(0.));
        player.scrub(b.origin.x + b.size.width * 0.25);
        assert_eq!(player.frame, 8.);
        player.seek_fraction(1.);
        assert_eq!(player.frame, 30.);
        cx.notify();
    });
    redraw(window, cx);
    editor.update(cx, |this, cx| {
        assert!(this.motion_image.is_some());
        this.open_motion(1, cx);
        let player = this.motion.as_mut().unwrap();
        assert_eq!(player.clip.name, "fade");
        assert!(player.clip.looping);
        let now = std::time::Instant::now();
        player.toggle(now);
        player.advance(now + std::time::Duration::from_millis(2250));
        assert_eq!(player.frame, 54.);
        assert!(player.started.is_some());
        player.toggle(now + std::time::Duration::from_millis(2250));
        assert!(player.started.is_none());
        player.toggle(now);
        player.advance(now + std::time::Duration::from_millis(250));
        assert_eq!(player.frame, 60.);
        player.seek_fraction(0.5);
        assert_eq!(player.frame, 12.);
        assert!(player.started.is_none());
    });
    redraw(window, cx);
    editor.update(cx, |this, cx| {
        this.motion = None;
        cx.notify();
    });
    redraw(window, cx);
    assert!(editor.read(cx).motion_image.is_none());
    assert!(editor.read(cx).ws.doc().unwrap().undo.is_empty());
    assert_eq!(fs::read_to_string(file).unwrap(), motion_xml);
    editor.update(cx, |this, cx| {
        this.open_motion(0, cx);
        this.ws.select_only(0);
        this.motion_form("add", 0, "Rotation", window, cx);
    });
    redraw(window, cx);
    assert_eq!(fs::read_to_string(file).unwrap(), motion_xml);
    editor.update(cx, |this, cx| this.finish_motion_form(true, cx));
    redraw(window, cx);
    assert!(fs::read_to_string(file)
        .unwrap()
        .contains("endValue=\"360\""));
    assert_eq!(editor.read(cx).ws.doc().unwrap().undo.len(), 1);
    editor.update(cx, |this, cx| {
        this.motion_form("update", 2, "", window, cx);
    });
    redraw(window, cx);
    editor.update(cx, |this, cx| this.finish_motion_form(false, cx));
    redraw(window, cx);
    editor.update(cx, |this, cx| {
        this.motion = None;
        this.history(false, cx);
    });
    redraw(window, cx);
    assert_eq!(fs::read_to_string(file).unwrap(), motion_xml);
    // Validate dragging in a letterboxed preview, then restore the placeholder fixture.
    let arc = motion_xml.replace("-,0", "20,0").replace("-,60", "120,60");
    fs::write(file, &arc).unwrap();
    editor.update(cx, |this, cx| {
        let entry = this.ws.doc().unwrap().entry;
        this.ws.close();
        this.ws.open(entry).unwrap();
        this.open_motion(0, cx);
        this.motion.as_mut().unwrap().verify_playback();
        this.motion_form("bezier", 0, "", window, cx);
    });
    redraw(window, cx);
    editor.update(cx, |this, cx| {
        this.probe_curve_drag(cx);
    });
    redraw(window, cx);
    editor.update(cx, |this, cx| {
        assert_eq!(fs::read_to_string(file).unwrap(), arc);
        this.finish_motion_form(true, cx);
        assert!(this.motion_form.is_none());
        assert_eq!(
            fs::read_to_string(file)
                .unwrap()
                .matches("type=\"XY\"")
                .count(),
            30
        );
        this.motion = None;
        this.history(false, cx);
        assert_eq!(fs::read_to_string(file).unwrap(), arc);
        this.open_motion(0, cx);
        this.probe_group_drag(cx);
        this.motion = None;
        this.history(false, cx);
        assert_eq!(fs::read_to_string(file).unwrap(), arc);
    });
    editor.update(cx, |this, cx| {
        this.open_motion(0, cx);
        if let Some(skin) = &this.skin {
            for kind in ["text", "image", "component", "list", "tree"] {
                assert!(skin.has_object_fields(kind), "{kind}");
                assert!(skin
                    .object_fields(kind, &Default::default(), false, cx)
                    .is_some());
            }
        }
        this.motion_form("path", 0, "", window, cx);
    });
    redraw(window, cx);
    editor.update(cx, |this, cx| this.probe_curve_drag(cx));
    redraw(window, cx);
    editor.update(cx, |this, cx| {
        this.finish_motion_form(true, cx);
        let saved = fs::read_to_string(file).unwrap();
        assert!(saved.contains("path=\"2,0,0,10,70,100,60,0"), "{saved}");
        this.motion_form("path", 0, "", window, cx);
        for action in ["插入节点", "尖角节点", "平滑节点", "二次", "下一段", "直线"]
        {
            this.path_action(action, cx);
        }
        this.finish_motion_form(true, cx);
        let multi = fs::read_to_string(file).unwrap();
        assert!(multi.contains("path=\"1,0,0,"), "{multi}");
        this.motion = None;
        this.history(false, cx);
        assert_eq!(fs::read_to_string(file).unwrap(), saved);
        this.open_motion(0, cx);
        this.motion_form("path", 0, "", window, cx);
        this.probe_spline_join(cx);
        this.finish_motion_form(true, cx);
        let spline = fs::read_to_string(file).unwrap();
        assert!(
            spline.contains("path=\"0,0,0,") && spline.contains(",0,40.5,31.25,"),
            "{spline}"
        );
        this.motion = None;
        this.history(false, cx);
        assert_eq!(fs::read_to_string(file).unwrap(), saved);
        assert_eq!(saved.matches("type=\"XY\"").count(), 1);
        this.motion = None;
        this.history(false, cx);
        assert_eq!(fs::read_to_string(file).unwrap(), arc);
    });
    fs::write(file, motion_xml).unwrap();
    editor.update(cx, |this, _| {
        let entry = this.ws.doc().unwrap().entry;
        this.ws.close();
        this.ws.open(entry).unwrap();
    });
    // The XY track keeps its original X coordinate. Open the path editor
    // and verify that an unsupported axis placeholder never damages the source.
    editor.update(cx, |this, cx| {
        this.open_motion(0, cx);
        this.motion_form("bezier", 0, "", window, cx);
    });
    redraw(window, cx);
    editor.update(cx, |this, cx| {
        this.finish_motion_form(true, cx);
        assert!(this.motion_form.is_some(), "无效控制点必须保留表单");
        assert!(this.ws.doc().unwrap().undo.is_empty());
        this.finish_motion_form(false, cx);
    });
    redraw(window, cx);
    assert_eq!(fs::read_to_string(file).unwrap(), motion_xml);
    // One drag is a single undo step. The display order of lanes is not the XML index.
    editor.update(cx, |this, cx| this.open_motion(0, cx));
    redraw(window, cx);
    editor.update(cx, |this, cx| {
        let before = this.ws.doc().unwrap().undo.len();
        this.track_begin(0, false, 100., cx);
        this.track_drag(121., cx);
        assert_eq!(fs::read_to_string(file).unwrap(), motion_xml);
        assert_eq!(this.ws.doc().unwrap().undo.len(), before);
        this.track_finish(true, cx);
        assert_eq!(this.ws.doc().unwrap().undo.len(), before + 1);
        assert!(fs::read_to_string(file).unwrap().contains("time=\"3\""));
        this.track_begin(0, true, 100., cx);
        this.track_drag(116., cx);
        this.track_finish(false, cx);
        assert_eq!(this.ws.doc().unwrap().undo.len(), before + 1);
        this.track_begin(0, true, 100., cx);
        this.track_drag(116., cx);
        this.track_finish(true, cx);
        assert!(fs::read_to_string(file)
            .unwrap()
            .contains("duration=\"32\""));
        this.motion = None;
        this.history(false, cx);
        this.history(false, cx);
    });
    redraw(window, cx);
    assert_eq!(fs::read_to_string(file).unwrap(), motion_xml);
    // A file changed between preview and mouse-up must win over the pending drag.
    editor.update(cx, |this, cx| {
        this.open_motion(0, cx);
        let before = this.ws.doc().unwrap().undo.len();
        this.track_begin(0, true, 100., cx);
        this.track_drag(116., cx);
        assert_eq!(this.motion.as_ref().unwrap().clip.duration, 32.);
        let changed = motion_xml.replace("20,0", "21,0");
        fs::write(file, &changed).unwrap();
        this.track_finish(true, cx);
        assert_eq!(this.motion.as_ref().unwrap().clip.duration, 30.);
        assert_eq!(this.ws.doc().unwrap().undo.len(), before);
        assert_eq!(fs::read_to_string(file).unwrap(), changed);
    });
    let record_xml = r#"<component size="200,100"><displayList><graph id="g" xy="20,10" size="30,20" type="rect"/></displayList><transition name="walk" fps="24"/></component>"#;
    fs::write(file, record_xml).unwrap();
    editor.update(cx, |this, cx| {
        this.motion = None;
        let entry = this.ws.doc().unwrap().entry;
        this.ws.close();
        this.ws.open(entry).unwrap();
        this.open_motion(0, cx);
        this.arm_record("XY", cx);
        this.motion.as_mut().unwrap().frame = 12.;
    });
    redraw(window, cx);
    editor.update(cx, |this, cx| {
        this.record_start([25., 15.], cx);
        this.record_move([65., 25.], cx);
        assert_eq!(fs::read_to_string(file).unwrap(), record_xml);
        this.record_end(true, cx);
        assert_eq!(this.ws.doc().unwrap().undo.len(), 1, "{}", this.status);
        let first = fs::read_to_string(file).unwrap();
        assert!(first.contains("startValue=\"20,10\""));
        assert!(first.contains("endValue=\"60,20\""));
        this.record_start([65., 25.], cx);
        this.record_move([75., 25.], cx);
        this.record_end(true, cx);
        let adjusted = fs::read_to_string(file).unwrap();
        assert_eq!(adjusted.matches("<item ").count(), 1);
        assert!(adjusted.contains("endValue=\"70,20\""));
        this.arm_record("Size", cx);
        this.record_start([75., 25.], cx);
        this.record_move([85., 30.], cx);
        this.record_end(false, cx);
        assert_eq!(fs::read_to_string(file).unwrap(), adjusted);
        this.record_start([75., 25.], cx);
        this.record_move([85., 30.], cx);
        this.record_end(true, cx);
        assert!(fs::read_to_string(file)
            .unwrap()
            .contains("endValue=\"40,25\""));
        this.arm_record("Alpha", cx);
        this.record_start([75., 25.], cx);
        this.record_move([75., 75.], cx);
        this.record_end(true, cx);
        let saved = fs::read_to_string(file).unwrap();
        assert!(saved.contains("endValue=\"0.5\""));
        assert!(saved.contains("xy=\"20,10\" size=\"30,20\""));
        this.motion = None;
        for _ in 0..4 {
            this.history(false, cx);
        }
        assert_eq!(fs::read_to_string(file).unwrap(), record_xml);
    });
    redraw(window, cx);
    editor.update(cx, |this, cx| {
        this.open_motion(0, cx);
        this.arm_record("XY", cx);
        this.motion.as_mut().unwrap().seek_fraction(0.25);
        assert_eq!(this.motion.as_ref().unwrap().frame, 12.);
    });
    redraw(window, cx);
    editor.update(cx, |this, cx| {
        this.record_start([25., 15.], cx);
        this.record_move([35., 25.], cx);
        let changed = record_xml.replace("20,10", "21,10");
        fs::write(file, &changed).unwrap();
        this.record_end(true, cx);
        assert_eq!(fs::read_to_string(file).unwrap(), changed);
        assert_eq!(this.motion.as_ref().unwrap().clip.duration, 0.);
        assert!(this.ws.doc().unwrap().undo.is_empty());
    });
    let split_xml = r#"<component size="200,100"><displayList><graph id="g" xy="20,10" size="30,20" type="rect"/></displayList><transition name="walk"><item type="XY" target="g" time="2" duration="12" ease="Linear" tween="true" startValue="20,10" endValue="80,10" label="begin" label2="finish"/><item type="Visible" target="g" time="14" value="true"/></transition></component>"#;
    fs::write(file, split_xml).unwrap();
    editor.update(cx, |this, cx| {
        this.motion = None;
        let entry = this.ws.doc().unwrap().entry;
        this.ws.close();
        this.ws.open(entry).unwrap();
        this.open_motion(0, cx);
        this.arm_record("XY", cx);
        this.motion.as_mut().unwrap().frame = 8.;
    });
    redraw(window, cx);
    editor.update(cx, |this, cx| {
        this.record_start([55., 15.], cx);
        this.record_move([55., 35.], cx);
        assert_eq!(fs::read_to_string(file).unwrap(), split_xml);
        this.record_end(true, cx);
        assert_eq!(this.ws.doc().unwrap().undo.len(), 1, "{}", this.status);
        let split = fs::read_to_string(file).unwrap();
        assert_eq!(split.matches("duration=\"6\"").count(), 2);
        assert_eq!(split.matches("begin").count(), 1);
        assert_eq!(split.matches("finish").count(), 1);
        let base = this.ws.doc().unwrap().motion_snapshot(&this.ws).unwrap();
        let clip = fgui_render::Transition::read(&base).remove(0);
        for (f, xy) in [
            (2., "20,10"),
            (5., "35,20"),
            (8., "50,30"),
            (11., "65,20"),
            (14., "80,10"),
        ] {
            assert_eq!(clip.sample(&base, f).display_elements()[0].attrs["xy"], xy);
        }
        this.record_start([55., 35.], cx);
        this.record_move([65., 35.], cx);
        this.record_end(true, cx);
        assert_eq!(
            fs::read_to_string(file).unwrap().matches("60,30").count(),
            2
        );
        this.arm_record("Scale", cx);
        this.record_start([65., 35.], cx);
        this.record_move([115., 60.], cx);
        this.record_end(true, cx);
        assert!(
            fs::read_to_string(file)
                .unwrap()
                .contains("endValue=\"1.5,1.25\""),
            "{}",
            this.status
        );
        this.arm_record("Rotation", cx);
        this.record_start([65., 35.], cx);
        this.record_move([155., 35.], cx);
        this.record_end(true, cx);
        assert!(
            fs::read_to_string(file)
                .unwrap()
                .contains("endValue=\"90\""),
            "{}",
            this.status
        );
        this.motion = None;
        for _ in 0..4 {
            this.history(false, cx);
        }
        assert_eq!(fs::read_to_string(file).unwrap(), split_xml);
        this.history(true, cx);
        assert_eq!(fs::read_to_string(file).unwrap(), split);
    });
    redraw(window, cx);
    let nested = r#"<component size="200,100"><displayList><component id="inst" src="z1" xy="0,0"/></displayList><transition name="parent" fps="24"/></component>"#;
    fs::write(file, nested).unwrap();
    editor.update(cx, |this, cx| {
        this.motion = None;
        let entry = this.ws.doc().unwrap().entry;
        this.ws.close();
        this.ws.open(entry).unwrap();
        this.open_motion(0, cx);
        this.motion.as_mut().unwrap().frame = 6.;
        this.motion_form("add", 0, "Transition", window, cx);
    });
    redraw(window, cx);
    editor.update(cx, |this, cx| {
        assert_eq!(
            this.motion.as_ref().unwrap().clip.duration,
            30.,
            "{}",
            this.status
        );
        assert_eq!(fs::read_to_string(file).unwrap(), nested);
        this.finish_motion_form(true, cx);
        assert!(fs::read_to_string(file)
            .unwrap()
            .contains("value=\"pulse,1\""));
        this.motion.as_mut().unwrap().frame = 18.;
        this.motion_form("add", 0, "Transition", window, cx);
        this.motion_repeat("0", cx);
    });
    redraw(window, cx);
    editor.update(cx, |this, cx| {
        assert_eq!(this.motion.as_ref().unwrap().clip.duration, 18.);
        this.finish_motion_form(true, cx);
        let saved = fs::read_to_string(file).unwrap();
        assert!(saved.contains("value=\"pulse,0\""));
        this.track_begin(1, false, 100., cx);
        this.track_drag(116., cx);
        assert_eq!(fs::read_to_string(file).unwrap(), saved);
        assert_eq!(this.motion.as_ref().unwrap().clip.duration, 20.);
        this.track_finish(true, cx);
        let moved = fs::read_to_string(file).unwrap();
        assert!(moved.contains("time=\"20\""));
        this.track_begin(1, false, 200., cx);
        this.track_drag(48., cx);
        this.track_finish(true, cx);
        assert_eq!(fs::read_to_string(file).unwrap(), moved);
        assert_eq!(this.ws.doc().unwrap().undo.len(), 3);
        let mut op = this.ws.motion_op("update", "parent", 0, "").unwrap();
        for raw in ["pulse,-2", "missing,1", "pulse,0"] {
            op.attrs = Some(std::collections::BTreeMap::from([(
                "value".into(),
                raw.into(),
            )]));
            assert!(this.ws.save_motion(op.clone()).is_err());
        }
        let remove = this.ws.motion_op("remove", "parent", 0, "删除").unwrap();
        assert!(this.ws.save_motion(remove).is_err());
        assert_eq!(fs::read_to_string(file).unwrap(), moved);
        assert_eq!(this.ws.doc().unwrap().undo.len(), 3);
        this.motion_form("update", 0, "", window, cx);
        this.motion_repeat("-1", cx);
        this.finish_motion_form(true, cx);
        assert!(fs::read_to_string(file).unwrap().contains("pulse,-1"));
        this.motion = None;
        for _ in 0..4 {
            this.history(false, cx);
        }
        assert_eq!(fs::read_to_string(file).unwrap(), nested);
        this.history(true, cx);
        assert!(fs::read_to_string(file).unwrap().contains("pulse,1"));
    });
    let sound_xml = r#"<component size="200,100"><displayList/><transition name="soundtrack" fps="24"/></component>"#;
    fs::write(file, sound_xml).unwrap();
    editor.update(cx, |this, cx| {
        this.motion = None;
        let entry = this.ws.doc().unwrap().entry;
        this.ws.close();
        this.ws.open(entry).unwrap();
        this.open_motion(0, cx);
        this.motion.as_mut().unwrap().frame = 6.;
        this.motion_form("add", 0, "Sound", window, cx);
    });
    redraw(window, cx);
    editor.update(cx, |this, cx| {
        let clip = &this.motion.as_ref().unwrap().clip;
        assert_eq!(clip.duration, 6., "{}", this.status);
        assert_eq!(clip.skipped, 0);
        assert_eq!(fs::read_to_string(file).unwrap(), sound_xml);
        this.finish_motion_form(true, cx);
        let first = fs::read_to_string(file).unwrap();
        assert!(first.contains("ui://abcdefghs1,100"), "{first}");
        this.track_begin(0, false, 100., cx);
        this.track_drag(124., cx);
        assert_eq!(fs::read_to_string(file).unwrap(), first);
        this.track_finish(true, cx);
        assert!(fs::read_to_string(file).unwrap().contains("time=\"9\""));
        let mut op = this.ws.motion_op("update", "soundtrack", 0, "").unwrap();
        for bad in [
            "ui://abcdefghs1,101",
            "ui://abcdefghs1,NaN",
            "ui://abcdefghi1,60",
            "file:///bad,80",
        ] {
            op.attrs = Some(std::collections::BTreeMap::from([(
                "value".into(),
                bad.into(),
            )]));
            assert!(this.ws.save_motion(op.clone()).is_err(), "{bad}");
        }
        op.attrs = Some(std::collections::BTreeMap::from([(
            "value".into(),
            "ui://abcdefghs1,35".into(),
        )]));
        this.ws.save_motion(op).unwrap();
        assert!(fs::read_to_string(file).unwrap().contains("s1,35"));
        this.motion = None;
        for _ in 0..3 {
            this.history(false, cx);
        }
        assert_eq!(fs::read_to_string(file).unwrap(), sound_xml);
        this.history(true, cx);
        assert_eq!(fs::read_to_string(file).unwrap(), first);
    });
    #[cfg(windows)]
    editor.update(cx, |this, cx| {
        let idx = this.ws.entries.iter().position(|e| e.id == "s1").unwrap();
        assert_eq!(this.resource_kind(idx), "sound");
        let before = fs::read(file).unwrap();
        let count = this.ws.doc().unwrap().undo.len();
        this.audition_sound(idx, cx);
        assert_eq!(this.listening, Some(idx), "{}", this.status);
        this.audition_sound(idx, cx);
        assert_eq!(this.listening, None);
        assert_eq!(fs::read(file).unwrap(), before);
        assert_eq!(this.ws.doc().unwrap().undo.len(), count);
    });
    editor.update(cx, |this, cx| {
        let idx = this.ws.entries.iter().position(|e| e.id == "m1").unwrap();
        assert_eq!(this.resource_kind(idx), "movieclip");
        this.open_movie(idx, cx);
    });
    redraw(window, cx);
    key(window, cx, "right");
    editor.update(cx, |this, cx| {
        assert!(this.motion_image.is_some());
        assert_eq!(
            this.movie
                .as_ref()
                .unwrap()
                .index(std::time::Instant::now()),
            1
        );
        this.movie.as_mut().unwrap().seek(0);
        this.begin_sheet(image::RgbaImage::new(4, 2), cx);
    });
    redraw(window, cx);
    editor.update(cx, |this, cx| {
        assert!(this.motion_image.is_some());
        this.cancel_sheet(cx);
    });
    redraw(window, cx);
    editor.update(cx, |this, cx| {
        let p = this.movie.as_mut().unwrap();
        assert_eq!(p.index(std::time::Instant::now()), 0);
        let now = std::time::Instant::now();
        let ms = |v| now + std::time::Duration::from_millis(v);
        p.toggle(now);
        p.cycle_rate(ms(40));
        assert_eq!(p.index(ms(69)), 0);
        assert_eq!(p.index(ms(70)), 1);
        p.pause(ms(70));
        for _ in 0..3 {
            p.cycle_rate(ms(70));
        }
        p.seek(0);
        p.select_frame(1, false, true);
        assert_eq!(p.selected_count(), 2);
        p.playback_mode("range");
        p.playback_mode("reverse");
        p.playback_mode("once");
        p.toggle(now);
        assert_eq!(p.advance(ms(99)), 1);
        assert_eq!(p.advance(ms(200)), 0);
        p.toggle(ms(250));
        assert_eq!(p.index(ms(251)), 1);
        p.pause(ms(251));
        p.playback_mode("once");
        p.playback_mode("reverse");
        p.playback_mode("range");
        p.seek(0);
        p.select_frame(1, false, true);
        p.select_frame(0, true, false);
        assert_eq!(p.selected_count(), 1);
        p.drop_frames(1, 0);
        assert_eq!(p.index(now), 0);
        p.drop_frames(0, 1);
        p.seek(0);
        p.step(1, now);
        assert_eq!(p.index(now), 1);
        p.toggle(now);
        p.seek(0);
        assert_eq!(p.index(now + std::time::Duration::from_millis(150)), 0);
        p.seek(1);
        p.toggle(now);
        p.pause(now + std::time::Duration::from_millis(110));
        assert_eq!(p.index(now + std::time::Duration::from_millis(250)), 0);
        p.step(-1, now);
        assert_eq!(p.index(now), 1);
        assert!(p.begin_export());
        p.seek(0);
        assert_eq!(p.index(now), 1);
        p.finish_export(Ok(None));
        p.seek(0);
        assert_eq!(p.index(now), 0);
        p.seek(0);
        p.toggle_offset();
        let bounds = Bounds::new(point(px(0.), px(0.)), size(px(180.), px(70.)));
        p.start_offset(point(px(90.), px(30.)), bounds);
        p.move_offset(point(px(101.), px(50.)));
        p.end_offset(point(px(111.), px(40.)));
        assert_eq!(p.frame_xy(), (2, 1));
        cx.notify();
    });
    redraw(window, cx);
    key(window, cx, "left");
    editor.update(cx, |this, cx| {
        let p = this.movie.as_mut().unwrap();
        assert_eq!(p.frame_xy(), (1, 1));
        p.toggle_offset();
        p.select_frame(1, false, true);
        p.layout_fields(cx);
    });
    redraw(window, cx);
    key(window, cx, "left");
    editor.update(cx, |this, cx| {
        let p = this.movie.as_mut().unwrap();
        assert_eq!(p.index(std::time::Instant::now()), 1);
        p.shift_frames(cx);
        assert_eq!(p.selected_count(), 2);
        p.trim_fields(cx);
    });
    redraw(window, cx);
    key(window, cx, "left");
    editor.update(cx, |this, cx| {
        let p = this.movie.as_mut().unwrap();
        assert_eq!(p.index(std::time::Instant::now()), 1);
        p.trim_apply(false, cx);
        assert_eq!(p.selected_count(), 2);
        p.cancel_trim();
        p.seek(1);
        this.movie_settings(window, cx);
    });
    redraw(window, cx);
    key(window, cx, "left");
    editor.update(cx, |this, cx| {
        let p = this.movie.as_mut().unwrap();
        assert_eq!(p.index(std::time::Instant::now()), 1);
        p.toggle_smoothing();
        p.set_atlas("effects", cx);
        let before = this.ws.project.read_movieclip("Basic", "m1").unwrap().hash;
        this.save_movie_settings(cx);
        let s = this.ws.project.movie_settings("Basic", "m1").unwrap();
        assert!(!s.smoothing);
        assert_eq!(s.atlas, "effects");
        assert_eq!(
            this.ws.project.read_movieclip("Basic", "m1").unwrap().hash,
            before
        );
        this.movie_fields(window, cx);
    });
    redraw(window, cx);
    key(window, cx, "left");
    editor.update(cx, |this, cx| {
        assert_eq!(
            this.movie
                .as_ref()
                .unwrap()
                .index(std::time::Instant::now()),
            1
        );
        let read_delay = |this: &Editor| {
            this.ws
                .project
                .read_movieclip("Basic", "m1")
                .unwrap()
                .state
                .frames[1]
                .delay
        };
        this.movie.as_mut().unwrap().seek(0);
        this.movie.as_mut().unwrap().edit_delay("3", cx);
        assert_eq!(read_delay(this), 0);
        this.save_movie(cx);
        assert_eq!(read_delay(this), 3);
        this.close_movie(cx);
        assert!(this.movie.is_none());
        let idx = this.ws.entries.iter().position(|e| e.id == "m1").unwrap();
        this.open_movie(idx, cx);
        this.movie_fields(window, cx);
        this.movie.as_mut().unwrap().edit_delay("7", cx);
        this.close_movie(cx);
        assert!(this.movie.is_some());
    });
    redraw(window, cx);
    editor.update(cx, |this, cx| {
        this.movie = None;
        cx.notify();
    });
    redraw(window, cx);
    assert!(editor.read(cx).motion_image.is_none());
    let interactive = r#"<component size="120,60"><controller name="tab" pages="0,off,1,on"><action type="play_transition" toPage="1" transitionName="flash"/></controller><displayList><component id="opt" src="rt" xy="10,10"><Button controller="tab" page="1"/></component><graph id="dot" type="rect" xy="70,10" size="5,5"><gearDisplay controller="tab" pages="1"/></graph></displayList><transition name="flash" fps="24"><item type="XY" time="0" target="dot" tween="true" duration="12" startValue="70,10" endValue="90,10" ease="Linear"/></transition></component>"#;
    fs::write(file, interactive).unwrap();
    editor.update(cx, |this, cx| {
        this.motion = None;
        let entry = this.ws.doc().unwrap().entry;
        this.ws.close();
        this.ws.open(entry).unwrap();
        this.ws.switch_page("tab", "1").unwrap();
        this.ws
            .change_controller(
                "tab",
                crate::workspace::ControlEdit::Play("flash,2,0,true".into()),
            )
            .unwrap();
        let snapshot = this.ws.doc().unwrap().motion_snapshot(&this.ws).unwrap();
        assert!(snapshot
            .doc
            .root
            .elems()
            .filter(|e| e.name == "controller")
            .flat_map(|e| e.elems())
            .any(|a| a.attr("playTimes") == Some("2") && a.attr("stopOnExit") == Some("true")));
        this.ws.history(false).unwrap();
        assert_eq!(fs::read_to_string(file).unwrap(), interactive);
        this.ws.switch_page("tab", "0").unwrap();
        this.open_runtime(cx);
    });
    redraw(window, cx);
    editor.update(cx, |this, cx| {
        let run = this.runtime.as_mut().unwrap();
        run.verify_movie_pause();
        assert_eq!(run.pages["tab"], "0");
        run.pointer(Some([15., 15.]), "move");
        assert_eq!(run.state(0), "over");
        assert_eq!(
            run.paint(&this.ws).unwrap().pixels[(15, 15)].0,
            [0, 0, 255, 255],
            "over"
        );
        run.pointer(Some([15., 15.]), "down");
        assert_eq!(run.state(0), "down");
        assert_eq!(
            run.paint(&this.ws).unwrap().pixels[(15, 15)].0,
            [0, 255, 0, 255],
            "down"
        );
        run.pointer(None, "up");
        assert_eq!(run.pages["tab"], "0");
        run.pointer(Some([15., 15.]), "down");
        run.pointer(Some([15., 15.]), "up");
        assert_eq!(run.pages["tab"], "1");
        assert_eq!(run.state(0), "selectedOver");
        assert_eq!(
            run.paint(&this.ws).unwrap().pixels[(15, 15)].0,
            [255, 255, 255, 255],
            "selectedOver"
        );
        assert_eq!(run.motion_names(), ["flash"]);
        assert_eq!(this.ws.doc().unwrap().pages["tab"], "0");
        cx.notify();
    });
    redraw(window, cx);
    editor.update(cx, |this, cx| {
        let run = this.runtime.as_mut().unwrap();
        assert!(run.hits.rect(1).is_some());
        run.pointer(None, "move");
        assert_eq!(run.state(0), "down");
        this.exit_runtime(cx);
        assert!(this.runtime.is_none());
        assert!(this.ws.doc().unwrap().undo.is_empty());
        assert_eq!(this.ws.doc().unwrap().pages["tab"], "0");
        assert_eq!(fs::read_to_string(file).unwrap(), interactive);
    });
    redraw(window, cx);
    // Clicking a child must never select its row or another copy of the same template.
    let inline = r#"<component size="120,90"><displayList><list id="items" xy="5,5" size="90,80" layout="singleColumn" overflow="scroll" defaultItem="ui://abcdefghpanel"><item/><item/><item/><item/></list></displayList></component>"#;
    fs::write(file, inline).unwrap();
    editor.update(cx, |this, cx| {
        let entry = this.ws.doc().unwrap().entry;
        this.ws.close();
        this.ws.open(entry).unwrap();
        this.open_runtime(cx);
    });
    redraw(window, cx);
    editor.update(cx, |this, cx| {
        let run = this.runtime.as_mut().unwrap();
        run.pointer(Some([25., 15.]), "down");
        run.pointer(Some([25., 55.]), "up");
        run.paint(&this.ws).unwrap();
        assert_eq!(run.voice_count(), 0);
        run.pointer(Some([25., 55.]), "down");
        let frame = run.paint(&this.ws).unwrap();
        assert_eq!(
            frame.pixels[(25, 55)].0,
            [0, 255, 0, 255],
            "row button press"
        );
        run.pointer(Some([25., 55.]), "up");
        let frame = run.paint(&this.ws).unwrap();
        assert_eq!(
            frame.pixels[(65, 55)].0,
            [255, 255, 0, 255],
            "only clicked row changes its local page"
        );
        assert_eq!(frame.pixels[(65, 15)].0, [32, 32, 32, 255]);
        #[cfg(windows)]
        assert_eq!(
            run.voice_count(),
            2,
            "one click plus one local transition sound"
        );
        run.pointer(Some([25., 15.]), "down");
        run.scroll([25., 15.], 40.);
        let moved = run.paint(&this.ws).unwrap();
        assert_eq!(
            moved.pixels[(65, 15)].0,
            [255, 255, 0, 255],
            "selection follows original item"
        );
        assert_eq!(moved.pixels[(65, 55)].0, [32, 32, 32, 255]);
        run.pointer(Some([25., 15.]), "up");
        run.paint(&this.ws).unwrap();
        #[cfg(windows)]
        assert_eq!(run.voice_count(), 2, "scroll cancels press");
        run.scroll([25., 15.], -40.);
        let original = run.paint(&this.ws).unwrap();
        assert_eq!(original.pixels[(65, 15)].0, [32, 32, 32, 255]);
        assert_eq!(original.pixels[(65, 55)].0, [255, 255, 0, 255]);
        assert_eq!(
            original.pixels[(9, 50)].0,
            [32, 32, 32, 255],
            "button leaves row selection alone"
        );
        run.pointer(Some([9., 50.]), "down");
        run.pointer(Some([9., 50.]), "up");
        let selected = run.paint(&this.ws).unwrap();
        assert_eq!(
            selected.pixels[(9, 50)].0,
            [255, 0, 255, 255],
            "row background still selects"
        );
        assert_eq!(
            selected.pixels[(65, 55)].0,
            [255, 255, 0, 255],
            "row selection preserves child controller"
        );
        this.exit_runtime(cx);
        assert!(this.ws.doc().unwrap().undo.is_empty());
        assert_eq!(fs::read_to_string(file).unwrap(), inline);
    });
    redraw(window, cx);
    let panels = r#"<component size="165,60"><displayList><component id="left" src="panel" xy="5,10"/><component id="right" src="panel" xy="85,10"/></displayList></component>"#;
    fs::write(file, panels).unwrap();
    editor.update(cx, |this, cx| {
        let entry = this.ws.doc().unwrap().entry;
        this.ws.close();
        this.ws.open(entry).unwrap();
        this.open_runtime(cx);
    });
    redraw(window, cx);
    editor.update(cx, |this, cx| {
        let run = this.runtime.as_mut().unwrap();
        let left = Some([20., 20.]);
        let right = Some([100., 20.]);
        run.pointer(left, "down");
        run.pointer(right, "up");
        run.pointer(None, "move");
        let initial = run.paint(&this.ws).unwrap();
        assert_eq!(initial.pixels[(20, 20)].0, [255, 0, 0, 255]);
        run.pointer(left, "down");
        run.pointer(left, "up");
        run.pointer(None, "move");
        let frame = run.paint(&this.ws).unwrap();
        assert_eq!(
            frame.pixels[(20, 20)].0,
            [0, 255, 0, 255],
            "left button selected"
        );
        assert_eq!(
            frame.pixels[(100, 20)].0,
            [255, 0, 0, 255],
            "right remains up"
        );
        assert_eq!(
            frame.pixels[(62, 18)].0,
            [255, 255, 0, 255],
            "local Gear visible"
        );
        assert_eq!(frame.pixels[(142, 18)].0, [32, 32, 32, 255]);
        run.pointer(right, "down");
        run.pointer(right, "up");
        run.pointer(None, "move");
        let both = run.paint(&this.ws).unwrap();
        for x in [20, 100] {
            assert_eq!(both.pixels[(x, 20)].0, [0, 255, 0, 255]);
        }
        this.open_runtime(cx);
        let reset = this.runtime.as_mut().unwrap().paint(&this.ws).unwrap();
        assert_eq!(reset.pixels, initial.pixels);
        this.exit_runtime(cx);
        assert!(this.ws.doc().unwrap().undo.is_empty());
        assert_eq!(fs::read_to_string(file).unwrap(), panels);
    });
    redraw(window, cx);
    // Panel local (20,15) maps to (105,50) after scale (2,1) and 90 degrees clockwise.
    let transformed = r##"<component size="260,220"><displayList>
      <component id="rotated" src="panel" xy="120,10" size="75,40" scale="2,1" rotation="90"/>
      <component id="diamond" src="rt" xy="185,35" size="40,20" rotation="45"/>
      <list id="strip" xy="220,120" size="80,36" rotation="90" layout="row" scroll="horizontal" overflow="scroll" defaultItem="ui://abcdefghrt"><item/><item/><item/><item/></list>
    </displayList></component>"##;
    fs::write(file, transformed).unwrap();
    editor.update(cx, |this, cx| {
        let entry = this.ws.doc().unwrap().entry;
        this.ws.close();
        this.ws.open(entry).unwrap();
        this.open_runtime(cx);
    });
    redraw(window, cx);
    editor.update(cx, |this, cx| {
        let run = this.runtime.as_mut().unwrap();
        let frame = run.paint(&this.ws).unwrap();
        assert_eq!(
            frame.pixels[(105, 50)].0,
            [255, 0, 0, 255],
            "transformed button is drawn"
        );
        run.pointer(Some([105., 50.]), "down");
        let frame = run.paint(&this.ws).unwrap();
        assert_eq!(
            frame.pixels[(105, 50)].0,
            [0, 255, 0, 255],
            "nested rotated button press"
        );
        run.pointer(Some([105., 50.]), "up");
        let frame = run.paint(&this.ws).unwrap();
        assert_eq!(frame.pixels[(110, 130)].0, [255, 255, 0, 255]);
        run.pointer(Some([173., 37.]), "down");
        run.pointer(Some([173., 37.]), "up");
        let frame = run.paint(&this.ws).unwrap();
        assert_eq!(
            frame.pixels[(192, 56)].0,
            [255, 0, 0, 255],
            "empty corner does not click the rotated button"
        );
        run.pointer(Some([192., 56.]), "down");
        let frame = run.paint(&this.ws).unwrap();
        assert_eq!(frame.pixels[(192, 56)].0, [0, 255, 0, 255]);
        run.pointer(Some([192., 56.]), "up");
        run.pointer(Some([210., 175.]), "down");
        run.pointer(Some([210., 175.]), "up");
        run.paint(&this.ws).unwrap();
        run.pointer(Some([210., 180.]), "down");
        run.pointer(Some([210., 140.]), "move");
        run.pointer(Some([210., 140.]), "up");
        run.pointer(None, "cancel");
        let scrolled = run.paint(&this.ws).unwrap();
        assert_eq!(
            scrolled.pixels[(210, 135)].0,
            [0, 255, 0, 255],
            "drag along rotated list axis"
        );
        this.exit_runtime(cx);
        assert!(this.ws.doc().unwrap().undo.is_empty());
        assert_eq!(fs::read_to_string(file).unwrap(), transformed);
    });
    redraw(window, cx);
    // Sample the end of the rotation without sleeping or sending system input.
    let spinning = r#"<component size="180,120">
        <controller name="state" pages="a,Idle,b,Turn"><action type="play_transition" toPage="b" transitionName="turn"/></controller>
        <displayList>
            <component id="go" src="rt" xy="5,5"><Button controller="state" page="b"/></component>
            <component id="spin" src="rt" xy="80,50" size="40,20" pivot="0.5,0.5"/>
        </displayList>
        <transition name="turn" fps="24"><item type="Rotation" target="spin" time="0" tween="true" duration="24" startValue="0" endValue="90" ease="Linear"/></transition>
    </component>"#;
    fs::write(file, spinning).unwrap();
    editor.update(cx, |this, cx| {
        let entry = this.ws.doc().unwrap().entry;
        this.ws.close();
        this.ws.open(entry).unwrap();
        this.open_runtime(cx);
    });
    redraw(window, cx);
    editor.update(cx, |this, cx| {
        let run = this.runtime.as_mut().unwrap();
        let before = run.paint(&this.ws).unwrap();
        assert_eq!(before.pixels[(84, 60)].0, [255, 0, 0, 255]);
        run.pointer(Some([15., 15.]), "down");
        run.pointer(Some([15., 15.]), "up");
        let end = std::time::Instant::now() + std::time::Duration::from_secs(2);
        let turned = run.paint_content(&this.ws, end).unwrap();
        assert_eq!(turned.pixels[(84, 60)].0, [32, 32, 32, 255]);
        assert_eq!(turned.pixels[(100, 44)].0, [255, 0, 0, 255]);
        run.pointer(Some([84., 60.]), "down");
        run.pointer(Some([84., 60.]), "up");
        let miss = run.paint_content(&this.ws, end).unwrap();
        assert_eq!(
            miss.pixels[(100, 44)].0,
            [255, 0, 0, 255],
            "old location no longer clickable"
        );
        run.pointer(Some([100., 44.]), "down");
        let hit = run.paint_content(&this.ws, end).unwrap();
        assert_eq!(
            hit.pixels[(100, 44)].0,
            [0, 255, 0, 255],
            "new position accepts press"
        );
        this.exit_runtime(cx);
        assert!(this.ws.doc().unwrap().undo.is_empty());
        assert_eq!(fs::read_to_string(file).unwrap(), spinning);
    });
    redraw(window, cx);
    // The same nested panel appears twice. A page action should affect only its owning instance.
    let page_child = file.parent().unwrap().join("Z.xml");
    let old_child = fs::read(&page_child).unwrap();
    let page_panel = file.parent().unwrap().join("Panel.xml");
    let old_panel = fs::read(&page_panel).unwrap();
    fs::write(&page_child,r##"<component size="60,30" overflow="scroll" scroll="horizontal" scrollBarFlags="8" scrollBar="hidden"><displayList><graph id="red" xy="0,0" size="60,30" type="rect" lineSize="0" fillColor="#ff0000"/><graph id="green" xy="60,0" size="60,30" type="rect" lineSize="0" fillColor="#00ff00"/></displayList></component>"##).unwrap();
    fs::write(&page_panel,r##"<component size="65,50"><controller name="section" pages="a,First,b,Second"/><displayList><component id="slide" src="z1" xy="0,0" size="60,30" pageController="section"/><graph id="indicator" xy="0,35" size="30,10" type="rect" fillColor="#ffff00"><gearDisplay controller="section" pages="b"/></graph></displayList></component>"##).unwrap();
    let pages_xml = r#"<component size="140,100"><displayList><component id="left" xy="0,0" src="panel" size="65,50"/><component id="right" xy="70,0" src="panel" size="65,50"/></displayList></component>"#;
    fs::write(file, pages_xml).unwrap();
    editor.update(cx, |this, cx| {
        let entry = this.ws.doc().unwrap().entry;
        this.ws.close();
        this.ws.open(entry).unwrap();
        this.open_runtime(cx);
    });
    redraw(window, cx);
    editor.update(cx, |this, cx| {
        let run = this.runtime.as_mut().unwrap();
        let before = run.paint(&this.ws).unwrap();
        assert_eq!(before.pixels[(15, 15)].0, [255, 0, 0, 255]);
        run.select_preview_page(&[0], "section", "b");
        let switched = run.paint(&this.ws).unwrap();
        assert_eq!(
            switched.pixels[(15, 15)].0,
            [0, 255, 0, 255],
            "controller to viewport"
        );
        assert_eq!(
            switched.pixels[(85, 15)].0,
            [255, 0, 0, 255],
            "independent instance"
        );
        run.scroll([85., 15.], 18.);
        let wheel = run.paint(&this.ws).unwrap();
        assert_eq!(
            wheel.pixels[(85, 39)].0,
            [255, 255, 0, 255],
            "wheel to controller"
        );
        assert_eq!(wheel.pixels[(85, 15)].0, [0, 255, 0, 255]);
        run.pointer(Some([5., 15.]), "down");
        run.pointer(Some([53., 15.]), "move");
        run.pointer(Some([53., 15.]), "up");
        let snap = run.paint(&this.ws).unwrap();
        assert_eq!(
            snap.pixels[(55, 15)].0,
            [255, 0, 0, 255],
            "snap to first page"
        );
        assert_ne!(snap.pixels[(15, 39)].0, [255, 255, 0, 255]);
        assert_eq!(snap.pixels[(85, 39)].0, [255, 255, 0, 255]);
        this.exit_runtime(cx);
        assert!(this.ws.doc().unwrap().undo.is_empty());
        assert_eq!(fs::read_to_string(file).unwrap(), pages_xml);
    });
    fs::write(&page_child, old_child).unwrap();
    fs::write(&page_panel, old_panel).unwrap();
    let pages_list = r##"<component size="140,100"><controller name="section" pages="a,First,b,Second"/><displayList><list id="paged" xy="0,0" size="80,40" layout="pagination" overflow="scroll" scroll="horizontal" scrollBar="hidden" scrollBarFlags="8" pageController="section" defaultItem="ui://abcdefghrt"><item/><item/><item/><item/><item/></list><graph id="indicator" xy="0,50" size="30,10" type="rect" fillColor="#ffff00"><gearDisplay controller="section" pages="b"/></graph></displayList></component>"##;
    fs::write(file, pages_list).unwrap();
    editor.update(cx, |this, cx| {
        let entry = this.ws.doc().unwrap().entry;
        this.ws.close();
        this.ws.open(entry).unwrap();
        this.open_runtime(cx);
    });
    redraw(window, cx);
    editor.update(cx, |this, cx| {
        let run = this.runtime.as_mut().unwrap();
        let first = run.paint(&this.ws).unwrap();
        assert_eq!(first.pixels[(55, 30)].0, [255, 0, 0, 255]);
        run.scroll([15., 15.], 12.);
        let next = run.paint(&this.ws).unwrap();
        assert_eq!(next.pixels[(15, 54)].0, [255, 255, 0, 255]);
        assert_eq!(next.pixels[(15, 10)].0, [255, 0, 0, 255]);
        assert_ne!(next.pixels[(55, 30)].0, [255, 0, 0, 255]);
        run.select_preview_page(&[], "section", "a");
        let reset = run.paint(&this.ws).unwrap();
        assert_eq!(reset.pixels[(55, 30)].0, [255, 0, 0, 255]);
        this.exit_runtime(cx);
        assert_eq!(fs::read_to_string(file).unwrap(), pages_list);
    });
    // A nested list consumes the wheel first, then its parent takes over at the edge.
    let nested_scroll = r##"<component size="140,100" overflow="scroll">
        <displayList>
            <list id="inventory" xy="5,5" size="60,40" overflow="scroll" defaultItem="ui://abcdefghrt"><item/><item/><item/></list>
            <graph id="marker" xy="80,60" size="12,10" type="rect" fillColor="#ffff00"/>
            <component id="buy" src="rt" xy="5,115"><Button sound="ui://abcdefghs1"/></component>
            <graph id="end" xy="80,150" size="10,10" type="rect" fillColor="#00ffff"/>
        </displayList>
    </component>"##;
    fs::write(file, nested_scroll).unwrap();
    editor.update(cx, |this, cx| {
        let entry = this.ws.doc().unwrap().entry;
        this.ws.close();
        this.ws.open(entry).unwrap();
        this.open_runtime(cx);
    });
    redraw(window, cx);
    editor.update(cx, |this, cx| {
        let run = this.runtime.as_mut().unwrap();
        run.pointer(Some([15., 35.]), "down");
        run.pointer(Some([15., 35.]), "up");
        run.scroll([15., 35.], 20.);
        let inner = run.paint(&this.ws).unwrap();
        assert_eq!(inner.pixels[(15, 15)].0, [0, 255, 0, 255]);
        assert_eq!(inner.pixels[(85, 65)].0, [255, 255, 0, 255]);
        run.scroll([15., 15.], 20.);
        let outer = run.paint(&this.ws).unwrap();
        assert_eq!(
            outer.pixels[(85, 45)].0,
            [255, 255, 0, 255],
            "outer takes over at child boundary"
        );
        run.pointer(Some([15., 20.]), "down");
        run.pointer(Some([15., 10.]), "move");
        run.pointer(Some([15., 10.]), "up");
        let drag = run.paint(&this.ws).unwrap();
        assert_eq!(
            drag.pixels[(85, 35)].0,
            [255, 255, 0, 255],
            "parent owns fresh drag at child edge"
        );
        run.pointer(Some([134., 30.]), "down");
        run.pointer(Some([134., 5.]), "move");
        run.pointer(Some([134., 5.]), "up");
        let top = run.paint(&this.ws).unwrap();
        assert_eq!(
            top.pixels[(85, 65)].0,
            [255, 255, 0, 255],
            "scroll thumb resets panel"
        );
        run.scroll([85., 45.], 500.);
        let end = run.paint(&this.ws).unwrap();
        assert_eq!(end.pixels[(85, 95)].0, [0, 255, 255, 255]);
        run.pointer(Some([15., 65.]), "down");
        let pressed = run.paint(&this.ws).unwrap();
        assert_eq!(pressed.pixels[(15, 65)].0, [0, 255, 0, 255]);
        run.pointer(Some([15., 65.]), "up");
        run.paint(&this.ws).unwrap();
        #[cfg(windows)]
        assert_eq!(run.voice_count(), 1);
        this.exit_runtime(cx);
        assert!(this.ws.doc().unwrap().undo.is_empty());
        assert_eq!(fs::read_to_string(file).unwrap(), nested_scroll);
    });
    redraw(window, cx);
    // Dragging from a row button must cancel its click, even when released on a button.
    let drag_list = r#"<component size="150,140"><displayList>
        <list id="drag" xy="5,5" size="90,80" overflow="scroll" defaultItem="ui://abcdefghpanel"><item/><item/><item/><item/><item/><item/></list>
        <list id="strip" xy="5,95" size="80,36" layout="row" scroll="horizontal" overflow="scroll" defaultItem="ui://abcdefghrt"><item/><item/><item/><item/></list>
    </displayList></component>"#;
    fs::write(file, drag_list).unwrap();
    editor.update(cx, |this, cx| {
        let entry = this.ws.doc().unwrap().entry;
        this.ws.close();
        this.ws.open(entry).unwrap();
        this.open_runtime(cx);
    });
    redraw(window, cx);
    editor.update(cx, |this, cx| {
        let run = this.runtime.as_mut().unwrap();
        run.pointer(Some([25., 60.]), "down");
        run.pointer(Some([25., 40.]), "move");
        let frame = run.paint(&this.ws).unwrap();
        assert_eq!(
            frame.pixels[(25, 40)].0,
            [255, 0, 0, 255],
            "drag moves content and cancels button press"
        );
        run.pointer(Some([25., 20.]), "up");
        run.paint(&this.ws).unwrap();
        assert_eq!(run.voice_count(), 0);
        assert!(run.motion_names().is_empty());
        // The vertical thumb starts at y=18 after dragging 40 units.
        run.pointer(Some([88., 24.]), "down");
        run.pointer(Some([88., 80.]), "move");
        run.pointer(Some([88., 80.]), "up");
        let bottom = run.paint(&this.ws).unwrap();
        assert_eq!(
            bottom.pixels[(88, 80)].0,
            [131, 153, 176, 255],
            "vertical thumb follows drag"
        );
        run.pointer(Some([88., 80.]), "down");
        run.pointer(Some([88., 5.]), "move");
        run.pointer(Some([88., 5.]), "up");
        run.paint(&this.ws).unwrap();
        run.pointer(Some([15., 125.]), "down");
        run.pointer(Some([70., 125.]), "move");
        run.pointer(Some([70., 125.]), "up");
        let right = run.paint(&this.ws).unwrap();
        assert_eq!(
            right.pixels[(78, 125)].0,
            [131, 153, 176, 255],
            "horizontal thumb reaches end"
        );
        run.pointer(Some([15., 105.]), "down");
        run.pointer(Some([65., 105.]), "move");
        run.pointer(Some([65., 105.]), "up");
        let back = run.paint(&this.ws).unwrap();
        assert_eq!(
            back.pixels[(25, 125)].0,
            [131, 153, 176, 255],
            "horizontal content drag"
        );
        run.pointer(None, "cancel");
        assert_eq!(run.voice_count(), 0);
        run.pointer(Some([25., 15.]), "down");
        run.pointer(Some([25., 17.]), "move");
        run.pointer(Some([25., 17.]), "up");
        let tap = run.paint(&this.ws).unwrap();
        assert_eq!(
            tap.pixels[(65, 15)].0,
            [255, 255, 0, 255],
            "small movement remains a click"
        );
        this.exit_runtime(cx);
        assert!(this.ws.doc().unwrap().undo.is_empty());
        assert_eq!(fs::read_to_string(file).unwrap(), drag_list);
    });
    redraw(window, cx);
    // Only two items fit. Verify selection using the template's actual down-page color.
    let many = r#"<component size="130,95"><displayList>
        <list id="items" xy="5,5" size="80,36" layout="row" overflow="scroll" scroll="horizontal" selectionMode="multiple" defaultItem="ui://abcdefghrt"><item/><item/><item/><item/><item/></list>
        <list id="toggle" xy="5,50" size="80,40" selectionMode="multipleSingleClick" defaultItem="ui://abcdefghrt"><item/><item/></list>
    </displayList></component>"#;
    fs::write(file, many).unwrap();
    editor.update(cx, |this, cx| {
        let entry = this.ws.doc().unwrap().entry;
        this.ws.close();
        this.ws.open(entry).unwrap();
        this.open_runtime(cx);
    });
    redraw(window, cx);
    editor.update(cx, |this, cx| {
        let run = this.runtime.as_mut().unwrap();
        let green = [0, 255, 0, 255];
        let red = [255, 0, 0, 255];
        for y in [55., 75.] {
            run.pointer(Some([15., y]), "down");
            run.pointer(Some([15., y]), "up");
        }
        let frame = run.paint(&this.ws).unwrap();
        assert_eq!(
            frame.pixels[(15, 55)].0,
            green,
            "multipleSingleClick must keep the first selection"
        );
        assert_eq!(frame.pixels[(15, 75)].0, green);
        run.pointer(Some([15., 55.]), "down");
        run.pointer(Some([15., 55.]), "up");
        let frame = run.paint(&this.ws).unwrap();
        assert_eq!(frame.pixels[(15, 55)].0, red);
        assert_eq!(frame.pixels[(15, 75)].0, green);
        run.pointer(Some([55., 15.]), "down");
        run.pointer(Some([55., 15.]), "up");
        run.scroll([55., 15.], 40.);
        let frame = run.paint(&this.ws).unwrap();
        assert_eq!(
            frame.pixels[(15, 15)].0,
            green,
            "horizontal scroll preserves original item"
        );
        assert_eq!(frame.pixels[(55, 15)].0, red);
        // The anchor is now off-screen when selecting the fifth item.
        run.scroll_delta([15., 15.], [999., 0.]);
        let end = run.paint(&this.ws).unwrap();
        assert_eq!(end.pixels[(55, 15)].0, red);
        run.pointer(Some([55., 15.]), "down");
        run.pointer_modified(Some([55., 15.]), "up", false, true);
        let selected = run.paint(&this.ws).unwrap();
        assert_eq!(selected.pixels[(15, 15)].0, green);
        assert_eq!(selected.pixels[(55, 15)].0, green);
        run.scroll([15., 15.], -1000.);
        let start = run.paint(&this.ws).unwrap();
        assert_eq!(start.pixels[(15, 15)].0, red);
        assert_eq!(start.pixels[(55, 15)].0, green);
        for x in [15., 55.] {
            run.pointer(Some([x, 15.]), "down");
            run.pointer_modified(Some([x, 15.]), "up", true, false);
        }
        let toggled = run.paint(&this.ws).unwrap();
        assert_eq!(toggled.pixels[(15, 15)].0, green);
        assert_eq!(toggled.pixels[(55, 15)].0, red);
        run.scroll([15., 15.], 80.);
        let middle = run.paint(&this.ws).unwrap();
        assert_eq!(middle.pixels[(15, 15)].0, green);
        assert_eq!(middle.pixels[(55, 15)].0, green);
        assert_eq!(
            middle.pixels[(90, 15)].0,
            [32, 32, 32, 255],
            "outside viewport"
        );
        this.exit_runtime(cx);
        assert!(this.ws.doc().unwrap().undo.is_empty());
        assert_eq!(fs::read_to_string(file).unwrap(), many);
    });
    redraw(window, cx);
    let lists = r#"<component size="150,70"><displayList><list id="list" xy="5,5" size="40,40" overflow="scroll" defaultItem="ui://abcdefghrt"><item/><item/><item/><item/></list><list id="tree" xy="65,5" size="80,60" treeView="true" defaultItem="ui://abcdefghrt"><item level="0" expanded="false"/><item level="1"/><item level="0"/></list></displayList></component>"#;
    fs::write(file, lists).unwrap();
    editor.update(cx, |this, cx| {
        let entry = this.ws.doc().unwrap().entry;
        this.ws.close();
        this.ws.open(entry).unwrap();
        this.open_runtime(cx);
    });
    redraw(window, cx);
    editor.update(cx, |this, cx| {
        let run = this.runtime.as_mut().unwrap();
        let click = |r: &mut crate::desktop::runtime::Runtime, pt| {
            r.pointer(Some(pt), "down");
            r.pointer(Some(pt), "up");
        };
        click(run, [15., 34.]);
        let frame = run.paint(&this.ws).unwrap();
        assert_eq!(frame.pixels[(15, 34)].0, [0, 255, 0, 255]);
        run.scroll([15., 34.], 20.);
        let scrolled = run.paint(&this.ws).unwrap();
        assert_eq!(scrolled.pixels[(15, 14)].0, [0, 255, 0, 255]);
        assert_eq!(scrolled.pixels[(15, 34)].0, [255, 0, 0, 255]);
        click(run, [15., 34.]);
        run.scroll([15., 34.], 1000.);
        let bottom = run.paint(&this.ws).unwrap();
        assert_eq!(bottom.pixels[(15, 14)].0, [0, 255, 0, 255]);
        assert_eq!(bottom.pixels[(15, 50)].0, [32, 32, 32, 255]);
        assert_eq!(bottom.pixels[(75, 54)].0, [32, 32, 32, 255]);
        click(run, [75., 14.]);
        let expanded = run.paint(&this.ws).unwrap();
        assert_eq!(expanded.pixels[(75, 54)].0, [255, 0, 0, 255]);
        click(run, [75., 14.]);
        let folded = run.paint(&this.ws).unwrap();
        assert_eq!(folded.pixels[(75, 54)].0, [32, 32, 32, 255]);
        this.exit_runtime(cx);
        assert!(this.ws.doc().unwrap().undo.is_empty());
        assert_eq!(fs::read_to_string(file).unwrap(), lists);
    });
    redraw(window, cx);
    let settings_path = file.with_file_name("Settings.xml");
    let settings = fs::read(&settings_path).unwrap();
    let twins_settings = r#"<component size="280,200"><displayList><component id="lhs" src="opts" xy="5,5" size="120,160"/><component id="rhs" src="opts" xy="145,5" size="120,160"/></displayList></component>"#;
    fs::write(file, twins_settings).unwrap();
    editor.update(cx, |this, cx| {
        let entry = this.ws.doc().unwrap().entry;
        this.ws.close();
        this.ws.open(entry).unwrap();
        this.open_runtime(cx);
    });
    redraw(window, cx);
    editor.update(cx, |this, cx| {
        let run = this.runtime.as_mut().unwrap();
        run.widgets.mirror = true;
        let before = run.paint(&this.ws).unwrap();
        run.pointer(Some([35., 20.]), "down");
        run.pointer(Some([85., 20.]), "move");
        run.pointer(Some([85., 20.]), "up");
        let frame = run.paint(&this.ws).unwrap();
        assert_ne!(
            frame.pixels[(70, 20)],
            before.pixels[(70, 20)],
            "nested slider moves"
        );
        assert_ne!(
            frame.pixels[(70, 45)],
            before.pixels[(70, 45)],
            "local progress follows"
        );
        assert_eq!(
            frame.pixels[(210, 45)],
            before.pixels[(210, 45)],
            "other instance unchanged"
        );
        run.scroll([110., 75.], 20.);
        run.paint(&this.ws).unwrap();
        // Left combo now spans y=65..85, the right one remains at 85..105.
        for pt in [[35., 73.], [35., 116.]] {
            run.pointer(Some(pt), "down");
            run.pointer(Some(pt), "up");
            run.paint(&this.ws).unwrap();
        }
        let changed = run.paint(&this.ws).unwrap();
        assert_eq!(
            changed.pixels[(15, 45)].0,
            [255, 255, 0, 255],
            "scrolled dropdown changes local page"
        );
        assert_eq!(
            changed.pixels[(155, 65)].0,
            [32, 32, 32, 255],
            "other dropdown stays on page a"
        );
        run.pointer(Some([175., 20.]), "down");
        run.pointer(Some([195., 20.]), "up");
        let second = run.paint(&this.ws).unwrap();
        assert_ne!(second.pixels[(185, 45)], before.pixels[(185, 45)]);
        assert_eq!(second.pixels[(70, 25)], frame.pixels[(70, 45)]);
        this.open_runtime(cx);
        let reset = this.runtime.as_mut().unwrap().paint(&this.ws).unwrap();
        assert_eq!(reset.pixels, before.pixels);
        this.exit_runtime(cx);
        assert!(this.ws.doc().unwrap().undo.is_empty());
        assert_eq!(fs::read_to_string(file).unwrap(), twins_settings);
        assert_eq!(fs::read(&settings_path).unwrap(), settings);
    });
    redraw(window, cx);
    let widgets = r##"<component size="220,160"><controller name="quality" pages="a,low,b,high"/><displayList><component id="level" src="sl" xy="10,10"><Slider min="10" max="110" value="35"/></component><component id="meter" src="pg" xy="10,40"><ProgressBar min="0" max="100" value="20"/></component><component id="choice" src="cb" xy="10,70"><ComboBox selectionController="quality" title="Low"><item title="Low"/><item title="High"/></ComboBox></component><graph id="lamp" xy="140,70" size="10,10" type="rect" fillColor="#ffff00"><gearDisplay controller="quality" pages="b"/></graph></displayList></component>"##;
    fs::write(file, widgets).unwrap();
    editor.update(cx, |this, cx| {
        let entry = this.ws.doc().unwrap().entry;
        this.ws.close();
        this.ws.open(entry).unwrap();
        this.open_runtime(cx);
    });
    redraw(window, cx);
    editor.update(cx, |this, cx| {
        let run = this.runtime.as_mut().unwrap();
        run.widgets.mirror = true;
        let initial = run.paint(&this.ws).unwrap();
        assert_eq!(initial.pixels[(65, 45)].0, [32, 32, 32, 255]);
        assert_eq!(initial.pixels[(25, 15)].0, [0, 255, 0, 255]);
        assert_eq!(initial.pixels[(65, 15)].0, [32, 32, 32, 255]);
        run.pointer(Some([35., 15.]), "down");
        run.pointer(Some([85., 15.]), "move");
        let drag = run.paint(&this.ws).unwrap();
        assert_eq!(drag.pixels[(65, 45)].0, [0, 255, 0, 255]);
        assert_eq!(
            drag.pixels[(65, 15)].0,
            [0, 255, 0, 255],
            "slider follows pointer"
        );
        assert_eq!(drag.pixels[(95, 15)].0, [32, 32, 32, 255]);
        run.pointer(Some([85., 15.]), "up");
        let click = |r: &mut crate::desktop::runtime::Runtime, x, y| {
            r.pointer(Some([x, y]), "down");
            r.pointer(Some([x, y]), "up");
        };
        click(run, 25., 78.);
        let _ = run.paint(&this.ws).unwrap();
        click(run, 25., 122.);
        let changed = run.paint(&this.ws).unwrap();
        assert_eq!(run.pages["quality"], "b");
        assert_eq!(changed.pixels[(145, 75)].0, [255, 255, 0, 255]);
        assert_eq!(this.ws.doc().unwrap().pages["quality"], "a");
        this.open_runtime(cx);
        assert_eq!(
            this.runtime
                .as_mut()
                .unwrap()
                .paint(&this.ws)
                .unwrap()
                .pixels,
            initial.pixels
        );
        this.exit_runtime(cx);
        assert!(this.ws.doc().unwrap().undo.is_empty());
        assert_eq!(fs::read_to_string(file).unwrap(), widgets);
    });
    redraw(window, cx);
    use gpui::EntityInputHandler as _;
    let form_xml = r#"<component size="220,130"><displayList><text input="true" id="user" xy="10,10" size="160,26" prompt="昵称" maxLength="3" singleLine="true"/><inputtext id="skip" xy="10,42" size="160,26" editable="false" text="只读"/><inputtext id="pw" xy="10,74" size="160,26" password="true" maxLength="6" singleLine="true"/></displayList></component>"#;
    fs::write(file, form_xml).unwrap();
    editor.update(cx, |this, cx| {
        let entry = this.ws.doc().unwrap().entry;
        this.ws.close();
        this.ws.open(entry).unwrap();
        this.open_runtime(cx);
    });
    redraw(window, cx);
    let (user, pw) = editor.update(cx, |this, cx| {
        let fields = &this.runtime.as_ref().unwrap().fields;
        assert_eq!(fields.len(), 2);
        let user = fields[0].clone();
        let pw = fields[1].clone();
        window.focus(&user.focus_handle(cx));
        (user, pw)
    });
    redraw(window, cx);
    user.update(cx, |field, cx| {
        field.replace_text_in_range(None, "白泽猫狗", window, cx)
    });
    assert_eq!(user.read(cx).content.as_ref(), "白泽猫");
    user.update(cx, |field, cx| {
        field.replace_text_in_range(Some(1..2), "🐱狗", window, cx)
    });
    assert_eq!(user.read(cx).content.as_ref(), "白🐱猫");
    redraw(window, cx);
    window.dispatch_keystroke(Keystroke::parse("tab").unwrap(), cx);
    redraw(window, cx);
    assert!(pw.focus_handle(cx).is_focused(window));
    pw.update(cx, |field, cx| {
        field.replace_text_in_range(None, "abc中文7x", window, cx)
    });
    assert_eq!(pw.read(cx).content.as_ref(), "abc中文7");
    assert_eq!(pw.read(cx).display_text(), "••••••");
    key(window, cx, "backspace");
    assert_eq!(pw.read(cx).display_text(), "•••••");
    key(window, cx, "ctrl-a");
    key(window, cx, "ctrl-x");
    assert_eq!(pw.read(cx).display_text(), "•••••");
    window.dispatch_keystroke(Keystroke::parse("shift-tab").unwrap(), cx);
    redraw(window, cx);
    assert!(user.focus_handle(cx).is_focused(window));
    editor.update(cx, |this, cx| {
        this.open_runtime(cx);
    });
    redraw(window, cx);
    editor.update(cx, |this, cx| {
        assert!(this.runtime.as_ref().unwrap().fields[0]
            .read(cx)
            .content
            .is_empty());
        this.exit_runtime(cx);
        assert!(this.ws.doc().unwrap().undo.is_empty());
        assert_eq!(fs::read_to_string(file).unwrap(), form_xml);
    });
    redraw(window, cx);
    let paired = r#"<component size="260,110"><displayList><component id="one" src="form" xy="5,5"/><component id="two" src="form" xy="135,5"/></displayList></component>"#;
    fs::write(file, paired).unwrap();
    editor.update(cx, |this, cx| {
        let entry = this.ws.doc().unwrap().entry;
        this.ws.close();
        this.ws.open(entry).unwrap();
        this.open_runtime(cx);
    });
    redraw(window, cx);
    redraw(window, cx);
    let inputs = editor.read(cx).runtime.as_ref().unwrap().fields.clone();
    assert_eq!(inputs.len(), 4, "two independent fields in each instance");
    window.focus(&inputs[0].focus_handle(cx));
    redraw(window, cx);
    inputs[0].update(cx, |field, cx| {
        field.replace_text_in_range(None, "a1-2.3x45", window, cx)
    });
    assert_eq!(inputs[0].read(cx).content.as_ref(), "1234");
    assert!(inputs[2].read(cx).content.is_empty());
    key(window, cx, "tab");
    redraw(window, cx);
    assert!(inputs[1].focus_handle(cx).is_focused(window));
    inputs[1].update(cx, |field, cx| {
        field.replace_text_in_range(None, "aB_7猫Z", window, cx)
    });
    assert_eq!(inputs[1].read(cx).content.as_ref(), "B_7Z");
    key(window, cx, "tab");
    redraw(window, cx);
    assert!(inputs[2].focus_handle(cx).is_focused(window));
    key(window, cx, "shift-tab");
    redraw(window, cx);
    assert!(inputs[1].focus_handle(cx).is_focused(window));
    editor.update(cx, |this, cx| {
        this.open_runtime(cx);
    });
    redraw(window, cx);
    editor.update(cx, |this, cx| {
        assert_eq!(this.runtime.as_ref().unwrap().fields.len(), 4);
        assert!(this
            .runtime
            .as_ref()
            .unwrap()
            .fields
            .iter()
            .all(|f| f.read(cx).content.is_empty()));
        this.exit_runtime(cx);
        assert!(this.ws.doc().unwrap().undo.is_empty());
        assert_eq!(fs::read_to_string(file).unwrap(), paired);
    });
    redraw(window, cx);
    let multiline_xml = r#"<component size="340,240"><displayList><text input="true" id="body" xy="10,10" size="130,52" singleLine="false"/><text input="true" id="subject" xy="10,80" size="130,24" singleLine="true"/></displayList></component>"#;
    fs::write(file, multiline_xml).unwrap();
    editor.update(cx, |this, cx| {
        let entry = this.ws.doc().unwrap().entry;
        this.ws.close();
        this.ws.open(entry).unwrap();
        this.open_runtime(cx);
    });
    redraw(window, cx);
    redraw(window, cx);
    let entries = editor.read(cx).runtime.as_ref().unwrap().fields.clone();
    let body = &entries[0];
    window.focus(&body.focus_handle(cx));
    redraw(window, cx);
    body.update(cx, |field, cx| {
        field.replace_text_in_range(None, "白泽", window, cx)
    });
    key(window, cx, "enter");
    redraw(window, cx);
    assert_eq!(body.read(cx).content.as_ref(), "白泽\n");
    body.update(cx, |field, cx| {
        field.replace_text_in_range(None, "白泽\r\n白泽", window, cx)
    });
    redraw(window, cx);
    assert_eq!(body.read(cx).content.as_ref(), "白泽\n白泽\n白泽");
    key(window, cx, "up");
    key(window, cx, "shift-up");
    body.update(cx, |field, cx| {
        field.replace_text_in_range(None, "!", window, cx)
    });
    assert_eq!(body.read(cx).content.as_ref(), "白泽!\n白泽");
    key(window, cx, "ctrl-a");
    body.update(cx, |field, cx| {
        field.replace_text_in_range(None, &"长文本🐱".repeat(150), window, cx)
    });
    redraw(window, cx);
    assert!(body.read(cx).first_visible_row() > 0);
    let count = body.read(cx).content.chars().count();
    key(window, cx, "shift-up");
    key(window, cx, "backspace");
    assert!(body.read(cx).content.chars().count() + 1 < count);
    assert!(!body.read(cx).content.is_empty());
    key(window, cx, "tab");
    redraw(window, cx);
    assert!(entries[1].focus_handle(cx).is_focused(window));
    key(window, cx, "enter");
    assert!(entries[1].read(cx).content.is_empty());
    editor.update(cx, |this, cx| {
        this.exit_runtime(cx);
        assert!(this.ws.doc().unwrap().undo.is_empty());
        assert_eq!(fs::read_to_string(file).unwrap(), multiline_xml);
    });
    redraw(window, cx);
    // Each root action must contribute to the same frame, including the first one.
    let parallel = r##"<component size="180,90">
        <controller name="mode" pages="a,Off,b,On">
            <action type="play_transition" toPage="b" transitionName="west" stopOnExit="true"/>
            <action type="play_transition" toPage="b" transitionName="east"/>
        </controller>
        <displayList>
            <component id="toggle" src="rt" xy="5,5"><Button controller="mode" page="b"/></component>
            <graph id="w" xy="5,55" size="10,10" type="rect" fillColor="#ff0000"/>
            <graph id="e" xy="95,55" size="10,10" type="rect" fillColor="#00ff00"/>
        </displayList>
        <transition name="west" fps="24"><item type="XY" target="w" time="0" value="35,55"/></transition>
        <transition name="east" fps="24"><item type="XY" target="e" time="0" value="125,55"/></transition>
    </component>"##;
    fs::write(file, parallel).unwrap();
    editor.update(cx, |this, cx| {
        let entry = this.ws.doc().unwrap().entry;
        this.ws.close();
        this.ws.open(entry).unwrap();
        this.open_runtime(cx);
    });
    redraw(window, cx);
    editor.update(cx, |this, cx| {
        let run = this.runtime.as_mut().unwrap();
        run.pointer(Some([15., 15.]), "down");
        run.pointer(Some([15., 15.]), "up");
        let frame = run.paint(&this.ws).unwrap();
        assert_eq!(
            frame.pixels[(40, 60)].0,
            [255, 0, 0, 255],
            "first concurrent transition"
        );
        assert_eq!(frame.pixels[(130, 60)].0, [0, 255, 0, 255]);
        this.exit_runtime(cx);
        assert!(this.ws.doc().unwrap().undo.is_empty());
        assert_eq!(fs::read_to_string(file).unwrap(), parallel);
    });
    redraw(window, cx);
    // Both instances use the same timeline resource. The first one can leave while the other runs.
    let twins = r##"<component size="190,95">
        <controller name="tab" pages="a,Off,b,On,c,Right">
            <action type="change_page" toPage="b" objectId="lhs" controller="local" targetPage="1"/>
            <action type="change_page" toPage="b" objectId="rhs" controller="local" targetPage="1"/>
            <action type="change_page" toPage="c" objectId="lhs" controller="local" targetPage="0"/>
            <action type="play_transition" toPage="b" transitionName="header" playTimes="3"/>
        </controller>
        <displayList>
            <component id="start" src="rt" xy="5,5"><Button controller="tab" page="b" sound="ui://abcdefghs1" soundVolume="0.35"/></component>
            <component id="stop" src="rt" xy="55,5"><Button controller="tab" page="c"/></component>
            <component id="lhs" src="panel" xy="5,40"/>
            <component id="rhs" src="panel" xy="90,40"/>
            <graph id="flag" xy="110,5" size="8,8" type="rect" fillColor="#00ffff"/>
        </displayList>
        <transition name="header" fps="24"><item type="Sound" time="0" value="ui://abcdefghs1,50"/><item type="XY" time="0" target="flag" value="145,5"/><item type="XY" time="96" target="flag" value="145,5"/></transition>
    </component>"##;
    fs::write(file, twins).unwrap();
    editor.update(cx, |this, cx| {
        let entry = this.ws.doc().unwrap().entry;
        this.ws.close();
        this.ws.open(entry).unwrap();
        this.open_runtime(cx);
    });
    redraw(window, cx);
    editor.update(cx, |this, cx| {
        let run = this.runtime.as_mut().unwrap();
        run.pointer(Some([15., 15.]), "down");
        run.pointer(Some([15., 15.]), "up");
        let frame = run.paint(&this.ws).unwrap();
        assert_eq!(run.motion_names(), ["slide", "slide", "header"]);
        #[cfg(windows)]
        assert_eq!(run.voice_count(), 4, "click, root and both panels");
        let _ = run.paint(&this.ws).unwrap();
        #[cfg(windows)]
        assert_eq!(run.voice_count(), 4, "duplicate frame");
        for x in [65, 150] {
            assert_eq!(frame.pixels[(x, 71)].0, [0, 0, 255, 255]);
        }
        assert_eq!(frame.pixels[(149, 9)].0, [0, 255, 255, 255]);
        run.pointer(Some([65., 15.]), "down");
        run.pointer(Some([65., 15.]), "up");
        let frame = run.paint(&this.ws).unwrap();
        assert_eq!(run.motion_names(), ["slide", "header"]);
        #[cfg(windows)]
        assert_eq!(run.voice_count(), 3, "only left should stop");
        run.toggle_sound();
        assert_eq!(run.voice_count(), 0);
        assert_eq!(frame.pixels[(65, 71)].0, [32, 32, 32, 255]);
        assert_eq!(frame.pixels[(15, 71)].0, [0, 0, 255, 255]);
        assert_eq!(frame.pixels[(150, 71)].0, [0, 0, 255, 255]);
        let after = std::time::Instant::now() + std::time::Duration::from_secs(11);
        let later = run.paint_content(&this.ws, after).unwrap();
        assert_eq!(
            later.pixels[(140, 71)].0,
            [0, 0, 255, 255],
            "remaining instance reaches its final pose"
        );
        assert_eq!(later.pixels[(150, 71)].0, [32, 32, 32, 255]);
        assert_eq!(
            later.pixels[(15, 71)].0,
            [0, 0, 255, 255],
            "stopped instance stays at its initial position"
        );
        assert_eq!(later.pixels[(149, 9)].0, [0, 255, 255, 255]);
        assert_eq!(frame.pixels[(149, 9)].0, [0, 255, 255, 255]);
        this.open_runtime(cx);
    });
    redraw(window, cx);
    editor.update(cx, |this, cx| {
        let run = this.runtime.as_mut().unwrap();
        assert!(run.motion_names().is_empty());
        assert!(run.sound_muted(), "restart retains mute");
        run.pointer(Some([15., 15.]), "down");
        run.pointer(Some([15., 15.]), "up");
        run.paint(&this.ws).unwrap();
        assert_eq!(run.voice_count(), 0);
        run.toggle_sound();
        run.paint(&this.ws).unwrap();
        assert_eq!(run.voice_count(), 0, "unmute never replays previous cues");
        let next = std::time::Instant::now() + std::time::Duration::from_secs(5);
        run.paint_content(&this.ws, next).unwrap();
        #[cfg(windows)]
        assert_eq!(run.voice_count(), 1, "crossed cue on next cycle");
        run.paint_content(&this.ws, next).unwrap();
        #[cfg(windows)]
        assert_eq!(
            run.voice_count(),
            1,
            "identical timestamp cannot duplicate audio"
        );
        run.audio_focus(false);
        assert_eq!(run.voice_count(), 0);
        run.paint_content(&this.ws, next + std::time::Duration::from_secs(5))
            .unwrap();
        run.audio_focus(true);
        run.paint_content(&this.ws, next + std::time::Duration::from_secs(5))
            .unwrap();
        assert_eq!(run.voice_count(), 0, "muted repeats must not be backfilled");
        this.exit_runtime(cx);
        assert!(this.ws.doc().unwrap().undo.is_empty());
        assert_eq!(fs::read_to_string(file).unwrap(), twins);
    });
    redraw(window, cx);
    // A root click switches a sibling controller, which targets only one copy of a panel.
    let linked = r#"<component size="185,90">
        <controller name="tab" pages="off,Off,on,On">
            <action type="change_page" fromPage="other,off" toPage="on" controller="bridge" targetPage="yes"/>
        </controller>
        <controller name="bridge" pages="no,No,yes,Yes">
            <action type="change_page" toPage="yes" objectId="lhs" controller="local" targetPage="1"/>
            <action type="change_page" toPage="yes" controller="tab" targetPage="off"/>
            <action type="change_page" toPage="no" objectId="rhs" controller="local" targetPage="1"/>
            <action type="change_page" fromPage="yes" controller="guard" targetPage="bad"/>
            <action type="change_page" controller="guard" targetPage="unknown"/>
            <action type="change_page" objectId="missing" controller="guard" targetPage="bad"/>
            <action type="change_page" controller="ordinal" targetPage="~1"/>
            <action type="change_page" controller="named" targetPage="~2"/>
        </controller>
        <controller name="ordinal" pages="p,First,q,Second"/>
        <controller name="named" pages="x,Other,y,No,z,Yes"/>
        <controller name="guard" pages="ok,Safe,bad,Unexpected"/>
        <displayList>
            <component id="switch" src="rt" xy="5,5"><Button controller="tab" page="on"/></component>
            <component id="lhs" src="panel" xy="5,40"/>
            <component id="rhs" src="panel" xy="90,40"/>
        </displayList>
    </component>"#;
    fs::write(file, linked).unwrap();
    editor.update(cx, |this, cx| {
        let entry = this.ws.doc().unwrap().entry;
        this.ws.close();
        this.ws.open(entry).unwrap();
        this.open_runtime(cx);
    });
    redraw(window, cx);
    editor.update(cx, |this, cx| {
        let run = this.runtime.as_mut().unwrap();
        run.pointer(Some([15., 15.]), "down");
        run.pointer(Some([15., 15.]), "up");
        assert_eq!(run.pages["bridge"], "yes", "change_page chain");
        assert_eq!(
            run.pages["guard"], "ok",
            "invalid or filtered actions must be skipped"
        );
        assert_eq!(run.pages["ordinal"], "q", "synchronize by page index");
        assert_eq!(run.pages["named"], "z", "synchronize by page name");
        assert_eq!(
            run.pages["tab"], "on",
            "cycle cannot undo the initiating click"
        );
        let frame = run.paint(&this.ws).unwrap();
        assert_eq!(frame.pixels[(62, 48)].0, [255, 255, 0, 255]);
        assert_eq!(frame.pixels[(147, 48)].0, [32, 32, 32, 255]);
        assert_eq!(this.ws.doc().unwrap().pages["tab"], "off");
        this.exit_runtime(cx);
        assert!(this.ws.doc().unwrap().undo.is_empty());
        assert_eq!(fs::read_to_string(file).unwrap(), linked);
    });
    redraw(window, cx);
    println!("PASS: focus, arrows, text isolation, preview, Escape, drag, paste, delete, image drop and undo");
}
