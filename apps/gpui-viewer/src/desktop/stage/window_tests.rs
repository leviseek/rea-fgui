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
        alt: phase != "down",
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
        PlatformInput::MouseUp(e) => editor.release(coords(e.position), e.modifiers, cx),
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
fn navigation_fixture<'a>(
    temp: &tempfile::TempDir,
    cx: &'a mut gpui::TestAppContext,
) -> (Entity<Editor>, &'a mut gpui::VisualTestContext) {
    let assets = temp.path().join("assets/Basic");
    fs::create_dir_all(&assets).unwrap();
    fs::write(
        assets.join("package.xml"),
        r#"<packageDescription id="abcdefgh"><resources><component id="a1" name="A.xml" path="/"/><component id="b1" name="B.xml" path="/"/></resources></packageDescription>"#,
    )
    .unwrap();
    fs::write(
        assets.join("A.xml"),
        r##"<component size="200,120">
  <displayList>
    <graph id="base" name="base" xy="0,0" size="20,20" type="rect" fillColor="#ffffff"/>
    <component id="kid" name="kid" xy="20,20" src="b1" size="60,40"/>
    <graph id="tail" name="tail" xy="150,90" size="20,20" type="rect" fillColor="#ff0000"/>
  </displayList>
</component>"##,
    )
    .unwrap();
    fs::write(
        assets.join("B.xml"),
        r##"<component size="60,40"><displayList><graph id="fill" xy="0,0" size="60,40" type="rect" fillColor="#00ff00"/></displayList></component>"##,
    )
    .unwrap();
    let project = fgui_model::Project::open(temp.path())
        .unwrap()
        .with_journal_dir(temp.path().join("logs"));
    let (editor, cx) = cx.add_window_view(|window, cx| {
        let mut v = Editor::new(Workspace::editor(project), window, cx);
        let i = v.ws.entries.iter().position(|e| e.id == "a1").unwrap();
        v.open_tab(i, cx);
        v
    });
    cx.simulate_resize(size(px(1320.), px(800.)));
    cx.run_until_parked();
    editor.update_in(cx, |v, _, cx| {
        v.switch_browser(crate::desktop::docks::Browser::Layers, cx);
        cx.notify();
    });
    cx.run_until_parked();
    (editor, cx)
}
fn overlap_fixture<'a>(
    temp: &tempfile::TempDir,
    cx: &'a mut gpui::TestAppContext,
) -> (Entity<Editor>, &'a mut gpui::VisualTestContext) {
    let assets = temp.path().join("assets/Basic");
    fs::create_dir_all(&assets).unwrap();
    fs::write(
        assets.join("package.xml"),
        r#"<packageDescription id="abcdefgh"><resources><component id="a1" name="A.xml" path="/"/><component id="b1" name="B.xml" path="/"/></resources></packageDescription>"#,
    )
    .unwrap();
    fs::write(
        assets.join("A.xml"),
        r##"<component size="200,120">
  <displayList>
    <graph id="base" name="base" xy="10,10" size="80,60" type="rect" fillColor="#ffffff"><relation target="" sidePair="left-left"/></graph>
    <group id="g" name="group" xy="20,20" size="40,40"/>
    <graph id="a" name="a" group="g" xy="20,20" size="40,40" type="rect" fillColor="#ff0000"/>
    <graph id="b" name="b" group="g" xy="25,25" size="30,30" type="rect" fillColor="#ff00ff"/>
    <graph id="top" name="top" xy="15,15" size="50,50" type="rect" fillColor="#00ff00"/>
    <graph id="locked" locked="true" xy="20,20" size="40,40" type="rect" fillColor="#222222"/>
  </displayList>
</component>"##,
    )
    .unwrap();
    fs::write(
        assets.join("B.xml"),
        r##"<component size="60,40"><displayList><graph id="fill" xy="0,0" size="60,40" type="rect" fillColor="#00ff00"/></displayList></component>"##,
    )
    .unwrap();
    let project = fgui_model::Project::open(temp.path())
        .unwrap()
        .with_journal_dir(temp.path().join("logs"));
    let (editor, cx) = cx.add_window_view(|window, cx| {
        let mut v = Editor::new(Workspace::editor(project), window, cx);
        let i = v.ws.entries.iter().position(|e| e.id == "a1").unwrap();
        v.open_tab(i, cx);
        v
    });
    cx.simulate_resize(size(px(1320.), px(800.)));
    cx.run_until_parked();
    editor.update_in(cx, |v, _, cx| {
        v.switch_browser(crate::desktop::docks::Browser::Layers, cx);
        cx.notify();
    });
    cx.run_until_parked();

    (editor, cx)
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn batch_close_window(cx: &mut gpui::TestAppContext) {
    let names = [
        "TextPropsPanel",
        "GraphPropsPanel",
        "LoaderPropsPanel",
        "ImagePropsPanel",
        "LabelPropsPanel",
    ];
    let ids = ["au3n2s", "au3n2t", "au3n2v", "pstgu6v", "au3n51"];
    let labels = ["字体", "图形", "URL", "颜色", "clean"];
    let temp = tempfile::tempdir().unwrap();
    let assets = temp.path().join("assets/Builder");
    fs::create_dir_all(&assets).unwrap();
    let mut pkg = String::from(r#"<packageDescription id="2pshu6oi"><resources>"#);
    let mut files = Vec::new();
    for (i, name) in names.iter().enumerate() {
        let path = assets.join(format!("{name}.xml"));
        pkg.push_str(&format!(
            r#"<component id="{}" name="{name}.xml" path="/"/>"#,
            ids[i]
        ));
        let source = format!(
            r#"<component size="200,120"><displayList><text id="{}" name="label" xy="4,6" size="40,20" text="{}"/></displayList></component>"#,
            if i == 3 { "n71" } else { "n17" },
            labels[i]
        );
        fs::write(&path, &source).unwrap();
        files.push((path, source));
    }
    fs::write(
        assets.join("package.xml"),
        pkg + "</resources></packageDescription>",
    )
    .unwrap();
    let project = fgui_model::Project::open(temp.path())
        .unwrap()
        .with_journal_dir(temp.path().join("logs"));
    let (editor, cx) =
        cx.add_window_view(|window, cx| Editor::new(Workspace::editor(project), window, cx));
    cx.simulate_resize(size(px(1700.), px(800.)));
    let click = |cx: &mut gpui::VisualTestContext, id: &'static str| {
        let p = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"))
            .center();
        cx.simulate_mouse_move(p, None, Modifiers::default());
        cx.simulate_click(p, Modifiers::default());
        cx.run_until_parked();
    };
    let reset = |cx: &mut gpui::VisualTestContext| {
        for (path, source) in &files {
            fs::write(path, source).unwrap();
        }
        editor.update_in(cx, |v, _, cx| {
            let project = fgui_model::Project::open(temp.path())
                .unwrap()
                .with_journal_dir(temp.path().join("logs"));
            v.ws = Workspace::editor(project);
            for (i, id) in ids.iter().enumerate() {
                let entry = v.ws.entries.iter().position(|e| e.id == *id).unwrap();
                v.open_tab(entry, cx);
                if i < 4 {
                    v.ws.select_only(0);
                    v.ws.save("text", &format!("edit-{}", i + 1)).unwrap();
                }
            }
            cx.notify();
        });
        cx.run_until_parked();
    };
    for (mode, active, button) in [
        ("close-clean", 4, None),
        ("close-btnCancel", 3, Some("confirm-cancel")),
        ("close-btnNo", 3, Some("confirm-discard")),
        ("close-btnYes", 3, Some("confirm-save")),
        ("save", 1, None),
        ("saveAll", 1, None),
        ("saveAll-conflict", 1, None),
    ] {
        reset(cx);
        editor.update_in(cx, |v, _, cx| {
            let entry = v.ws.tabs[active].entry;
            v.open_tab(entry, cx);
            cx.notify();
        });
        cx.run_until_parked();
        let conflict = mode == "saveAll-conflict";
        if conflict {
            fs::write(&files[3].0, files[3].1.replace("颜色", "remote")).unwrap();
        }
        if mode.starts_with("close") {
            let tab = cx.debug_bounds("pointer-tab-au3n2t").unwrap().center();
            cx.simulate_mouse_move(tab, None, Modifiers::default());
            cx.simulate_mouse_down(tab, MouseButton::Right, Modifiers::default());
            cx.simulate_mouse_up(tab, MouseButton::Right, Modifiers::default());
            cx.run_until_parked();
            click(cx, "context-close");
            if let Some(button) = button {
                editor.read_with(cx, |v, _| {
                    let Some(crate::desktop::drafts::Prompt::CloseTabs(entries)) = &v.prompt else {
                        panic!("missing close confirmation")
                    };
                    assert_eq!(entries, &[v.ws.tabs[3].entry]);
                    assert_eq!(v.ws.active, 3);
                });
                click(cx, button);
            }
        } else {
            click(cx, "menu-label-文件");
            click(
                cx,
                if mode == "save" {
                    "menu-command-保存"
                } else {
                    "menu-command-全部保存"
                },
            );
        }
        let mut states = Vec::new();
        let mut disk = Vec::new();
        let selected = editor.read_with(cx, |v, cx| {
            assert!(v.prompt.is_none(), "{mode}: {}", v.status);
            for (i, (path, source)) in files.iter().enumerate() {
                let xml = fs::read_to_string(path).unwrap();
                let saved = match mode {
                    "save" => i == 1,
                    "saveAll" => i < 4,
                    "close-btnYes" => i == 3,
                    _ => false,
                };
                if saved {
                    assert!(
                        xml.contains(&format!("edit-{}", i + 1)),
                        "{mode}: {}",
                        v.status
                    );
                } else if conflict && i == 3 {
                    assert_eq!(xml, source.replace("颜色", "remote"));
                } else {
                    assert_eq!(&xml, source, "{mode}");
                }
                if i < 4 {
                    disk.push(if saved { "saved" } else { "original" });
                }
                let pos =
                    v.ws.tabs
                        .iter()
                        .position(|d| v.ws.entries[d.entry].id == ids[i]);
                let closed = mode.starts_with("close") && mode != "close-btnCancel" && i == active;
                assert_eq!(pos.is_none(), closed, "{mode} {i}");
                if let Some(j) = pos {
                    let dirty = v.dirty_tab(j, cx);
                    assert_eq!(dirty, i < 4 && !saved, "{mode} {i}");
                    if i < 4 {
                        assert_eq!(
                            v.ws.tabs[j].elements[0].attrs["text"],
                            format!("edit-{}", i + 1)
                        );
                    }
                    states.push(if dirty { "dirty" } else { "clean" });
                } else {
                    states.push("closed");
                }
            }
            let id = &v.ws.entries[v.ws.doc().unwrap().entry].id;
            names[ids.iter().position(|n| n == id).unwrap()]
        });
        if !conflict {
            println!(
                "MENU\t{mode}\t{}\t{selected}\t{}",
                states.join(","),
                disk.join(",")
            );
        }
    }
    for (mode, command) in [
        ("closeOthers", "context-close-others"),
        ("closeRight", "context-close-right"),
        ("closeAll", "context-close-all"),
    ] {
        for (choice, button) in [
            ("btnCancel", "confirm-cancel"),
            ("btnNo", "confirm-discard"),
            ("btnYes", "confirm-save"),
            ("conflict", "confirm-save"),
        ] {
            reset(cx);
            let tab = cx.debug_bounds("pointer-tab-au3n2t").unwrap().center();
            cx.simulate_mouse_move(tab, None, Modifiers::default());
            cx.simulate_mouse_down(tab, MouseButton::Right, Modifiers::default());
            cx.simulate_mouse_up(tab, MouseButton::Right, Modifiers::default());
            cx.run_until_parked();
            click(cx, command);
            let listed = editor.read_with(cx, |v, cx| {
                let Some(crate::desktop::drafts::Prompt::CloseTabs(entries)) = &v.prompt else {
                    panic!("missing prompt {mode} {choice}")
                };
                v.ws.tabs
                    .iter()
                    .enumerate()
                    .filter(|(i, doc)| entries.contains(&doc.entry) && v.dirty_tab(*i, cx))
                    .map(|(_, d)| {
                        names[ids
                            .iter()
                            .position(|id| *id == v.ws.entries[d.entry].id)
                            .unwrap()]
                    })
                    .collect::<Vec<_>>()
            });
            assert!(cx.debug_bounds("close-document-pstgu6v").is_some());
            let start = if mode == "closeRight" { 2 } else { 0 };
            assert_eq!(listed, &names[start..4]);
            let conflict = choice == "conflict";
            if conflict {
                fs::write(&files[3].0, files[3].1.replace("颜色", "remote")).unwrap();
            }
            click(cx, button);
            let canceled = choice == "btnCancel" || conflict;
            let mut states = Vec::new();
            let mut disk = Vec::new();
            let active = editor.read_with(cx, |v, cx| {
                assert!(v.prompt.is_none());
                for (i, id) in ids.iter().enumerate() {
                    let pos =
                        v.ws.tabs
                            .iter()
                            .position(|d| v.ws.entries[d.entry].id == *id);
                    let close = !canceled && i >= start && (i != 4 || mode != "closeOthers");
                    assert_eq!(pos.is_none(), close, "{mode} {choice} {id}: {}", v.status);
                    if let Some(j) = pos {
                        assert_eq!(v.dirty_tab(j, cx), i < 4);
                        if i < 4 {
                            assert_eq!(
                                v.ws.tabs[j].elements[0].attrs["text"],
                                format!("edit-{}", i + 1)
                            );
                        }
                        states.push(if i < 4 { "dirty" } else { "clean" });
                    } else {
                        states.push("closed");
                    }
                    let (path, source) = &files[i];
                    let xml = fs::read_to_string(path).unwrap();
                    if conflict && i == 3 {
                        assert!(xml.contains("remote"));
                    } else if choice == "btnYes" && close && i < 4 {
                        assert!(xml.contains(&format!("edit-{}", i + 1)));
                    } else {
                        assert_eq!(&xml, source);
                    }
                    if i < 4 {
                        disk.push(if &xml == source { "original" } else { "saved" });
                    }
                }
                v.ws.doc()
                    .map(|d| {
                        names[ids
                            .iter()
                            .position(|id| *id == v.ws.entries[d.entry].id)
                            .unwrap()]
                    })
                    .unwrap_or("-")
            });
            if !conflict {
                println!(
                    "TABS\t{mode}-{choice}\t{}\t{}\t{active}\t{}",
                    listed.join(","),
                    states.join(","),
                    disk.join(",")
                );
            }
        }
    }
}

#[cfg(windows)]
#[gpui::test]
#[ignore = "requires Builder UI and Windows file sharing"]
async fn batch_save_fault_window(cx: &mut gpui::TestAppContext) {
    use std::os::windows::fs::OpenOptionsExt;
    let names = ["TextPropsPanel", "GraphPropsPanel", "ImagePropsPanel"];
    let ids = ["au3n2s", "au3n2t", "pstgu6v"];
    let labels = ["base-1", "base-2", "base-3"];
    let temp = tempfile::tempdir().unwrap();
    let assets = temp.path().join("assets/Builder");
    fs::create_dir_all(&assets).unwrap();
    let mut pkg = String::from(r#"<packageDescription id="2pshu6oi"><resources>"#);
    let mut files = Vec::new();
    for (i, name) in names.iter().enumerate() {
        let path = assets.join(format!("{name}.xml"));
        pkg.push_str(&format!(
            r#"<component id="{}" name="{name}.xml" path="/"/>"#,
            ids[i]
        ));
        let source = format!(
            r#"<component size="200,120"><displayList><text id="{}" name="label" xy="4,6" size="40,20" text="{}"/></displayList></component>"#,
            "n17", labels[i]
        );
        fs::write(&path, &source).unwrap();
        files.push((path, source));
    }
    fs::write(
        assets.join("package.xml"),
        pkg + "</resources></packageDescription>",
    )
    .unwrap();
    let project = fgui_model::Project::open(temp.path())
        .unwrap()
        .with_journal_dir(temp.path().join("logs"));
    let (editor, cx) =
        cx.add_window_view(|window, cx| Editor::new(Workspace::editor(project), window, cx));
    cx.simulate_resize(size(px(1700.), px(800.)));
    let click = |cx: &mut gpui::VisualTestContext, id: &'static str| {
        let p = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"))
            .center();
        cx.simulate_mouse_move(p, None, Modifiers::default());
        cx.simulate_click(p, Modifiers::default());
        cx.run_until_parked();
    };
    let reset = |cx: &mut gpui::VisualTestContext| {
        for (path, source) in &files {
            fs::write(path, source).unwrap();
        }
        editor.update_in(cx, |v, _, cx| {
            let project = fgui_model::Project::open(temp.path())
                .unwrap()
                .with_journal_dir(temp.path().join("logs"));
            v.ws = Workspace::editor(project);
            for (i, id) in ids.iter().enumerate() {
                let entry = v.ws.entries.iter().position(|e| e.id == *id).unwrap();
                v.open_tab(entry, cx);
                {
                    v.ws.select_only(0);
                    v.ws.save("text", &format!("edit-{}", i + 1)).unwrap();
                }
            }
            cx.notify();
        });
        cx.run_until_parked();
    };

    for action in ["saveAll", "closeAll"] {
        for fault in ["external", "split", "readonly", "locked"] {
            reset(cx);
            if action == "closeAll" {
                let tab = cx.debug_bounds("pointer-tab-pstgu6v").unwrap().center();
                cx.simulate_mouse_move(tab, None, Modifiers::default());
                cx.simulate_mouse_down(tab, MouseButton::Right, Modifiers::default());
                cx.simulate_mouse_up(tab, MouseButton::Right, Modifiers::default());
                cx.run_until_parked();
                click(cx, "context-close-all");
                for id in [
                    "close-document-au3n2s",
                    "close-document-au3n2t",
                    "close-document-pstgu6v",
                ] {
                    assert!(cx.debug_bounds(id).is_some());
                }
            }
            let (target, base) = &files[1];
            let perms = fs::metadata(target).unwrap().permissions();
            let mut lock = None;
            match fault {
                "external" => fs::write(target, base.replace("base-2", "remote")).unwrap(),
                "split" => fs::write(target, base.replace("4,6", "14,6")).unwrap(),
                "readonly" => {
                    let mut p = perms.clone();
                    p.set_readonly(true);
                    fs::set_permissions(target, p).unwrap();
                }
                _ => {
                    lock = Some(
                        fs::OpenOptions::new()
                            .read(true)
                            .share_mode(1)
                            .open(target)
                            .unwrap(),
                    )
                }
            }
            let disk = || {
                files
                    .iter()
                    .map(|(file, _)| fs::read(file).unwrap())
                    .collect::<Vec<_>>()
            };
            let before = disk();
            let save = |cx: &mut gpui::VisualTestContext| {
                click(cx, "menu-label-文件");
                click(cx, "menu-command-全部保存");
            };
            if action == "closeAll" {
                click(cx, "confirm-save");
            } else {
                save(cx);
            }
            let after = disk();
            drop(lock);
            if fault == "readonly" {
                fs::set_permissions(target, perms).unwrap();
            }
            assert_eq!(before, after, "{action}-{fault}");
            let conflict = matches!(fault, "external" | "split");
            editor.read_with(cx, |v, cx| {
                assert_eq!(v.ws.tabs.len(), 3, "{action}-{fault} {}", v.status);
                assert!(
                    v.status
                        .contains(if conflict { "外部修改" } else { "替换" }),
                    "{action}-{fault} {}",
                    v.status
                );
                for (i, d) in v.ws.tabs.iter().enumerate() {
                    assert!(v.dirty_tab(i, cx));
                    assert_eq!(d.elements[0].attrs["text"], format!("edit-{}", i + 1));
                }
            });
            if editor.read_with(cx, |v, _| v.prompt.is_some()) {
                click(cx, "confirm-cancel");
            }
            if conflict {
                fs::write(target, base).unwrap();
            }
            save(cx);
            editor.read_with(cx, |v, cx| {
                assert_eq!(v.ws.tabs.len(), 3);
                for (i, (path, _)) in files.iter().enumerate() {
                    assert!(!v.dirty_tab(i, cx), "{}", v.status);
                    assert!(fs::read_to_string(path)
                        .unwrap()
                        .contains(&format!("text=\"edit-{}\"", i + 1)));
                }
            });
            println!("fault\t{action}-{fault}\t{}\tunchanged\tdirty:edit-1,dirty:edit-2,dirty:edit-3\tretry:3",if conflict {"conflict"}else{"replace"});
        }
    }
}

#[gpui::test]
#[ignore = "requires Builder UI"]
async fn batch_savepoint_window(cx: &mut gpui::TestAppContext) {
    use crate::workspace::tests::{replay_close_point, NESTED_XML};
    let proof = include_str!("../../../../../docs/parity/evidence/savepoints-official.tsv");
    let temp = tempfile::tempdir().unwrap();
    let assets = temp.path().join("assets/Builder");
    fs::create_dir_all(&assets).unwrap();
    let files = ["ImagePropsPanel", "TextPropsPanel", "GraphPropsPanel"]
        .map(|n| assets.join(format!("{n}.xml")));
    let ids = ["pstgu6v", "au3n2s", "au3n2t"];
    fs::write(assets.join("package.xml"),r#"<packageDescription id="2pshu6oi"><resources><component id="pstgu6v" name="ImagePropsPanel.xml" path="/"/><component id="au3n2s" name="TextPropsPanel.xml" path="/"/><component id="au3n2t" name="GraphPropsPanel.xml" path="/"/></resources></packageDescription>"#).unwrap();
    let setup = |case, stop, right| {
        fs::write(&files[0], NESTED_XML).unwrap();
        for file in &files[1..] {
            fs::write(file,r#"<component size="200,120"><displayList><text id="n17" name="label" xy="4,6" size="40,20" text="original"/></displayList></component>"#).unwrap();
        }
        let mut ws = Workspace::editor(fgui_model::Project::open(temp.path()).unwrap());
        for i in if right { [2, 0, 1] } else { [0, 1, 2] } {
            ws.open(ws.entries.iter().position(|e| e.id == ids[i]).unwrap())
                .unwrap();
            if i == 0 {
                replay_close_point(&mut ws, temp.path(), case, stop, proof);
            }
            if i == 1 {
                ws.select_only(0);
                ws.save("text", "batch-edited").unwrap();
            }
        }
        ws
    };
    let (editor, cx) = cx.add_window_view(|w, cx| Editor::new(setup("1", 7, false), w, cx));
    cx.simulate_resize(size(px(1500.), px(800.)));
    let click = |cx: &mut gpui::VisualTestContext, id: &'static str| {
        let pt = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"))
            .center();
        cx.simulate_mouse_move(pt, None, Modifiers::default());
        cx.simulate_click(pt, Modifiers::default());
        cx.run_until_parked();
    };
    let cases = [
        ("1", 7),
        ("2", 10),
        ("4", 10),
        ("5", 11),
        ("6", 9),
        ("8", 11),
        ("9", 15),
    ];
    let runs = cases
        .into_iter()
        .flat_map(|(case, stop)| {
            ["yes", "closeOthers", "closeRight", "saveAll"].map(|action| (case, stop, action))
        })
        .chain([("1", 7, "cancel")]);
    for (case, stop, choice) in runs {
        if (case, choice) != ("1", "yes") {
            editor.update_in(cx, |v, _, cx| {
                v.ws = setup(case, stop, choice == "closeRight");
                cx.notify();
            });
        }
        cx.run_until_parked();
        let snapshot = || {
            files.each_ref().map(|f| {
                (
                    fs::read(f).unwrap(),
                    fs::metadata(f).unwrap().modified().unwrap(),
                )
            })
        };
        let before = snapshot();
        let save = choice != "cancel";
        if choice == "saveAll" {
            click(cx, "menu-label-文件");
            click(cx, "menu-command-全部保存");
        } else {
            let tab = cx.debug_bounds("pointer-tab-au3n2t").unwrap().center();
            cx.simulate_mouse_move(tab, None, Modifiers::default());
            cx.simulate_mouse_down(tab, MouseButton::Right, Modifiers::default());
            cx.simulate_mouse_up(tab, MouseButton::Right, Modifiers::default());
            cx.run_until_parked();
            click(
                cx,
                match choice {
                    "closeOthers" => "context-close-others",
                    "closeRight" => "context-close-right",
                    _ => "context-close-all",
                },
            );
            assert!(cx.debug_bounds("close-document-au3n2s").is_some());
            assert!(cx.debug_bounds("close-document-pstgu6v").is_none());
            assert!(cx.debug_bounds("close-document-au3n2t").is_none());
            click(
                cx,
                if save {
                    "confirm-save"
                } else {
                    "confirm-cancel"
                },
            );
        }
        let states = editor.read_with(cx, |v, cx| {
            assert!(v.prompt.is_none());
            ids.map(|id| {
                match v
                    .ws
                    .tabs
                    .iter()
                    .position(|d| v.ws.entries[d.entry].id == id)
                {
                    None => "closed",
                    Some(i) if v.dirty_tab(i, cx) => "dirty",
                    Some(_) => "clean",
                }
            })
            .join(",")
        });
        assert_eq!(
            states,
            match choice {
                "saveAll" => "clean,clean,clean",
                "cancel" => "clean,dirty,clean",
                "yes" => "closed,closed,closed",
                _ => "closed,closed,clean",
            },
            "{case} {choice}"
        );
        let after = snapshot();
        assert_eq!(before[0], after[0]);
        assert_eq!(before[2], after[2]);
        assert_eq!(
            String::from_utf8_lossy(&after[1].0).contains("batch-edited"),
            save
        );
        if !save {
            assert_eq!(before, after);
        }
        let changes = [0, 1, 2].map(|i| {
            format!(
                "{}:{}",
                if before[i].0 == after[i].0 {
                    "same"
                } else {
                    "changed"
                },
                if before[i].1 == after[i].1 {
                    "same"
                } else {
                    "new"
                }
            )
        });
        let listed = if choice == "saveAll" {
            "-"
        } else {
            "TextPropsPanel"
        };
        println!(
            "batch\t{case}\t{choice}\tlist\t{listed}\t{states}\t{}",
            changes.join(",")
        );
    }
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn savepoint_close_window(cx: &mut gpui::TestAppContext) {
    for (key, case, stop) in [
        ("1", "1", 7),
        ("2", "2", 10),
        ("4", "4", 10),
        ("5", "5", 11),
        ("6", "6", 9),
        ("8", "8", 11),
        ("9", "9", 15),
        ("clean", "3", 5),
        ("dirty", "3", 6),
    ] {
        let (_dir, ws, path) = crate::workspace::tests::close_point_fixture(case, stop);
        let before = fs::read(&path).unwrap();
        let (editor, win) = cx.add_window_view(|window, cx| Editor::new(ws, window, cx));
        win.simulate_resize(size(px(1320.), px(800.)));
        win.run_until_parked();
        let dirty = editor.read_with(win, |v, cx| {
            assert_eq!(v.ws.tabs.len(), 1);
            v.dirty_tab(v.ws.active, cx)
        });
        let click = |win: &mut gpui::VisualTestContext, id: &'static str| {
            let point = win
                .debug_bounds(id)
                .unwrap_or_else(|| panic!("{key}: {id}"))
                .center();
            win.simulate_mouse_move(point, None, Modifiers::default());
            win.simulate_click(point, Modifiers::default());
            win.run_until_parked();
        };
        click(win, "menu-label-文件");
        click(win, "menu-command-关闭当前");
        let prompt = win.debug_bounds("confirm-cancel").is_some();
        assert_eq!(prompt, key == "dirty", "{key}");
        assert_eq!(dirty, prompt);
        assert_eq!(fs::read(&path).unwrap(), before);
        if prompt {
            assert!(
                win.debug_bounds("confirm-save").is_some()
                    && win.debug_bounds("confirm-discard").is_some()
            );
            click(win, "confirm-cancel");
        }
        let retained = editor.read_with(win, |v, cx| {
            assert!(v.prompt.is_none());
            if v.ws.doc().is_some() {
                assert!(v.dirty_tab(v.ws.active, cx));
            }
            v.ws.doc().is_some()
        });
        assert_eq!(retained, prompt);
        let same = fs::read(&path).unwrap() == before;
        assert!(same);
        println!("close-point\t{key}\t{dirty}\t{prompt}\t{retained}\t{same}");
    }
}

#[gpui::test]
#[ignore = "requires Builder UI"]
async fn document_confirm_window(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let assets = temp.path().join("assets/Builder");
    fs::create_dir_all(assets.join("inspectors")).unwrap();
    fs::write(assets.join("package.xml"),r#"<packageDescription id="2pshu6oi"><resources><component id="pstgu6v" name="ImagePropsPanel.xml" path="/inspectors/"/></resources></packageDescription>"#).unwrap();
    let path = assets.join("inspectors/ImagePropsPanel.xml");
    let source = r#"<component size="200,120"><displayList><text id="n71" name="label" xy="4,6" size="40,20" text="颜色"/></displayList></component>"#;
    fs::write(&path, source).unwrap();
    let project = fgui_model::Project::open(temp.path())
        .unwrap()
        .with_journal_dir(temp.path().join("logs"));
    let (editor, cx) = cx.add_window_view(|window, cx| {
        let mut v = Editor::new(Workspace::editor(project), window, cx);
        let i = v.ws.entries.iter().position(|e| e.id == "pstgu6v").unwrap();
        v.open_tab(i, cx);
        v
    });
    cx.simulate_resize(size(px(1320.), px(800.)));
    cx.run_until_parked();
    let click = |cx: &mut gpui::VisualTestContext, id: &'static str| {
        let p = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"))
            .center();
        cx.simulate_mouse_move(p, None, Modifiers::default());
        cx.simulate_click(p, Modifiers::default());
        cx.run_until_parked();
    };
    let file = |cx: &mut gpui::VisualTestContext, cmd: &'static str| {
        click(cx, "menu-label-文件");
        click(cx, cmd);
    };
    let dirty = |cx: &mut gpui::VisualTestContext| {
        editor.update_in(cx, |v, _, cx| {
            if v.ws.doc().is_none() {
                let i = v.ws.entries.iter().position(|e| e.id == "pstgu6v").unwrap();
                v.open_tab(i, cx);
            }
            v.ws.select_only(0);
            v.ws.save("text", "edit-local").unwrap();
            cx.notify();
        });
        cx.run_until_parked();
        assert_eq!(fs::read_to_string(&path).unwrap(), source);
    };
    let check =
        |cx: &mut gpui::VisualTestContext, stage: &str, want: Option<(&str, bool)>, disk: &str| {
            let actual = editor.read_with(cx, |v, cx| {
                assert!(v.prompt.is_none(), "{stage}: {}", v.status);
                v.ws.doc().map(|doc| {
                    (
                        doc.elements[0].attrs["text"].clone(),
                        v.dirty_tab(v.ws.active, cx),
                    )
                })
            });
            assert_eq!(actual, want.map(|(t, d)| (t.to_string(), d)), "{stage}");
            let xml = fs::read_to_string(&path).unwrap();
            assert!(xml.contains(&format!("text=\"{disk}\"")), "{stage}: {xml}");
            println!(
                "DOCUMENT\t{stage}\t{}\t{}\t{}\t{disk}",
                actual.is_some(),
                actual
                    .as_ref()
                    .map_or("nil".to_string(), |(_, d)| d.to_string()),
                actual.as_ref().map_or("nil", |(t, _)| t.as_str())
            );
        };
    dirty(cx);
    file(cx, "menu-command-关闭当前");
    click(cx, "confirm-cancel");
    check(cx, "btnCancel", Some(("edit-local", true)), "颜色");
    file(cx, "menu-command-关闭当前");
    click(cx, "confirm-discard");
    check(cx, "btnNo", None, "颜色");
    dirty(cx);
    file(cx, "menu-command-还原文件");
    click(cx, "confirm-cancel");
    check(cx, "revert-cancel", Some(("edit-local", true)), "颜色");
    file(cx, "menu-command-还原文件");
    click(cx, "confirm-discard");
    check(cx, "revert", Some(("颜色", false)), "颜色");
    dirty(cx);
    fs::write(&path, "<broken").unwrap();
    file(cx, "menu-command-还原文件");
    click(cx, "confirm-discard");
    assert_eq!(fs::read_to_string(&path).unwrap(), "<broken");
    editor.read_with(cx, |v, cx| {
        assert!(v.dirty_tab(v.ws.active, cx));
        assert_eq!(v.ws.doc().unwrap().elements[0].attrs["text"], "edit-local");
    });
    fs::write(&path, source.replace("颜色", "remote")).unwrap();
    file(cx, "menu-command-关闭当前");
    click(cx, "confirm-save");
    check(cx, "save-conflict", Some(("edit-local", true)), "remote");
    fs::write(&path, source).unwrap();
    file(cx, "menu-command-关闭当前");
    click(cx, "confirm-save");
    check(cx, "btnYes", None, "edit-local");
}

#[gpui::test]
#[ignore = "requires Builder UI"]
async fn separate_publish_window(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let (editor, cx) = overlap_fixture(&temp, cx);
    editor.update_in(cx, |v, window, cx| v.project_action("发布设置", window, cx));
    cx.run_until_parked();
    for key in ["publish-incremental", "publish-remember"] {
        let mode = cx.debug_bounds(key).expect("publish control missing");
        cx.simulate_click(mode.center(), Modifiers::default());
        cx.run_until_parked();
    }
    let saved = fs::read_to_string(temp.path().join(".rea-publish-options")).unwrap();
    assert!(saved.contains("output=incremental"));
    let mode = cx
        .debug_bounds("publish-branches")
        .expect("branch mode missing");
    cx.simulate_click(mode.center(), Modifiers::default());
    cx.run_until_parked();
    let remember = cx
        .debug_bounds("publish-remember")
        .expect("save options missing");
    cx.simulate_click(remember.center(), Modifiers::default());
    cx.run_until_parked();
    let saved = fs::read_to_string(temp.path().join(".rea-publish-options")).unwrap();
    assert!(saved.contains("branches=separate"));
    assert!(!saved.contains("output=incremental"));
}

#[gpui::test]
#[ignore = "requires Builder UI"]
async fn isolation_window(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let (editor, cx) = overlap_fixture(&temp, cx);
    let file = temp.path().join("assets/Basic/A.xml");
    let original = fs::read(&file).unwrap();
    editor.update_in(cx, |v, window, cx| {
        let row =
            v.ws.doc()
                .unwrap()
                .elements
                .iter()
                .position(|e| e.id == "g")
                .unwrap();
        v.ws.select_only(row);
        window.focus(&v.canvas_focus);
        cx.notify();
    });
    cx.run_until_parked();
    let key = |cx: &mut gpui::VisualTestContext, k: &str| {
        cx.simulate_keystrokes(k);
        cx.run_until_parked();
    };
    key(cx, "i");
    let check = |cx: &mut gpui::VisualTestContext, hidden: bool| {
        editor.read_with(cx, |v, _| {
            let doc = v.ws.doc().unwrap();
            assert!(doc.isolated(), "{}", v.status);
            assert_eq!(doc.isolation_hidden(), hidden);
            let hits = &v.preview.stage.hits;
            assert!(hits.rect(0).is_none() && hits.rect(4).is_none());
            assert!(hits.rect(2).is_some() && hits.rect(3).is_some());
            assert_eq!(doc.hit_rows(hits, [40., 40.]).len(), 1);
            assert!(!v.ws.any_dirty());
        })
    };
    check(cx, false);
    // Sample outside the group: a white object should dim before disappearing into the backdrop.
    let sample = |cx: &mut gpui::VisualTestContext| {
        editor.update_in(cx, |v, _, _| {
            let doc = v.ws.doc().unwrap();
            let frame = v
                .preview
                .renderer
                .render_pages(&v.ws.project, "Basic", "a1", &[], &doc.pages)
                .unwrap();
            frame.pixels.get_pixel(84, 64).0[0]
        })
    };
    let faded = sample(cx);
    key(cx, "shift-i");
    check(cx, true);
    let hidden = sample(cx);
    assert!(
        hidden < faded && faded < 255,
        "hidden={hidden} faded={faded}"
    );
    editor.update_in(cx, |v, _, cx| {
        v.ws.nudge([4, 0]).unwrap();
        assert!(v.ws.any_dirty());
        cx.notify();
    });
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        assert_eq!(v.preview.stage.hits.rect(2).unwrap()[0], 24);
        assert!(v.preview.stage.hits.rect(4).is_none());
    });
    editor.update_in(cx, |v, _, cx| v.history(false, cx));
    cx.run_until_parked();
    check(cx, true);
    let outside = editor.read_with(cx, |v, _| {
        v.preview.stage.transform().rect([85., 65., 0., 0.]).origin
    });
    cx.simulate_click(outside, Modifiers::default());
    cx.run_until_parked();
    check(cx, true);
    key(cx, "ctrl-a");
    editor.read_with(cx, |v, _| assert_eq!(v.ws.doc().unwrap().selection(), [1]));
    key(cx, "escape");
    editor.read_with(cx, |v, _| {
        assert!(!v.ws.doc().unwrap().isolated());
        assert!(v.preview.stage.hits.rect(4).is_some());
        assert!(!v.ws.any_dirty());
    });
    editor.update_in(cx, |v, _, cx| {
        v.ws.select_only(0);
        v.ws.toggle_selection(4);
        cx.notify();
    });
    cx.run_until_parked();
    key(cx, "shift-i");
    editor.read_with(cx, |v, _| {
        let h = &v.preview.stage.hits;
        assert!(h.rect(0).is_some() && h.rect(4).is_some() && h.rect(3).is_none());
    });
    key(cx, "i");
    assert_eq!(sample(cx), 255);
    assert_eq!(fs::read(file).unwrap(), original);
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn overlap_window(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let (editor, cx) = overlap_fixture(&temp, cx);
    let at = editor.read_with(cx, |v, _| {
        v.preview.stage.transform().rect([40., 40., 0., 0.]).origin
    });
    let alt = Modifiers {
        alt: true,
        ..Default::default()
    };
    let cycle = Modifiers {
        control: true,
        ..alt
    };
    for (m, id) in [
        (Modifiers::default(), "top"),
        (cycle, "g"),
        (cycle, "base"),
        (cycle, "top"),
    ] {
        cx.simulate_click(at, m);
        cx.run_until_parked();
        editor.read_with(cx, |v, _| {
            let d = v.ws.doc().unwrap();
            assert_eq!(d.elements[d.node].id, id, "{}", v.status);
            assert!(!v.ws.any_dirty());
        });
    }
    let menu = |cx: &mut gpui::VisualTestContext, pos, mods| {
        cx.simulate_mouse_move(pos, None, mods);
        cx.simulate_mouse_down(pos, MouseButton::Right, mods);
        cx.simulate_mouse_up(pos, MouseButton::Right, mods);
        cx.run_until_parked();
    };
    menu(cx, at, alt);
    editor.read_with(cx, |v, _| {
        let d = v.ws.doc().unwrap();
        let rows = d.hit_rows(&v.preview.stage.hits, [40., 40.]);
        assert_eq!(
            rows.iter()
                .map(|&i| d.elements[i].id.as_str())
                .collect::<Vec<_>>(),
            ["top", "g", "base"]
        );
    });
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        assert!(v.popup.is_none());
        let d = v.ws.doc().unwrap();
        assert_eq!(d.elements[d.node].id, "top");
    });
    menu(cx, at, alt);
    let item = cx
        .debug_bounds("overlap-0")
        .expect("base candidate")
        .center();
    cx.simulate_click(item, Modifiers::default());
    cx.run_until_parked();
    let scale = editor.read_with(cx, |v, _| {
        assert_eq!(v.ws.doc().unwrap().node, 0);
        v.preview.stage.transform().scale
    });
    let layer = cx.debug_bounds("layer-0").expect("layer").center();
    menu(cx, layer, Modifiers::default());
    let command = cx.debug_bounds("context-center").expect("locate").center();
    cx.simulate_click(command, Modifiers::default());
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        let s = &v.preview.stage;
        let t = s.transform();
        assert_eq!(t.scale, scale);
        let pt = t.local(coords(s.bounds.get().center()));
        assert!(
            (pt[0] - 50.).abs() < 0.1 && (pt[1] - 40.).abs() < 0.1,
            "{pt:?} {}",
            v.status
        );
        assert!(!v.ws.any_dirty());
    });
    editor.update_in(cx, |v, window, cx| {
        let row =
            v.ws.doc()
                .unwrap()
                .elements
                .iter()
                .position(|e| e.id == "g")
                .unwrap();
        v.enter_group(row, window, cx);
    });
    cx.run_until_parked();
    let at = editor.read_with(cx, |v, _| {
        let s = &v.preview.stage;
        let d = v.ws.doc().unwrap();
        let rows = d.hit_rows(&s.hits, [40., 40.]);
        assert_eq!(
            rows.iter()
                .map(|&i| d.elements[i].id.as_str())
                .collect::<Vec<_>>(),
            ["b", "a"]
        );
        s.transform().rect([40., 40., 0., 0.]).origin
    });
    cx.simulate_click(at, Modifiers::default());
    cx.run_until_parked();
    cx.simulate_click(at, cycle);
    cx.run_until_parked();
    cx.simulate_keystrokes("f");
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        let d = v.ws.doc().unwrap();
        assert_eq!(d.elements[d.node].id, "a");
        let s = &v.preview.stage;
        let t = s.transform();
        assert_eq!(t.scale, scale);
        let pt = t.local(coords(s.bounds.get().center()));
        assert!(
            (pt[0] - 40.).abs() < 0.1 && (pt[1] - 40.).abs() < 0.1,
            "{pt:?} {}",
            v.status
        );
        assert!(!v.ws.any_dirty());
    });
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn library_rail_window(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let assets = temp.path().join("assets/Basic");
    fs::create_dir_all(&assets).unwrap();
    let mut xml = String::from(r#"<packageDescription id="abcdefgh"><resources>"#);
    for id in 0..60 {
        let name = format!("Item{id}.xml");
        fs::write(
            assets.join(&name),
            r#"<component size="80,80"><displayList/></component>"#,
        )
        .unwrap();
        xml.push_str(&format!(
            r#"<component id="c{id}" name="{name}" path="/"/>"#
        ));
    }
    xml.push_str("</resources></packageDescription>");
    fs::write(assets.join("package.xml"), xml).unwrap();
    let project = fgui_model::Project::open(temp.path())
        .unwrap()
        .with_journal_dir(temp.path().join("logs"));
    let (editor, cx) =
        cx.add_window_view(|window, cx| Editor::new(Workspace::new(project), window, cx));
    cx.simulate_resize(size(px(1320.), px(800.)));
    cx.run_until_parked();
    for split in [false, true] {
        editor.update_in(cx, |v, _, cx| {
            v.ws.set_split_library(split);
            v.reveal_resource(0, cx);
        });
        cx.run_until_parked();
        let handle = editor.read_with(cx, |v, _| {
            let scroll = if split {
                &v.file_scroll
            } else {
                &v.library_scroll
            };
            scroll.0.borrow().base_handle.clone()
        });
        let bounds = handle.bounds();
        let max = handle.max_offset().height;
        assert!(max > px(0.));
        let from = point(bounds.right() + px(6.), bounds.top() + px(6.));
        let bottom = point(from.x, bounds.bottom() - px(6.));
        cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::default());
        cx.run_until_parked();
        cx.simulate_mouse_move(
            bounds.center(),
            Some(MouseButton::Left),
            Modifiers::default(),
        );
        cx.run_until_parked();
        assert!(
            handle.offset().y < px(0.) && handle.offset().y > -max,
            "{split} {:?} {max:?}",
            handle.offset()
        );
        cx.simulate_mouse_up(bottom, MouseButton::Left, Modifiers::default());
        cx.run_until_parked();
        assert_eq!(handle.offset().y, -max);
        cx.simulate_click(from, Modifiers::default());
        cx.run_until_parked();
        assert!(handle.offset().y > -max);
        editor.read_with(cx, |v, _| {
            assert_eq!(v.project_tools.selected, Some(0));
            assert!(!v.ws.any_dirty());
        });
    }
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn nine_preset_management_window(cx: &mut gpui::TestAppContext) {
    use crate::workspace::{NineLibrary, NinePreset};
    let temp = tempfile::tempdir().unwrap();
    let assets = temp.path().join("assets/Basic");
    fs::create_dir_all(&assets).unwrap();
    let manifest = r#"<packageDescription id="abcdefgh"><resources><image id="a" name="a.png" path="/"/></resources></packageDescription>"#;
    fs::write(assets.join("package.xml"), manifest).unwrap();
    image::RgbaImage::new(30, 16)
        .save(assets.join("a.png"))
        .unwrap();
    let path = temp.path().join("foreign.json");
    fs::write(&path,r#"{"format":"rea.nine.v1","name":"frame","mode":"relative","insets":[2,3,4,1],"reference":[10,8]}"#).unwrap();
    let project = fgui_model::Project::open(temp.path())
        .unwrap()
        .with_journal_dir(temp.path().join("logs"));
    let (editor, cx) = cx.add_window_view(|w, cx| {
        let mut s = Editor::new(Workspace::editor(project), w, cx);
        s.project_tools.selected = Some(0);
        s.project_action("图片缩放", w, cx);
        s.value.update(cx, |v, cx| v.set("3,2,22,12".into(), cx));
        s
    });
    cx.simulate_resize(size(px(1320.), px(800.)));
    cx.run_until_parked();
    let click = |cx: &mut gpui::VisualTestContext, id: &'static str| {
        let at = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"))
            .center();
        cx.simulate_click(at, Modifiers::default());
        cx.run_until_parked();
    };
    let library = |cx: &mut gpui::VisualTestContext| {
        editor.read_with(cx, |s, _| NineLibrary::load(&s.ws).unwrap())
    };
    let rename = |cx: &mut gpui::VisualTestContext, name: &str| {
        editor.update_in(cx, |s, _, cx| {
            s.nine_review_name()
                .update(cx, |v, cx| v.set(name.into(), cx))
        });
        cx.run_until_parked();
    };
    let import = |cx: &mut gpui::VisualTestContext| {
        editor.update_in(cx, |s, _, cx| s.nine_import_path(&path, cx));
        cx.run_until_parked();
    };
    click(cx, "nine-library");
    import(cx);
    click(cx, "nine-review-cancel");
    assert!(library(cx).0.is_empty());
    import(cx);
    click(cx, "nine-confirm");
    let mut stale = library(cx);
    let source = stale.0["frame"];
    assert_eq!(source.grid([30, 16]), Ok([6, 6, 12, 8]));
    import(cx);
    click(cx, "nine-confirm");
    assert_eq!(library(cx).0.len(), 1);
    rename(cx, "second");
    click(cx, "nine-confirm");
    assert_eq!(library(cx).0.len(), 2);
    editor.read_with(cx, |s, _| {
        assert!(stale.change(&s.ws, Some("frame"), None).is_err())
    });
    click(cx, "nine-rename-1");
    rename(cx, "third");
    click(cx, "nine-confirm");
    assert_eq!(library(cx).0["third"], source);
    click(cx, "nine-replace-1");
    click(cx, "nine-confirm");
    assert_eq!(
        library(cx).0["third"],
        NinePreset {
            insets: [3, 2, 5, 2],
            reference: None
        }
    );
    click(cx, "nine-delete-1");
    click(cx, "nine-review-cancel");
    assert!(library(cx).0.contains_key("third"));
    click(cx, "nine-delete-1");
    click(cx, "nine-confirm");
    assert_eq!(library(cx).0.len(), 1);
    click(cx, "nine-load-0");
    editor.read_with(cx, |s, cx| {
        assert_eq!(s.value.read(cx).content.as_ref(), "6,6,12,8")
    });
    assert_eq!(
        fs::read_to_string(assets.join("package.xml")).unwrap(),
        manifest
    );
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn grid_bulk_migration_window(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let assets = temp.path().join("assets/Basic");
    fs::create_dir_all(&assets).unwrap();
    let registry = assets.join("package.xml");
    let original = r#"<packageDescription id="abcdefgh"><resources><image id="a" name="a.png" path="/"/><image id="b" name="b.png" path="/"/><image id="c" name="c.png" path="/" scale="9grid" scale9grid="2,2,12,12"/><image id="d" name="d.png" path="/"/></resources></packageDescription>"#;
    fs::write(&registry, original).unwrap();

    for (i, name) in ["a.png", "b.png", "c.png", "d.png"].into_iter().enumerate() {
        image::RgbaImage::from_fn(16, 16, |x, y| {
            image::Rgba([
                if i > 0 && x == 2 && y == 8 { 255 } else { 0 },
                30,
                70,
                if i >= 2 && y == 2 && x == 8 { 0 } else { 255 },
            ])
        })
        .save(assets.join(name))
        .unwrap();
    }
    let project = fgui_model::Project::open(temp.path())
        .unwrap()
        .with_journal_dir(temp.path().join("logs"));
    let (editor, cx) =
        cx.add_window_view(|window, cx| Editor::new(Workspace::editor(project), window, cx));
    cx.simulate_resize(size(px(1320.), px(800.)));
    cx.run_until_parked();
    let click = |cx: &mut gpui::VisualTestContext, id: &'static str| {
        let pt = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"))
            .center();
        cx.simulate_click(pt, Modifiers::default());
        cx.run_until_parked();
    };

    editor.update_in(cx, |s, w, cx| s.begin_grids(vec![0, 1, 2, 3], w, cx));
    cx.run_until_parked();

    let changes =
        |cx: &mut gpui::VisualTestContext| editor.read_with(cx, |s, cx| s.grid_changes(cx));

    click(cx, "grid-mark-3");
    click(cx, "grid-adjust-1");
    editor.update_in(cx, |s, _, cx| {
        s.value.update(cx, |v, cx| v.set("3,3,7,7".into(), cx))
    });
    cx.run_until_parked();
    click(cx, "apply-library-input");

    click(cx, "grids-stash");
    click(cx, "grids-cancel");
    for (file, width, height, alpha) in [
        ("a.png", 32, 32, 255),
        ("b.png", 32, 32, 255),
        ("c.png", 32, 24, 255),
        ("d.png", 32, 32, 0),
    ] {
        image::RgbaImage::from_pixel(width, height, image::Rgba([8, 20, 30, alpha]))
            .save(assets.join(file))
            .unwrap();
    }
    click(cx, "grid-drafts");
    click(cx, "resolve-draft-0");
    click(cx, "migration-assess");
    let stats =
        |cx: &mut gpui::VisualTestContext| editor.read_with(cx, |s, _| s.migration_counts());
    assert_eq!(stats(cx), (1, 3, 0));
    click(cx, "migration-filter");
    click(cx, "migrate-1");
    click(cx, "migrate-use-0");
    assert_eq!(stats(cx), (1, 2, 1));
    click(cx, "migration-filter");
    click(cx, "migration-assess");
    click(cx, "migration-accept");
    assert_eq!(stats(cx), (0, 2, 2));
    click(cx, "recover-apply");
    assert_eq!(changes(cx), vec![(0, [4, 4, 24, 24]), (1, [3, 3, 23, 23])]);
    click(cx, "grids-undo");
    assert_ne!(changes(cx)[0].1, [4, 4, 24, 24]);
    click(cx, "grids-cancel");
    assert_eq!(fs::read_to_string(&registry).unwrap(), original);
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn grid_migration_window(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let assets = temp.path().join("assets/Basic");
    fs::create_dir_all(&assets).unwrap();
    let registry = assets.join("package.xml");
    let original = r#"<packageDescription id="abcdefgh"><resources><image id="a" name="a.png" path="/"/><image id="b" name="b.png" path="/"/><image id="c" name="c.png" path="/" scale="9grid" scale9grid="2,2,12,12"/><image id="d" name="d.png" path="/"/></resources></packageDescription>"#;
    fs::write(&registry, original).unwrap();

    for (i, name) in ["a.png", "b.png", "c.png", "d.png"].into_iter().enumerate() {
        image::RgbaImage::from_fn(16, 16, |x, y| {
            image::Rgba([
                if i > 0 && x == 2 && y == 8 { 255 } else { 0 },
                30,
                70,
                if i >= 2 && y == 2 && x == 8 { 0 } else { 255 },
            ])
        })
        .save(assets.join(name))
        .unwrap();
    }
    let project = fgui_model::Project::open(temp.path())
        .unwrap()
        .with_journal_dir(temp.path().join("logs"));
    let (editor, cx) =
        cx.add_window_view(|window, cx| Editor::new(Workspace::editor(project), window, cx));
    cx.simulate_resize(size(px(1320.), px(800.)));
    cx.run_until_parked();
    let click = |cx: &mut gpui::VisualTestContext, id: &'static str| {
        let pt = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"))
            .center();
        cx.simulate_click(pt, Modifiers::default());
        cx.run_until_parked();
    };

    editor.update_in(cx, |s, w, cx| s.begin_grids(vec![0, 1, 2, 3], w, cx));
    cx.run_until_parked();

    let changes =
        |cx: &mut gpui::VisualTestContext| editor.read_with(cx, |s, cx| s.grid_changes(cx));

    click(cx, "grid-mark-3");
    click(cx, "grid-adjust-1");
    editor.update_in(cx, |s, _, cx| {
        s.value.update(cx, |v, cx| v.set("3,3,7,7".into(), cx))
    });
    cx.run_until_parked();
    click(cx, "apply-library-input");
    let expected = changes(cx);
    click(cx, "grids-stash");
    click(cx, "grids-cancel");

    let image = assets.join("b.png");
    let bytes = fs::read(&image).unwrap();
    let open = |cx: &mut gpui::VisualTestContext| {
        click(cx, "grid-drafts");
        click(cx, "resolve-draft-0");
        click(cx, "migrate-1");
    };
    image::RgbaImage::from_pixel(32, 24, image::Rgba([7, 20, 33, 255]))
        .save(&image)
        .unwrap();
    open(cx);
    assert!(cx.debug_bounds("migration-preview-1-3").is_some());
    click(cx, "migrate-back");
    click(cx, "migrate-1");
    click(cx, "migrate-use-0");
    click(cx, "recover-apply");
    assert_eq!(changes(cx)[1], (1, [3, 3, 23, 15]));
    click(cx, "grids-cancel");
    open(cx);
    click(cx, "migrate-use-1");
    click(cx, "recover-apply");
    assert_eq!(changes(cx)[1], (1, [6, 5, 14, 10]));
    click(cx, "grids-cancel");
    image::RgbaImage::from_pixel(8, 8, image::Rgba([7, 20, 33, 255]))
        .save(&image)
        .unwrap();
    open(cx);
    click(cx, "migrate-use-2");
    click(cx, "recover-apply");
    assert_eq!(changes(cx)[1].1[2..], [1, 1]);
    click(cx, "grids-cancel");
    fs::write(&image, bytes).unwrap();
    click(cx, "grid-drafts");
    click(cx, "grid-resume-task-0");
    assert_eq!(changes(cx), expected);
    assert_eq!(fs::read_to_string(&registry).unwrap(), original);
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn grid_draft_partial_window(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let assets = temp.path().join("assets/Basic");
    fs::create_dir_all(&assets).unwrap();
    let registry = assets.join("package.xml");
    let original = r#"<packageDescription id="abcdefgh"><resources><image id="a" name="a.png" path="/"/><image id="b" name="b.png" path="/"/><image id="c" name="c.png" path="/" scale="9grid" scale9grid="2,2,12,12"/><image id="d" name="d.png" path="/"/></resources></packageDescription>"#;
    fs::write(&registry, original).unwrap();

    for (i, name) in ["a.png", "b.png", "c.png", "d.png"].into_iter().enumerate() {
        image::RgbaImage::from_fn(16, 16, |x, y| {
            image::Rgba([
                if i > 0 && x == 2 && y == 8 { 255 } else { 0 },
                30,
                70,
                if i >= 2 && y == 2 && x == 8 { 0 } else { 255 },
            ])
        })
        .save(assets.join(name))
        .unwrap();
    }
    let project = fgui_model::Project::open(temp.path())
        .unwrap()
        .with_journal_dir(temp.path().join("logs"));
    let (editor, cx) =
        cx.add_window_view(|window, cx| Editor::new(Workspace::editor(project), window, cx));
    cx.simulate_resize(size(px(1320.), px(800.)));
    cx.run_until_parked();
    let click = |cx: &mut gpui::VisualTestContext, id: &'static str| {
        let pt = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"))
            .center();
        cx.simulate_click(pt, Modifiers::default());
        cx.run_until_parked();
    };

    editor.update_in(cx, |s, w, cx| s.begin_grids(vec![0, 1, 2, 3], w, cx));
    cx.run_until_parked();

    let changes =
        |cx: &mut gpui::VisualTestContext| editor.read_with(cx, |s, cx| s.grid_changes(cx));

    click(cx, "grid-mark-3");
    click(cx, "grid-adjust-1");
    editor.update_in(cx, |s, _, cx| {
        s.value.update(cx, |v, cx| v.set("3,3,7,7".into(), cx))
    });
    cx.run_until_parked();
    click(cx, "apply-library-input");
    let expected = changes(cx);
    click(cx, "grids-stash");
    click(cx, "grids-cancel");

    let image = assets.join("b.png");
    let bytes = fs::read(&image).unwrap();
    image::RgbaImage::new(16, 16).save(&image).unwrap();
    let open = |cx: &mut gpui::VisualTestContext| {
        editor.update_in(cx, |s, _, cx| {
            let project = fgui_model::Project::open(temp.path())
                .unwrap()
                .with_journal_dir(temp.path().join("logs"));
            s.ws = Workspace::editor(project);
            cx.notify();
        });
        cx.run_until_parked();
        click(cx, "grid-drafts");
        click(cx, "resolve-draft-0");
    };
    open(cx);
    click(cx, "recover-back");
    click(cx, "resolve-draft-0");
    click(cx, "recover-apply");
    assert_eq!(changes(cx), vec![(0, [2, 2, 12, 12])]);
    click(cx, "grids-cancel");
    open(cx);
    click(cx, "recover-item-1");
    fs::write(&image, &bytes).unwrap();
    click(cx, "recover-apply");
    assert!(changes(cx).is_empty());
    editor.read_with(cx, |s, _| assert!(s.checkpoint_message().contains("源图")));
    click(cx, "grids-cancel");
    image::RgbaImage::new(16, 16).save(&image).unwrap();
    open(cx);
    click(cx, "recover-item-1");
    click(cx, "recover-apply");
    assert_eq!(changes(cx), expected);
    click(cx, "grids-undo");
    assert_ne!(changes(cx), expected);
    click(cx, "grids-cancel");
    fs::write(&image, bytes).unwrap();
    let altered = original
        .replace(r#"<image id="d" name="d.png" path="/"/>"#, " ")
        .replace("a.png", "moved.png");
    fs::copy(assets.join("a.png"), assets.join("moved.png")).unwrap();
    fs::write(&registry, &altered).unwrap();
    open(cx);
    click(cx, "recover-item-0");
    click(cx, "recover-apply");
    // The resource tree resorts moved.png after b.png; changes must still target the saved IDs.
    editor.read_with(cx, |s, cx| {
        let ids = s
            .grid_changes(cx)
            .into_iter()
            .map(|(i, g)| (s.ws.entries[i].id.clone(), g))
            .collect::<Vec<_>>();
        assert_eq!(
            ids,
            vec![
                ("a".to_owned(), [2, 2, 12, 12]),
                ("b".to_owned(), [3, 3, 7, 7])
            ]
        );
    });
    assert_eq!(fs::read_to_string(&registry).unwrap(), altered);
    click(cx, "grids-cancel");
    fs::write(&registry, original).unwrap();
    editor.update_in(cx, |s, _, cx| {
        let project = fgui_model::Project::open(temp.path())
            .unwrap()
            .with_journal_dir(temp.path().join("logs"));
        s.ws = Workspace::editor(project);
        cx.notify();
    });
    cx.run_until_parked();
    click(cx, "grid-drafts");
    click(cx, "grid-resume-task-0");
    assert_eq!(changes(cx), expected);
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn grid_draft_manager_window(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let assets = temp.path().join("assets/Basic");
    fs::create_dir_all(&assets).unwrap();
    let registry = assets.join("package.xml");
    let original = r#"<packageDescription id="abcdefgh"><resources><image id="a" name="a.png" path="/"/><image id="b" name="b.png" path="/"/><image id="c" name="c.png" path="/" scale="9grid" scale9grid="2,2,12,12"/><image id="d" name="d.png" path="/"/></resources></packageDescription>"#;
    fs::write(&registry, original).unwrap();

    for (i, name) in ["a.png", "b.png", "c.png", "d.png"].into_iter().enumerate() {
        image::RgbaImage::from_fn(16, 16, |x, y| {
            image::Rgba([
                if i > 0 && x == 2 && y == 8 { 255 } else { 0 },
                30,
                70,
                if i >= 2 && y == 2 && x == 8 { 0 } else { 255 },
            ])
        })
        .save(assets.join(name))
        .unwrap();
    }
    let project = fgui_model::Project::open(temp.path())
        .unwrap()
        .with_journal_dir(temp.path().join("logs"));
    let (editor, cx) =
        cx.add_window_view(|window, cx| Editor::new(Workspace::editor(project), window, cx));
    cx.simulate_resize(size(px(1320.), px(800.)));
    cx.run_until_parked();
    let click = |cx: &mut gpui::VisualTestContext, id: &'static str| {
        let pt = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"))
            .center();
        cx.simulate_click(pt, Modifiers::default());
        cx.run_until_parked();
    };

    editor.update_in(cx, |s, w, cx| s.begin_grids(vec![0, 1, 2, 3], w, cx));
    cx.run_until_parked();

    let changes =
        |cx: &mut gpui::VisualTestContext| editor.read_with(cx, |s, cx| s.grid_changes(cx));

    click(cx, "grid-mark-3");
    click(cx, "grid-adjust-1");
    editor.update_in(cx, |s, _, cx| {
        s.value.update(cx, |v, cx| v.set("3,3,7,7".into(), cx))
    });
    cx.run_until_parked();
    click(cx, "apply-library-input");
    let expected = changes(cx);
    click(cx, "grids-stash");
    click(cx, "grids-cancel");
    let reopen = |cx: &mut gpui::VisualTestContext, logs: &str| {
        editor.update_in(cx, |s, _, cx| {
            let project = fgui_model::Project::open(temp.path())
                .unwrap()
                .with_journal_dir(temp.path().join(logs));
            s.ws = Workspace::editor(project);
            cx.notify();
        });
        cx.run_until_parked();
        click(cx, "grid-drafts");
    };
    reopen(cx, "logs");
    let info = |cx: &mut gpui::VisualTestContext| editor.read_with(cx, |s, _| s.grid_task_info());
    let tasks = info(cx);
    assert_eq!(tasks.len(), 1);
    assert!(tasks[0].0.contains("已勾选 3 张") && tasks[0].0.contains("已微调 1 张"));
    assert_eq!(tasks[0].1, None);
    click(cx, "grid-resume-task-0");
    assert_eq!(changes(cx), expected);
    click(cx, "grids-undo");
    assert_ne!(changes(cx), expected);
    click(cx, "grids-cancel");
    reopen(cx, "logs");
    let path = assets.join("b.png");
    let bytes = fs::read(&path).unwrap();
    image::RgbaImage::new(16, 16).save(&path).unwrap();
    click(cx, "grid-drafts-refresh");
    assert!(info(cx)[0].1.as_deref().unwrap().contains("源图"));
    fs::write(path, bytes).unwrap();
    fs::write(&registry, format!("{original}\n")).unwrap();
    click(cx, "grid-drafts-refresh");
    assert!(info(cx)[0].1.as_deref().unwrap().contains("清单"));
    fs::write(&registry, original).unwrap();
    click(cx, "grid-drafts-refresh");
    assert_eq!(info(cx)[0].1, None);
    click(cx, "grid-drafts-back");
    reopen(cx, "other-logs");
    assert!(info(cx).is_empty());
    assert_eq!(fs::read_to_string(&registry).unwrap(), original);
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn batch_grid_draft_window(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let assets = temp.path().join("assets/Basic");
    fs::create_dir_all(&assets).unwrap();
    let registry = assets.join("package.xml");
    let original = r#"<packageDescription id="abcdefgh"><resources><image id="a" name="a.png" path="/"/><image id="b" name="b.png" path="/"/><image id="c" name="c.png" path="/" scale="9grid" scale9grid="2,2,12,12"/><image id="d" name="d.png" path="/"/></resources></packageDescription>"#;
    fs::write(&registry, original).unwrap();

    for (i, name) in ["a.png", "b.png", "c.png", "d.png"].into_iter().enumerate() {
        image::RgbaImage::from_fn(16, 16, |x, y| {
            image::Rgba([
                if i > 0 && x == 2 && y == 8 { 255 } else { 0 },
                30,
                70,
                if i >= 2 && y == 2 && x == 8 { 0 } else { 255 },
            ])
        })
        .save(assets.join(name))
        .unwrap();
    }
    let project = fgui_model::Project::open(temp.path())
        .unwrap()
        .with_journal_dir(temp.path().join("logs"));
    let (editor, cx) =
        cx.add_window_view(|window, cx| Editor::new(Workspace::editor(project), window, cx));
    cx.simulate_resize(size(px(1320.), px(800.)));
    cx.run_until_parked();
    let click = |cx: &mut gpui::VisualTestContext, id: &'static str| {
        let pt = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"))
            .center();
        cx.simulate_click(pt, Modifiers::default());
        cx.run_until_parked();
    };

    editor.update_in(cx, |s, w, cx| s.begin_grids(vec![0, 1, 2, 3], w, cx));
    cx.run_until_parked();

    let changes =
        |cx: &mut gpui::VisualTestContext| editor.read_with(cx, |s, cx| s.grid_changes(cx));

    let reopen = |cx: &mut gpui::VisualTestContext| {
        editor.update_in(cx, |s, w, cx| {
            let project = fgui_model::Project::open(temp.path())
                .unwrap()
                .with_journal_dir(temp.path().join("logs"));
            s.ws = Workspace::editor(project);
            s.begin_grids(vec![3, 2, 1, 0], w, cx);
        });
        cx.run_until_parked();
    };
    click(cx, "grid-mark-3");
    click(cx, "grids-true");
    click(cx, "grid-adjust-1");
    editor.update_in(cx, |s, _, cx| {
        s.value.update(cx, |v, cx| v.set("3,3,7,7".into(), cx))
    });
    cx.run_until_parked();
    click(cx, "apply-library-input");
    let mut expected = changes(cx);
    expected.reverse();
    click(cx, "grids-stash");
    editor.read_with(cx, |s, _| {
        assert!(
            s.checkpoint_message().contains("已暂存"),
            "{}",
            s.checkpoint_message()
        )
    });
    click(cx, "grids-cancel");
    reopen(cx);
    let initial = changes(cx);
    assert_ne!(initial, expected);
    click(cx, "grids-stash");
    click(cx, "grids-stash-cancel");
    click(cx, "grids-resume");
    assert_eq!(changes(cx), expected);
    click(cx, "grids-undo");
    assert_eq!(changes(cx), initial);
    click(cx, "grids-redo");
    assert_eq!(changes(cx), expected);
    click(cx, "grids-cancel");
    reopen(cx);
    let image = assets.join("b.png");
    let bytes = fs::read(&image).unwrap();
    image::RgbaImage::new(16, 16).save(&image).unwrap();
    click(cx, "grids-resume");
    assert_eq!(changes(cx), initial);
    editor.read_with(cx, |s, _| assert!(s.checkpoint_message().contains("源图")));
    fs::write(&image, bytes).unwrap();
    click(cx, "grids-cancel");
    assert_eq!(fs::read_to_string(&registry).unwrap(), original);
    fs::write(&registry, format!("{original}\n")).unwrap();
    reopen(cx);
    click(cx, "grids-resume");
    assert_eq!(changes(cx), initial);
    editor.read_with(cx, |s, _| {
        assert!(s.checkpoint_message().contains("清单"));
        assert!(!s.ws.any_dirty());
    });
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn batch_grid_autosave_window(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let assets = temp.path().join("assets/Basic");
    fs::create_dir_all(&assets).unwrap();
    let registry = assets.join("package.xml");
    let original = r#"<packageDescription id="abcdefgh"><resources><image id="a" name="a.png" path="/"/><image id="b" name="b.png" path="/"/><image id="c" name="c.png" path="/" scale="9grid" scale9grid="2,2,12,12"/><image id="d" name="d.png" path="/"/></resources></packageDescription>"#;
    fs::write(&registry, original).unwrap();

    for (i, name) in ["a.png", "b.png", "c.png", "d.png"].into_iter().enumerate() {
        image::RgbaImage::from_fn(16, 16, |x, y| {
            image::Rgba([
                if i > 0 && x == 2 && y == 8 { 255 } else { 0 },
                30,
                70,
                if i >= 2 && y == 2 && x == 8 { 0 } else { 255 },
            ])
        })
        .save(assets.join(name))
        .unwrap();
    }
    let project = fgui_model::Project::open(temp.path())
        .unwrap()
        .with_journal_dir(temp.path().join("logs"));
    let (editor, cx) =
        cx.add_window_view(|window, cx| Editor::new(Workspace::editor(project), window, cx));
    cx.simulate_resize(size(px(1320.), px(800.)));
    cx.run_until_parked();
    let click = |cx: &mut gpui::VisualTestContext, id: &'static str| {
        let pt = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"))
            .center();
        cx.simulate_click(pt, Modifiers::default());
        cx.run_until_parked();
    };

    editor.update_in(cx, |s, w, cx| s.begin_grids(vec![0, 1, 2, 3], w, cx));
    cx.run_until_parked();

    let changes =
        |cx: &mut gpui::VisualTestContext| editor.read_with(cx, |s, cx| s.grid_changes(cx));

    let advance = |cx: &mut gpui::VisualTestContext, ms| {
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(ms));
        cx.run_until_parked();
    };
    let count =
        |cx: &mut gpui::VisualTestContext| editor.read_with(cx, |s, _| s.ws.grid_recovery_count());
    let manual = changes(cx);
    click(cx, "grids-stash");
    click(cx, "grid-mark-3");
    advance(cx, 900);
    click(cx, "grids-true");
    advance(cx, 900);
    assert_eq!(count(cx), 0);
    advance(cx, 800);
    assert_eq!(count(cx), 1);
    let saved = changes(cx);
    assert_ne!(manual, saved);
    editor.update_in(cx, |s, w, cx| {
        let project = fgui_model::Project::open(temp.path())
            .unwrap()
            .with_journal_dir(temp.path().join("logs"));
        *s = Editor::new(Workspace::editor(project), w, cx);
        cx.notify();
    });
    cx.run_until_parked();
    editor.read_with(cx, |s, _| assert_eq!(s.grid_recoveries, 1));
    let task_input = |cx: &mut gpui::VisualTestContext, text: &str| {
        editor.update_in(cx, |s, _, cx| {
            s.task_field().update(cx, |v, cx| v.set(text.into(), cx))
        });
        cx.run_until_parked();
    };
    let visible =
        |cx: &mut gpui::VisualTestContext| editor.read_with(cx, |s, cx| s.visible_tasks(cx));
    click(cx, "grid-drafts");
    click(cx, "draft-filter-manual");
    let rows = visible(cx);
    assert_eq!(rows.len(), 1);
    click(
        cx,
        if rows[0] == 0 {
            "draft-title-0"
        } else {
            "draft-title-1"
        },
    );
    task_input(cx, "弹窗边框");
    click(cx, "draft-action-accept");
    task_input(cx, "弹窗 D.PNG");
    assert_eq!(visible(cx).len(), 1);
    click(cx, "draft-filter-auto");
    assert!(visible(cx).is_empty());
    task_input(cx, "");
    let rows = visible(cx);
    assert_eq!(rows.len(), 1);
    click(
        cx,
        if rows[0] == 0 {
            "draft-remove-0"
        } else {
            "draft-remove-1"
        },
    );
    click(cx, "draft-action-cancel");
    assert_eq!(count(cx), 1);
    click(cx, "grid-drafts-back");
    click(cx, "grid-drafts");
    let index = editor.read_with(cx, |s, _| {
        s.ws.grid_draft_list()
            .unwrap()
            .iter()
            .position(|(_, _, scope, _)| scope.starts_with("auto-"))
            .unwrap()
    });
    click(
        cx,
        if index == 0 {
            "grid-resume-task-0"
        } else {
            "grid-resume-task-1"
        },
    );
    assert_eq!(changes(cx), saved);
    click(cx, "grids-cancel");
    advance(cx, 2000);
    assert_eq!(count(cx), 0);
    click(cx, "grid-drafts");
    click(cx, "grid-resume-task-0");
    assert_eq!(changes(cx), manual);
    click(cx, "grids-cancel");
    editor.update_in(cx, |s, w, cx| {
        let (_, pkg, scope, value) = s.ws.grid_draft_list().unwrap().pop().unwrap();
        assert_eq!(value["title"], "弹窗边框");
        s.ws.store_grid_draft(&pkg, &format!("auto-42:{scope}"), &None, &value)
            .unwrap();
        s.open_grid_manager(w, cx);
    });
    cx.run_until_parked();
    click(cx, "draft-filter-auto");
    let rows = visible(cx);
    click(
        cx,
        if rows[0] == 0 {
            "draft-remove-0"
        } else {
            "draft-remove-1"
        },
    );
    click(cx, "draft-action-accept");
    assert_eq!(count(cx), 0);
    click(cx, "draft-filter-manual");
    assert_eq!(visible(cx).len(), 1);
    assert_eq!(fs::read_to_string(&registry).unwrap(), original);
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn batch_grid_history_window(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let assets = temp.path().join("assets/Basic");
    fs::create_dir_all(&assets).unwrap();
    let registry = assets.join("package.xml");
    let original = r#"<packageDescription id="abcdefgh"><resources><image id="a" name="a.png" path="/"/><image id="b" name="b.png" path="/"/><image id="c" name="c.png" path="/" scale="9grid" scale9grid="2,2,12,12"/><image id="d" name="d.png" path="/"/></resources></packageDescription>"#;
    fs::write(&registry, original).unwrap();

    for (i, name) in ["a.png", "b.png", "c.png", "d.png"].into_iter().enumerate() {
        image::RgbaImage::from_fn(16, 16, |x, y| {
            image::Rgba([
                if i > 0 && x == 2 && y == 8 { 255 } else { 0 },
                30,
                70,
                if i >= 2 && y == 2 && x == 8 { 0 } else { 255 },
            ])
        })
        .save(assets.join(name))
        .unwrap();
    }
    let project = fgui_model::Project::open(temp.path())
        .unwrap()
        .with_journal_dir(temp.path().join("logs"));
    let (editor, cx) =
        cx.add_window_view(|window, cx| Editor::new(Workspace::editor(project), window, cx));
    cx.simulate_resize(size(px(1320.), px(800.)));
    cx.run_until_parked();
    let click = |cx: &mut gpui::VisualTestContext, id: &'static str| {
        let pt = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"))
            .center();
        cx.simulate_click(pt, Modifiers::default());
        cx.run_until_parked();
    };

    editor.update_in(cx, |s, w, cx| s.begin_grids(vec![0, 1, 2, 3], w, cx));
    cx.run_until_parked();

    let changes =
        |cx: &mut gpui::VisualTestContext| editor.read_with(cx, |s, cx| s.grid_changes(cx));

    let key = |cx: &mut gpui::VisualTestContext, k: &str| {
        cx.simulate_keystrokes(k);
        cx.run_until_parked();
    };
    let initial = changes(cx);
    let input = |cx: &mut gpui::VisualTestContext, t: &str| {
        editor.update_in(cx, |s, w, cx| {
            let field = s.grid_margin_input();
            w.focus(&field.focus_handle(cx));
            field.update(cx, |v, cx| v.set(t.into(), cx));
        });
        cx.run_until_parked();
    };
    input(cx, "1,1,");
    input(cx, "1,1,1,1");
    let margins = changes(cx);
    assert_eq!(margins.len(), 4);
    assert_eq!(margins[0].1, [1, 1, 14, 14]);
    key(cx, "ctrl-z");
    assert_eq!(changes(cx), initial);
    key(cx, "ctrl-y");
    assert_eq!(changes(cx), margins);
    click(cx, "grid-mark-3");
    let checked = changes(cx);
    assert_eq!(checked.len(), 3);
    click(cx, "grids-true");
    let auto = changes(cx);
    assert_ne!(auto, checked);
    click(cx, "grids-undo");
    assert_eq!(changes(cx), checked);
    key(cx, "ctrl-z");
    assert_eq!(changes(cx), margins);
    click(cx, "grids-redo");
    assert_eq!(changes(cx), checked);
    click(cx, "grid-mark-0");
    let branch = changes(cx);
    key(cx, "ctrl-y");
    assert_eq!(changes(cx), branch);
    assert_eq!(branch.len(), 2);
    click(cx, "grid-adjust-1");
    editor.update_in(cx, |s, _, cx| {
        s.value.update(cx, |v, cx| v.set("3,3,7,7".into(), cx))
    });
    cx.run_until_parked();
    click(cx, "apply-library-input");
    let custom = changes(cx);
    assert_eq!(custom[0], (1, [3, 3, 7, 7]));
    key(cx, "ctrl-z");
    assert_eq!(changes(cx), branch);
    key(cx, "ctrl-y");
    assert_eq!(changes(cx), custom);
    click(cx, "grid-reset-1");
    assert_eq!(changes(cx), branch);
    key(cx, "ctrl-z");
    assert_eq!(changes(cx), custom);
    click(cx, "grids-cancel");
    assert_eq!(fs::read_to_string(&registry).unwrap(), original);
    editor.update_in(cx, |s, w, cx| s.begin_grids(vec![0, 1, 2, 3], w, cx));
    cx.run_until_parked();
    key(cx, "ctrl-y");
    key(cx, "ctrl-z");
    assert_eq!(changes(cx), initial);
    editor.read_with(cx, |s, _| assert!(!s.ws.any_dirty()));
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn batch_grid_repair_window(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let assets = temp.path().join("assets/Basic");
    fs::create_dir_all(&assets).unwrap();
    let registry = assets.join("package.xml");
    let original = r#"<packageDescription id="abcdefgh"><resources><image id="a" name="a.png" path="/"/><image id="b" name="b.png" path="/"/><image id="c" name="c.png" path="/" scale="9grid" scale9grid="2,2,12,12"/><image id="d" name="d.png" path="/"/></resources></packageDescription>"#;
    fs::write(&registry, original).unwrap();

    for (i, name) in ["a.png", "b.png", "c.png", "d.png"].into_iter().enumerate() {
        image::RgbaImage::from_fn(16, 16, |x, y| {
            image::Rgba([
                if i > 0 && x == 2 && y == 8 { 255 } else { 0 },
                30,
                70,
                if i >= 2 && y == 2 && x == 8 { 0 } else { 255 },
            ])
        })
        .save(assets.join(name))
        .unwrap();
    }
    let project = fgui_model::Project::open(temp.path())
        .unwrap()
        .with_journal_dir(temp.path().join("logs"));
    let (editor, cx) =
        cx.add_window_view(|window, cx| Editor::new(Workspace::editor(project), window, cx));
    cx.simulate_resize(size(px(1320.), px(800.)));
    cx.run_until_parked();
    let click = |cx: &mut gpui::VisualTestContext, id: &'static str| {
        let pt = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"))
            .center();
        cx.simulate_click(pt, Modifiers::default());
        cx.run_until_parked();
    };

    editor.update_in(cx, |s, w, cx| s.begin_grids(vec![0, 1, 2, 3], w, cx));
    cx.run_until_parked();

    let changes =
        |cx: &mut gpui::VisualTestContext| editor.read_with(cx, |s, cx| s.grid_changes(cx));
    click(cx, "grid-mark-3");
    click(cx, "grid-adjust-1");
    click(cx, "apply-library-input");
    let initial = changes(cx);
    click(cx, "grids-quality");
    click(cx, "quality-repair");
    assert_eq!(changes(cx), initial);
    click(cx, "repair-back");
    assert_eq!(changes(cx), initial);
    click(cx, "quality-repair");
    click(cx, "repair-bulk");
    assert_eq!(
        changes(cx),
        vec![
            (0, [2, 2, 12, 12]),
            (1, [2, 2, 12, 12]),
            (2, [3, 3, 11, 11])
        ]
    );
    click(cx, "repair-one-1");
    assert_eq!(changes(cx)[1], (1, [3, 2, 11, 12]));
    editor.read_with(cx, |s, _| {
        assert!(s.quality_rows().iter().all(|(_, v)| *v == Some([0; 3])))
    });
    assert_eq!(fs::read_to_string(&registry).unwrap(), original);
    let fixed = changes(cx);
    cx.simulate_keystrokes("ctrl-z");
    cx.run_until_parked();
    assert_eq!(changes(cx)[1].1, [2, 2, 12, 12]);
    click(cx, "grids-undo");
    assert_eq!(changes(cx), initial);
    click(cx, "grids-redo");
    click(cx, "grids-redo");
    assert_eq!(changes(cx), fixed);
    assert_eq!(fs::read_to_string(&registry).unwrap(), original);
    click(cx, "grids-save");
    let xml = fs::read_to_string(&registry).unwrap();
    assert!(xml.contains("3,3,11,11") && xml.contains("3,2,11,12"));
    assert_eq!(xml.matches("scale9grid=").count(), 3);
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn batch_grid_quality_window(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let assets = temp.path().join("assets/Basic");
    fs::create_dir_all(&assets).unwrap();
    let registry = assets.join("package.xml");
    let original = r#"<packageDescription id="abcdefgh"><resources><image id="a" name="a.png" path="/"/><image id="b" name="b.png" path="/"/><image id="c" name="c.png" path="/" scale="9grid" scale9grid="2,2,12,12"/><image id="d" name="d.png" path="/"/></resources></packageDescription>"#;
    fs::write(&registry, original).unwrap();

    for (i, name) in ["a.png", "b.png", "c.png", "d.png"].into_iter().enumerate() {
        image::RgbaImage::from_fn(16, 16, |x, y| {
            image::Rgba([
                if i > 0 && x == 2 && y == 8 { 255 } else { 0 },
                30,
                70,
                if i >= 2 && y == 2 && x == 8 { 0 } else { 255 },
            ])
        })
        .save(assets.join(name))
        .unwrap();
    }
    let project = fgui_model::Project::open(temp.path())
        .unwrap()
        .with_journal_dir(temp.path().join("logs"));
    let (editor, cx) =
        cx.add_window_view(|window, cx| Editor::new(Workspace::editor(project), window, cx));
    cx.simulate_resize(size(px(1320.), px(800.)));
    cx.run_until_parked();
    let click = |cx: &mut gpui::VisualTestContext, id: &'static str| {
        let pt = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"))
            .center();
        cx.simulate_click(pt, Modifiers::default());
        cx.run_until_parked();
    };

    editor.update_in(cx, |s, w, cx| s.begin_grids(vec![0, 1, 2, 3], w, cx));
    cx.run_until_parked();
    let rows = |cx: &mut gpui::VisualTestContext| editor.read_with(cx, |s, _| s.quality_rows());
    click(cx, "grid-mark-3");
    click(cx, "grids-quality");
    assert_eq!(
        rows(cx),
        vec![
            (2, Some([1, 1, 2])),
            (1, Some([1, 0, 1])),
            (0, Some([0; 3]))
        ]
    );
    click(cx, "quality-sort");
    assert_eq!(rows(cx)[0].0, 0);
    click(cx, "quality-sort");
    click(cx, "quality-risk");
    assert_eq!(rows(cx).len(), 2);
    click(cx, "quality-fix-2");
    let fix = |cx: &mut gpui::VisualTestContext| {
        editor.update_in(cx, |s, _, cx| {
            s.value.update(cx, |v, cx| v.set("3,3,10,10".into(), cx))
        });
        cx.run_until_parked();
    };
    fix(cx);
    click(cx, "grid-apply-next");
    editor.read_with(cx, |s, _| assert!(s.adjusting_grid()));
    fix(cx);
    click(cx, "apply-library-input");
    assert!(rows(cx).is_empty());
    click(cx, "quality-back");
    editor.read_with(cx, |s, cx| {
        assert_eq!(
            s.grid_changes(cx),
            vec![
                (0, [2, 2, 12, 12]),
                (1, [3, 3, 10, 10]),
                (2, [3, 3, 10, 10])
            ]
        )
    });
    click(cx, "grids-cancel");
    assert_eq!(fs::read_to_string(&registry).unwrap(), original);
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn batch_grid_matching_window(cx: &mut gpui::TestAppContext) {
    use crate::workspace::{NineLibrary, NinePreset};
    let temp = tempfile::tempdir().unwrap();
    let assets = temp.path().join("assets/Basic");
    fs::create_dir_all(&assets).unwrap();
    let registry = assets.join("package.xml");
    let original = r#"<packageDescription id="abcdefgh"><resources><image id="a" name="a.png" path="/"/><image id="b" name="b.png" path="/"/><image id="c" name="c.png" path="/"/><image id="d" name="d.png" path="/"/></resources></packageDescription>"#;
    fs::write(&registry, original).unwrap();
    for (name, n, pad) in [
        ("a.png", 8, 0),
        ("b.png", 16, 3),
        ("c.png", 16, 0),
        ("d.png", 16, 16),
    ] {
        image::RgbaImage::from_fn(n, n, |x, y| {
            image::Rgba([
                if name == "c.png" && x == 4 && y == 8 {
                    120
                } else {
                    0
                },
                88,
                20,
                if x >= pad && y >= pad && x < n - pad && y < n - pad {
                    255
                } else {
                    0
                },
            ])
        })
        .save(assets.join(name))
        .unwrap();
    }
    let project = fgui_model::Project::open(temp.path())
        .unwrap()
        .with_journal_dir(temp.path().join("logs"));
    let (editor, cx) =
        cx.add_window_view(|window, cx| Editor::new(Workspace::editor(project), window, cx));
    cx.simulate_resize(size(px(1320.), px(800.)));
    cx.run_until_parked();
    let click = |cx: &mut gpui::VisualTestContext, id: &'static str| {
        let pt = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"))
            .center();
        cx.simulate_click(pt, Modifiers::default());
        cx.run_until_parked();
    };

    editor.read_with(cx, |s, _| {
        let mut lib = NineLibrary::load(&s.ws).unwrap();
        for (name, n) in [("small", 2), ("same", 2), ("wide", 4)] {
            lib.save(
                &s.ws,
                name,
                NinePreset {
                    insets: [n; 4],
                    reference: None,
                },
            )
            .unwrap();
        }
    });
    let start = |cx: &mut gpui::VisualTestContext| {
        editor.update_in(cx, |s, w, cx| s.begin_grids(vec![0, 1, 2, 3], w, cx));
        cx.run_until_parked();
        click(cx, "grids-match");
    };
    let changes =
        |cx: &mut gpui::VisualTestContext| editor.read_with(cx, |s, cx| s.grid_changes(cx));
    start(cx);
    let expected = vec![(0, [2, 2, 4, 4]), (1, [4, 4, 8, 8])];
    click(cx, "grids-stash");
    click(cx, "grids-false");
    assert_eq!(changes(cx).len(), 4);
    click(cx, "grids-resume");
    assert_eq!(changes(cx), expected);
    click(cx, "grids-undo");
    assert_eq!(changes(cx).len(), 4);
    click(cx, "grids-redo");
    assert_eq!(changes(cx), expected);
    // The second distinct cut is wide, despite the two aliases for the first one.
    click(cx, "grid-adjust-2");
    assert!(cx.debug_bounds("grid-choice-0").is_some());
    assert!(cx.debug_bounds("nine-thumb-1-true").is_some());
    assert!(cx.debug_bounds("grid-choice-2").is_none());
    let bounds =
        |cx: &mut gpui::VisualTestContext, i| editor.read_with(cx, |s, _| s.compare_bounds(i));
    let raw = |cx: &mut gpui::VisualTestContext| {
        editor.read_with(cx, |s, cx| s.value.read(cx).content.to_string())
    };
    let original_grid = raw(cx);
    click(cx, "grid-compare");
    click(cx, "compare-横向");
    let entry = bounds(cx, 1);
    let marker = gpui::point(
        entry.left() + entry.size.width * (4. / 32.),
        entry.top() + entry.size.height * (8.5 / 16.),
    );
    cx.simulate_click(marker, Modifiers::default());
    cx.run_until_parked();
    let focused = bounds(cx, 1);
    assert!(focused.size.width > entry.size.width * 3.9);
    for i in 0..2 {
        let box_ = bounds(cx, i);
        let id = if i == 0 {
            "compare-pane-0"
        } else {
            "compare-pane-1"
        };
        let mid = cx.debug_bounds(id).unwrap().center();
        assert!(f32::from(box_.left() + box_.size.width * (4. / 32.) - mid.x).abs() < 1.);
        assert!(f32::from(box_.top() + box_.size.height * (8.5 / 16.) - mid.y).abs() < 1.);
    }
    click(cx, "compare-seams");
    assert_eq!(bounds(cx, 1), focused);
    click(cx, "compare-zoom-1");
    cx.simulate_click(marker, Modifiers::default());
    cx.run_until_parked();
    assert_eq!(bounds(cx, 1), entry);
    click(cx, "compare-seams");
    let from = bounds(cx, 1);
    let pt = gpui::point(from.right(), from.bottom());
    let end = gpui::point(pt.x - px(40.), pt.y + px(23.));
    cx.simulate_mouse_down(pt, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_move(end, Some(MouseButton::Left), Modifiers::default());
    cx.simulate_mouse_up(end, MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    let resized = bounds(cx, 1);
    assert!(resized.size.width < from.size.width && resized.size.height > from.size.height);
    assert_eq!(resized.origin, from.origin);
    assert_eq!(bounds(cx, 0).size, resized.size);
    click(cx, "compare-zoom-4");
    let zoomed = bounds(cx, 0);
    assert!(zoomed.size.width > resized.size.width * 2.);
    let pt = cx.debug_bounds("compare-pane-0").unwrap().center();
    let end = gpui::point(pt.x + px(32.), pt.y - px(25.));
    let right = bounds(cx, 1);
    cx.simulate_mouse_down(pt, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_move(end, Some(MouseButton::Left), Modifiers::default());
    cx.simulate_mouse_up(end, MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    assert_eq!(bounds(cx, 0).origin.x - zoomed.origin.x, px(32.));
    assert_eq!(bounds(cx, 1).origin.y - right.origin.y, px(-25.));
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert_eq!(raw(cx), original_grid);
    assert_eq!(changes(cx), expected);
    click(cx, "grid-compare");
    click(cx, "compare-use-1");
    assert_eq!(changes(cx)[2], (2, [4, 4, 8, 8]));
    editor.read_with(cx, |s, _| assert!(s.adjusting_grid()));
    click(cx, "cancel-library-input");
    click(cx, "grid-reset-2");
    click(cx, "grid-mark-3");
    click(cx, "grid-adjust-2");
    click(cx, "grid-choice-0");
    editor.read_with(cx, |s, _| assert!(!s.adjusting_grid()));
    assert_eq!(changes(cx)[2], (2, [2, 2, 12, 12]));
    assert_eq!(fs::read_to_string(&registry).unwrap(), original);
    click(cx, "grid-reset-2");
    click(cx, "grid-mark-3");
    click(cx, "grid-mark-1");
    assert_eq!(changes(cx).len(), 1);
    click(cx, "grid-mark-1");
    click(cx, "grids-review");
    click(cx, "grid-adjust-2");
    editor.update_in(cx, |s, _, cx| {
        s.value.update(cx, |v, cx| v.set("1,1,12,12".into(), cx))
    });
    cx.run_until_parked();
    click(cx, "grid-choice-0");
    assert_eq!(changes(cx), expected);
    editor.read_with(cx, |s, cx| {
        assert_eq!(s.value.read(cx).content.as_ref(), "1,1,12,12")
    });
    click(cx, "grid-apply-next");
    editor.read_with(cx, |s, _| assert!(s.adjusting_grid()));
    click(cx, "cancel-library-input");
    click(cx, "grids-review");
    click(cx, "grids-match");
    assert_eq!(changes(cx)[2], (2, [1, 1, 12, 12]));
    click(cx, "grid-reset-2");
    assert_eq!(changes(cx), expected);
    click(cx, "grids-cancel");
    assert_eq!(fs::read_to_string(&registry).unwrap(), original);
    start(cx);
    editor.read_with(cx, |s, _| {
        NineLibrary::load(&s.ws)
            .unwrap()
            .save(
                &s.ws,
                "alias",
                NinePreset {
                    insets: [2; 4],
                    reference: None,
                },
            )
            .unwrap()
    });
    click(cx, "grids-resume");
    editor.read_with(cx, |s, _| {
        assert!(s.checkpoint_message().contains("预设库"))
    });
    assert_eq!(changes(cx), expected);
    click(cx, "grids-save");
    assert_eq!(fs::read_to_string(&registry).unwrap(), original);
    click(cx, "grids-match");
    click(cx, "grids-save");
    let xml = fs::read_to_string(&registry).unwrap();
    assert_eq!(xml.matches("scale9grid=").count(), 2);
    assert!(xml.contains("2,2,4,4") && xml.contains("4,4,8,8"));
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn batch_grid_window(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let assets = temp.path().join("assets/Basic");
    fs::create_dir_all(&assets).unwrap();
    let registry = assets.join("package.xml");
    let original = r#"<packageDescription id="abcdefgh"><resources><image id="a" name="a.png" path="/"/><image id="b" name="b.png" path="/"/><image id="c" name="c.png" path="/"/></resources></packageDescription>"#;
    fs::write(&registry, original).unwrap();
    let make = |name: &str, x: u8| {
        image::RgbaImage::from_pixel(16, 12, image::Rgba([x, 5, 89, 255]))
            .save(assets.join(name))
            .unwrap();
    };
    for name in ["a.png", "b.png", "c.png"] {
        make(name, 20);
    }
    let project = fgui_model::Project::open(temp.path())
        .unwrap()
        .with_journal_dir(temp.path().join("logs"));
    let (editor, cx) =
        cx.add_window_view(|window, cx| Editor::new(Workspace::editor(project), window, cx));
    cx.simulate_resize(size(px(1320.), px(800.)));
    cx.run_until_parked();
    let click = |cx: &mut gpui::VisualTestContext, id: &'static str| {
        let pt = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"))
            .center();
        cx.simulate_click(pt, Modifiers::default());
        cx.run_until_parked();
    };
    let start = |cx: &mut gpui::VisualTestContext| {
        editor.update_in(cx, |v, _, cx| {
            v.ws.set_split_library(true);
            v.reveal_resource(0, cx);
            v.ws.split_library.as_mut().unwrap().select_all(true);
            cx.notify();
        });
        cx.run_until_parked();
        let at = cx.debug_bounds("file-0").unwrap().center();
        cx.simulate_mouse_move(at, None, Modifiers::default());
        cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::default());
        cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::default());
        cx.run_until_parked();
        click(cx, "context-batch-grid");
    };
    start(cx);
    let changes =
        |cx: &mut gpui::VisualTestContext| editor.read_with(cx, |v, cx| v.grid_changes(cx));
    assert_eq!(changes(cx).len(), 3);
    assert_eq!(changes(cx)[0].1, [2, 2, 12, 8]);
    click(cx, "nine-library");
    editor.update_in(cx, |s, _, cx| {
        s.nine_preset_name()
            .update(cx, |f, cx| f.set("八角底板".into(), cx))
    });
    cx.run_until_parked();
    click(cx, "nine-mode-true");
    click(cx, "nine-store");
    click(cx, "nine-back");
    editor.read_with(cx, |s, _| {
        let mut lib = crate::workspace::NineLibrary::load(&s.ws).unwrap();
        let pr = lib.0["八角底板"];
        assert_eq!(pr.reference, Some([16, 12]));
        assert!(lib.save(&s.ws, "八角底板", pr).is_err());
    });
    click(cx, "nine-library");
    assert!(cx.debug_bounds("nine-thumb-0-false").is_some());
    assert!(cx.debug_bounds("nine-thumb-0-true").is_some());
    assert_eq!(changes(cx)[0].1, [2, 2, 12, 8]);
    click(cx, "nine-best");
    assert_eq!(fs::read_to_string(&registry).unwrap(), original);
    assert_eq!(changes(cx)[0].1, [2, 2, 12, 8]);
    click(cx, "grids-true");
    assert_eq!(changes(cx)[0].1[2..], [1, 1]);
    click(cx, "grids-cancel");
    assert_eq!(fs::read_to_string(&registry).unwrap(), original);
    start(cx);
    click(cx, "grid-mark-1");
    let input = |cx: &mut gpui::VisualTestContext, raw: &str| {
        editor.update_in(cx, |s, _, cx| {
            s.value.update(cx, |v, cx| v.set(raw.into(), cx))
        });
        cx.run_until_parked();
    };
    let current = |cx: &mut gpui::VisualTestContext| {
        editor.read_with(cx, |s, cx| s.value.read(cx).content.to_string())
    };
    click(cx, "grid-original-0");
    click(cx, "grid-pending");
    input(cx, "1,2,11,7");
    click(cx, "grid-next");
    assert_eq!(current(cx), "1,2,11,7");
    input(cx, "15,2,5,8");
    click(cx, "grid-apply-next");
    assert_eq!(current(cx), "15,2,5,8");
    assert_eq!(changes(cx)[0].1, [2, 2, 12, 8]);
    input(cx, "1,2,11,7");
    cx.simulate_keystrokes("ctrl-enter");
    cx.run_until_parked();
    assert_eq!(current(cx), "2,2,12,8");
    assert_eq!(changes(cx)[0].1, [1, 2, 11, 7]);
    click(cx, "grid-pending");
    cx.simulate_keystrokes("pageup");
    cx.run_until_parked();
    assert_eq!(current(cx), "1,2,11,7");
    cx.simulate_keystrokes("pagedown");
    cx.run_until_parked();
    assert_eq!(current(cx), "2,2,12,8");
    click(cx, "grid-pending");
    input(cx, "3,1,9,9");
    click(cx, "grid-apply-next");
    assert_eq!(changes(cx), vec![(0, [1, 2, 11, 7]), (2, [3, 1, 9, 9])]);
    editor.read_with(cx, |s, _| assert!(!s.adjusting_grid()));
    assert_eq!(fs::read_to_string(&registry).unwrap(), original);
    click(cx, "grid-reset-2");
    click(cx, "grid-reset-0");
    click(cx, "grid-original-0");
    input(cx, "1,2,11,7");
    click(cx, "apply-library-input");
    assert_eq!(changes(cx), vec![(0, [1, 2, 11, 7]), (2, [2, 2, 12, 8])]);
    click(cx, "grids-true");
    assert_eq!(changes(cx)[0].1, [1, 2, 11, 7]);
    click(cx, "grids-false");
    click(cx, "nine-library");
    click(cx, "nine-load-0");
    assert_eq!(changes(cx)[0].1, [1, 2, 11, 7]);
    click(cx, "grid-stretched-0");
    input(cx, "2,1,6,5");
    click(cx, "cancel-library-input");
    assert_eq!(changes(cx)[0].1, [1, 2, 11, 7]);
    click(cx, "grid-adjust-2");
    input(cx, "3,1,9,9");
    click(cx, "apply-library-input");
    click(cx, "grid-reset-2");
    assert_eq!(changes(cx)[1].1, [2, 2, 12, 8]);
    assert_eq!(fs::read_to_string(&registry).unwrap(), original);

    assert_eq!(changes(cx).len(), 2);
    make("c.png", 80);
    click(cx, "grids-save");
    assert_eq!(fs::read_to_string(&registry).unwrap(), original);
    make("c.png", 20);
    click(cx, "grids-save");
    editor.read_with(cx, |v, _| {
        assert!(v.batch_grids.is_none(), "{}", v.status);
        assert!(!v.ws.any_dirty());
    });
    let fresh = fgui_model::Project::open(temp.path()).unwrap();
    let pkg = fresh.package("Basic").unwrap();
    for id in ["a", "b", "c"] {
        assert_eq!(
            pkg.resource_by_id(id).unwrap().scale9,
            match id {
                "a" => Some([1, 2, 11, 7]),
                "b" => None,
                _ => Some([2, 2, 12, 8]),
            }
        );
    }
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn nine_slice_window(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let assets = temp.path().join("assets/Basic");
    fs::create_dir_all(&assets).unwrap();
    let registry = assets.join("package.xml");
    let original = r#"<packageDescription id="abcdefgh"><resources><component id="a1" name="A.xml" path="/"/><image id="i1" name="frame.png" path="/"/><image id="i2" name="large.png" path="/"/></resources></packageDescription>"#;
    fs::write(&registry, original).unwrap();
    fs::write(
        assets.join("A.xml"),
        r#"<component size="80,80"><displayList/></component>"#,
    )
    .unwrap();
    image::RgbaImage::from_fn(30, 30, |x, y| image::Rgba([x as u8, y as u8, 32, 255]))
        .save(assets.join("frame.png"))
        .unwrap();
    image::RgbaImage::new(48, 50)
        .save(assets.join("large.png"))
        .unwrap();
    let project = fgui_model::Project::open(temp.path())
        .unwrap()
        .with_journal_dir(temp.path().join("logs"));
    let (editor, cx) = cx.add_window_view(|window, cx| {
        let mut v = Editor::new(Workspace::new(project), window, cx);
        v.ws.set_split_library(false);
        v.reveal_resource(0, cx);
        v
    });
    cx.simulate_resize(size(px(1320.), px(800.)));
    cx.run_until_parked();
    let click = |cx: &mut gpui::VisualTestContext, id: &'static str| {
        let pos = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"))
            .center();
        cx.simulate_click(pos, Modifiers::default());
        cx.run_until_parked();
    };
    click(cx, "library-Basic/frame.png");
    click(cx, "edit-nine");
    click(cx, "nine-九宫格");
    let a = cx.debug_bounds("nine-source").unwrap();
    let step = (a.size.width.min(a.size.height) - px(32.)) / 30.;
    let c = a.center();
    for (x, y, dx, dy, expected) in [
        (-5., 0., -3., 0., "7,10,13,10"),
        (0., -5., 0., -2., "7,8,13,12"),
        (5., 0., 4., 0., "7,8,17,12"),
        (0., 5., 0., 3., "7,8,17,15"),
    ] {
        let pos = c + point(step * x, step * y);
        let end = pos + point(step * dx, step * dy);
        cx.simulate_mouse_down(pos, MouseButton::Left, Modifiers::default());
        cx.run_until_parked();
        cx.simulate_mouse_move(end, Some(MouseButton::Left), Modifiers::default());
        cx.simulate_mouse_up(end, MouseButton::Left, Modifiers::default());
        cx.run_until_parked();
        editor.read_with(cx, |s, cx| {
            assert_eq!(s.value.read(cx).content.as_ref(), expected)
        });
    }
    let raw = |cx: &mut gpui::VisualTestContext| {
        editor.read_with(cx, |s, cx| s.value.read(cx).content.to_string())
    };
    for k in 0..4 {
        click(cx, "stretch-双向");
        let (corners, _) = editor.read_with(cx, |s, _| s.preview_corners());
        let start = corners[k];
        let end = start
            + point(
                px(if k & 1 == 0 { 48. } else { -48. }),
                px(if k & 2 == 0 { 17. } else { -17. }),
            );
        cx.simulate_mouse_down(start, MouseButton::Left, Modifiers::default());
        cx.run_until_parked();
        cx.simulate_mouse_move(end, Some(MouseButton::Left), Modifiers::default());
        cx.run_until_parked();
        cx.simulate_mouse_up(end, MouseButton::Left, Modifiers::default());
        cx.run_until_parked();
        let (after, target) = editor.read_with(cx, |s, _| s.preview_corners());
        assert!(
            target[0] > 0 && target[0] < target[1] && target[1] < 60,
            "{k} {target:?}"
        );
        let fixed = k ^ 3;
        assert!(
            f32::from(after[fixed].x - corners[fixed].x).abs() < 0.1
                && f32::from(after[fixed].y - corners[fixed].y).abs() < 0.1
        );
        assert_eq!(raw(cx), "7,8,17,15");
    }
    editor.update_in(cx, |s, _, cx| {
        s.preview_input()
            .update(cx, |f, cx| f.set("111,48".into(), cx))
    });
    cx.run_until_parked();
    let (corners, _) = editor.read_with(cx, |s, _| s.preview_corners());
    let span = corners[3] - corners[0];
    assert!((f32::from(span.x) / f32::from(span.y) - 111. / 48.).abs() < 0.01);
    click(cx, "nine-copy");
    click(cx, "nine-sym-0");
    click(cx, "nine-sym-1");
    assert_eq!(raw(cx), "7,8,16,14");
    click(cx, "nine-suggest");
    assert_ne!(raw(cx), "7,8,16,14");
    click(cx, "nine-paste");
    assert_eq!(raw(cx), "7,8,17,15");
    click(cx, "stretch-横向");
    click(cx, "stretch-纵向");
    click(cx, "cancel-library-input");
    assert_eq!(fs::read_to_string(&registry).unwrap(), original);
    click(cx, "edit-nine");
    let input = |cx: &mut gpui::VisualTestContext, text: &str| {
        editor.update_in(cx, |v, _, cx| {
            v.value.update(cx, |f, cx| f.set(text.into(), cx))
        });
        cx.run_until_parked();
    };
    input(cx, "28,2,5,8");
    click(cx, "apply-library-input");
    assert_eq!(fs::read_to_string(&registry).unwrap(), original);
    input(cx, "2,4,20,16");
    click(cx, "nine-library");
    editor.update_in(cx, |s, _, cx| {
        s.nine_preset_name()
            .update(cx, |f, cx| f.set("比例".into(), cx))
    });
    cx.run_until_parked();
    click(cx, "nine-mode-true");
    click(cx, "nine-store");
    click(cx, "nine-back");
    assert_eq!(fs::read_to_string(&registry).unwrap(), original);
    click(cx, "nine-copy");
    click(cx, "apply-library-input");
    editor.read_with(cx, |s, _| {
        assert!(s.editing.is_none(), "{}", s.status);
        assert!(!s.ws.any_dirty());
    });
    let saved = fgui_model::Project::open(temp.path()).unwrap();
    assert_eq!(
        saved
            .package("Basic")
            .unwrap()
            .resource_by_id("i1")
            .unwrap()
            .scale9,
        Some([2, 4, 20, 16])
    );
    click(cx, "library-Basic/large.png");
    click(cx, "edit-nine");
    click(cx, "nine-library");
    assert!(cx.debug_bounds("nine-thumb-0-true").is_some());
    let before_load = fs::read(&registry).unwrap();
    click(cx, "nine-load-0");
    assert_eq!(fs::read(&registry).unwrap(), before_load);
    assert_eq!(raw(cx), "3,7,32,26");
    click(cx, "nine-paste");
    assert_eq!(raw(cx), "2,4,38,36");
    click(cx, "cancel-library-input");
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn resource_dock_window(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let assets = temp.path().join("assets/Basic");
    fs::create_dir_all(&assets).unwrap();
    fs::write(assets.join("package.xml"),r#"<packageDescription id="abcdefgh"><resources><component id="a1" name="A.xml" path="/"/><image id="i1" name="sample.png" path="/" scale="9grid" scale9grid="2,2,4,3"/><font id="f1" name="sample.fnt" path="/"/><movieclip id="m1" name="sample.jta" path="/"/></resources></packageDescription>"#).unwrap();
    fs::write(
        assets.join("A.xml"),
        r#"<component size="80,80"><displayList/></component>"#,
    )
    .unwrap();
    let mut pixels = image::RgbaImage::from_pixel(9, 7, image::Rgba([11, 23, 98, 255]));
    pixels.put_pixel(4, 3, image::Rgba([41, 84, 197, 128]));
    pixels.save(assets.join("sample.png")).unwrap();
    fs::write(assets.join("sample.fnt"),"info creator=UIBuilder size=10 colored=true\ncommon lineHeight=10\nchar id=48 img=i1 x=0 y=0 width=8 height=10 xoffset=0 yoffset=0 xadvance=9\n").unwrap();
    let mut jta = b"\0\x05yytou\0\0\0f".to_vec();
    jta.extend([10, 0, 0, 0, 0, 0, 0, 0, 0, 9, 0, 7, 1, 0, 0, 0, 2]);
    for row in [[0i16, 0, 0, 9, 7, 0], [0, 0, 0, 0, 0, -1]] {
        jta.extend(row.into_iter().flat_map(i16::to_be_bytes));
    }
    let png = fs::read(assets.join("sample.png")).unwrap();
    jta.extend([0, 1]);
    jta.extend((png.len() as i32).to_be_bytes());
    jta.extend(png);
    fs::write(assets.join("sample.jta"), jta).unwrap();
    let project = fgui_model::Project::open(temp.path())
        .unwrap()
        .with_journal_dir(temp.path().join("logs"));
    let (editor, cx) = cx.add_window_view(|window, cx| {
        let mut v = Editor::new(Workspace::new(project), window, cx);
        v.ws.set_split_library(false);
        v.reveal_resource(0, cx);
        v
    });
    cx.simulate_resize(size(px(1320.), px(800.)));
    cx.run_until_parked();
    let click = |cx: &mut gpui::VisualTestContext, id: &'static str| {
        let pos = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"))
            .center();
        cx.simulate_click(pos, Modifiers::default());
        cx.run_until_parked();
    };
    for (row, id) in [
        ("library-Basic/sample.png", "dock-sample.png"),
        ("library-Basic/sample.fnt", "dock-sample.fnt"),
        ("library-Basic/sample.jta", "dock-sample.jta"),
    ] {
        click(cx, row);
        if id == "dock-sample.png" {
            let gpui::ImageSource::Resource(resource) =
                gpui::ImageSource::from(assets.join("sample.png"))
            else {
                unreachable!()
            };
            cx.update(|window, cx| {
                let decoded = window
                    .get_asset::<gpui::ImgResourceLoader>(&resource, cx)
                    .expect("dock did not request image")
                    .unwrap();
                assert_eq!(&decoded.as_bytes(0).unwrap()[..4], &[98, 23, 11, 255]);
            });
            let area = cx.debug_bounds("dock-viewport").unwrap();
            let center = area.center();
            let read =
                |cx: &mut gpui::VisualTestContext, pos: Point<Pixels>, expected: &'static str| {
                    cx.simulate_mouse_move(pos, None, Modifiers::default());
                    cx.run_until_parked();
                    assert_eq!(
                        crate::desktop::resource_preview::inspect::pixels::reading(),
                        expected
                    );
                };
            editor.read_with(cx, |v, _| {
                let e = &v.ws.entries[v.project_tools.selected.unwrap()];
                assert_eq!(
                    v.ws.project.packages[e.package].info.resources[e.resource].scale9,
                    Some([2, 2, 4, 3])
                );
            });
            assert!(
                cx.debug_bounds("image-native").is_some(),
                "no inspector after decode"
            );
            click(cx, "image-grid");
            click(cx, "image-alpha");
            click(cx, "image-native");
            let native = point((center.x - px(4.5)).round(), (center.y - px(3.5)).round());
            read(
                cx,
                native + point(px(4.5), px(3.5)),
                "(4,3)  RGBA 41,84,197,128",
            );
            read(
                cx,
                native + point(px(5.5), px(3.5)),
                "(5,3)  RGBA 11,23,98,255",
            );
            read(cx, native + point(px(9.5), px(3.5)), "边界 (0,0)  9 × 7");
            click(cx, "dock-fit");
            let shift = area.size.height / 7.;
            let start = center + point(shift, -shift);
            read(cx, start, "(5,2)  RGBA 11,23,98,255");
            cx.simulate_event(gpui::ScrollWheelEvent {
                position: start,
                delta: gpui::ScrollDelta::Pixels(point(px(0.), px(120.))),
                ..Default::default()
            });
            cx.run_until_parked();
            read(cx, start, "(5,2)  RGBA 11,23,98,255");
            let end = start + point(shift * 2., px(0.));
            cx.simulate_mouse_down(start, MouseButton::Left, Modifiers::default());
            cx.run_until_parked();
            cx.simulate_mouse_move(end, Some(MouseButton::Left), Modifiers::default());
            cx.simulate_mouse_up(end, MouseButton::Left, Modifiers::default());
            cx.run_until_parked();
            read(cx, start, "(4,2)  RGBA 11,23,98,255");
            click(cx, "dock-bg");
            read(cx, start, "(4,2)  RGBA 11,23,98,255");
            cx.simulate_event(MouseDownEvent {
                position: start,
                button: MouseButton::Left,
                click_count: 2,
                ..Default::default()
            });
            cx.simulate_mouse_up(start, MouseButton::Left, Modifiers::default());
            cx.run_until_parked();
            read(cx, start, "(5,2)  RGBA 11,23,98,255");
        }
        if id == "dock-sample.fnt" {
            assert!(cx.debug_bounds("sample-ink").is_some());
        }
        let bounds = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"));
        assert!(bounds.size.width > px(0.) && bounds.size.height > px(0.));
        editor.read_with(cx, |v, _| {
            assert!(v.movie.is_none() && v.font_panel.is_none());
            assert_eq!(v.ws.doc().unwrap().entry, 0);
            assert!(!v.ws.any_dirty());
        });
    }
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(110));
    cx.run_until_parked();
    assert!(
        cx.debug_bounds("sample-frame-1").is_some(),
        "movie must advance"
    );
    click(cx, "dock-play");
    let stamp = |cx: &mut gpui::VisualTestContext| {
        cx.update(|w, cx| redraw(w, cx));
        crate::desktop::resource_preview::last_frame()
    };
    assert_eq!(stamp(cx), Some(1));
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(130));
    cx.run_until_parked();
    assert_eq!(stamp(cx), Some(1));
    click(cx, "dock-next");
    assert_eq!(stamp(cx), Some(0));
    click(cx, "dock-prev");
    assert_eq!(stamp(cx), Some(1));
    click(cx, "dock-play");
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(110));
    cx.run_until_parked();
    assert_eq!(stamp(cx), Some(0));
    click(cx, "reveal-tree-abcdefgha1");
    editor.read_with(cx, |v, _| {
        assert!(v.preview.frame.is_some());
        assert_eq!(v.project_tools.selected, Some(0));
    });
}

#[gpui::test]
#[ignore = "requires Builder UI"]
async fn resource_component_hover_window(cx: &mut gpui::TestAppContext) {
    use crate::desktop::pointer::take_preview_paints;
    let temp = tempfile::tempdir().unwrap();
    let (editor, cx) = navigation_fixture(&temp, cx);
    for split in [false, true] {
        editor.update_in(cx, |v, _, cx| {
            let i = v.ws.doc().unwrap().entry;
            v.ws.set_split_library(split);
            v.reveal_resource(i, cx);
        });
        cx.run_until_parked();
        let pos = cx
            .debug_bounds(if split {
                "file-0"
            } else {
                "library-Basic/A.xml"
            })
            .expect("A row")
            .center();
        let next = cx
            .debug_bounds(if split {
                "file-1"
            } else {
                "library-Basic/B.xml"
            })
            .expect("B row")
            .center();
        let dwell = |cx: &mut gpui::VisualTestContext, pos: Point<Pixels>| {
            cx.simulate_mouse_move(pos, None, Modifiers::default());
            cx.run_until_parked();
            cx.executor()
                .advance_clock(std::time::Duration::from_millis(850));
            cx.run_until_parked();
            take_preview_paints();
            cx.update(|w, cx| redraw(w, cx));
            take_preview_paints()
        };
        assert_eq!(dwell(cx, pos), ["A.xml"]);
        for shift in [true, false] {
            cx.simulate_event(gpui::ModifiersChangedEvent {
                modifiers: Modifiers {
                    shift,
                    ..Default::default()
                },
                ..Default::default()
            });
            cx.run_until_parked();
            cx.executor()
                .advance_clock(std::time::Duration::from_millis(50));
            cx.run_until_parked();
            let h = cx
                .debug_bounds("preview-A.xml")
                .expect("hover card")
                .size
                .height;
            assert_eq!(h, px(if shift { 288. } else { 144. }), "live Shift resize");
        }
        cx.simulate_mouse_down(pos, MouseButton::Right, Modifiers::default());
        cx.simulate_mouse_up(pos, MouseButton::Right, Modifiers::default());
        cx.run_until_parked();
        assert!(dwell(cx, pos).is_empty());
        assert!(dwell(cx, next).is_empty());
        editor.read_with(cx, |v, _| assert!(v.popup.is_some()));
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        assert_eq!(dwell(cx, next), ["B.xml"]);
        editor.read_with(cx, |v, _| {
            assert!(!v.ws.any_dirty());
            assert_eq!(v.ws.tabs.len(), 1);
        });
    }
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn theme_mapping_window(cx: &mut gpui::TestAppContext) {
    use crate::workspace::ThemeExceptions;
    let temp = tempfile::tempdir().unwrap();
    let (editor, cx) = navigation_fixture(&temp, cx);
    let path = temp.path().join("foreign.json");
    let data = serde_json::json!({"format":"rea.theme.v1","name":"异包映射","rules":[{"from":"#FFFFFF","to":"#0000FF","attribute":"fillColor"}],"exceptions":[{"package":"oldpkg","component":"oldcomp","object":"oldbase","attribute":"fillColor","componentPath":"Legacy/A.xml","objectName":"base","objectKind":"graph"},{"package":"oldpkg","component":"oldcomp","object":"other","attribute":"fillColor","componentPath":"Legacy/A.xml","objectName":"tail","objectKind":"graph"}]});
    fs::write(&path, data.to_string()).unwrap();
    editor.update_in(cx, |v, w, _| w.focus(&v.canvas_focus));
    cx.run_until_parked();
    let click = |cx: &mut gpui::VisualTestContext, id: &'static str| {
        let pos = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"))
            .center();
        cx.simulate_click(pos, Modifiers::default());
        cx.run_until_parked();
    };
    cx.simulate_keystrokes("shift-c");
    cx.run_until_parked();
    click(cx, "theme-library");
    editor.update_in(cx, |v, _, cx| v.review_theme_file(&path, cx));
    cx.run_until_parked();
    click(cx, "map-0-0");
    click(cx, "map-1-0");
    click(cx, "map-1-0");
    editor.read_with(cx, |v, _| {
        assert_eq!(ThemeExceptions::load(&v.ws).unwrap().entries().count(), 0)
    });
    click(cx, "import-confirm");
    editor.read_with(cx, |v, _| {
        let ws = &v.ws;
        let ex = ThemeExceptions::load(ws).unwrap();
        assert_eq!(ex.entries().count(), 1);
        assert!(ex.contains(
            "异包映射",
            &ThemeExceptions::key(ws, ws.doc().unwrap().entry, "base", "fillColor")
        ));
        assert!(!ws.any_dirty());
    });
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn theme_transfer_rules_only_window(cx: &mut gpui::TestAppContext) {
    use crate::workspace::{ThemeExceptions, ThemeLibrary};
    let source = tempfile::tempdir().unwrap();
    let dest = tempfile::tempdir().unwrap();
    let json = source.path().join("theme.json");
    let (editor, cx) = navigation_fixture(&dest, cx);
    let data = serde_json::json!({"format":"rea.theme.v1","name":"异地主题","rules":[{"from":"#FFFFFF","to":"#800A45FE","attribute":"fillColor"}],"exceptions":[{"package":"abcdefgh","component":"a1","object":"base","attribute":"fillColor"},{"package":"foreign","component":"missing","object":"base","attribute":"fillColor"}]});
    fs::write(&json, data.to_string()).unwrap();
    let xml = dest.path().join("assets/Basic/A.xml");
    let before = fs::read(&xml).unwrap();
    editor.update_in(cx, |v, w, _| w.focus(&v.canvas_focus));
    cx.run_until_parked();
    let click = |cx: &mut gpui::VisualTestContext, id: &'static str| {
        let pos = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"))
            .center();
        cx.simulate_click(pos, Modifiers::default());
        cx.run_until_parked();
    };
    cx.simulate_keystrokes("shift-c");
    cx.run_until_parked();
    click(cx, "theme-library");
    let preview = |cx: &mut gpui::VisualTestContext| {
        editor.update_in(cx, |v, _, cx| v.review_theme_file(&json, cx));
        cx.run_until_parked();
    };
    preview(cx);
    click(cx, "import-cancel");
    editor.read_with(cx, |v, _| {
        assert_eq!(ThemeLibrary::load(&v.ws).unwrap().entries().count(), 0);
        assert_eq!(ThemeExceptions::load(&v.ws).unwrap().entries().count(), 0);
    });
    preview(cx);
    click(cx, "import-toggle");
    click(cx, "import-confirm");
    editor.read_with(cx, |v, _| {
        let saved = ThemeLibrary::load(&v.ws).unwrap();
        let (name, rules) = saved.entries().next().unwrap();
        assert_eq!(name, "异地主题");
        assert_eq!(rules[0].2, [10, 69, 254, 128]);
        assert_eq!(ThemeExceptions::load(&v.ws).unwrap().entries().count(), 0);
        assert!(!v.ws.any_dirty());
        assert_eq!(fs::read(&xml).unwrap(), before);
    });
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn theme_transfer_window(cx: &mut gpui::TestAppContext) {
    use crate::workspace::{ThemeExceptions, ThemeLibrary};
    let temp = tempfile::tempdir().unwrap();
    let (editor, cx) = navigation_fixture(&temp, cx);
    editor.update_in(cx, |v, w, cx| {
        let ws = &v.ws;
        let a = ws.doc().unwrap().entry;
        ThemeLibrary::load(ws)
            .unwrap()
            .save(
                ws,
                "暮蓝",
                vec![([255; 4], Some("fillColor".into()), [0, 0, 255, 128])],
            )
            .unwrap();
        ThemeExceptions::load(ws)
            .unwrap()
            .update(
                ws,
                "暮蓝",
                ["base", "deleted"]
                    .into_iter()
                    .map(|id| (ThemeExceptions::key(ws, a, id, "fillColor"), true)),
            )
            .unwrap();
        w.focus(&v.canvas_focus);
        cx.notify();
    });
    cx.run_until_parked();
    let click = |cx: &mut gpui::VisualTestContext, id: &'static str| {
        let pos = cx.debug_bounds(id).unwrap().center();
        cx.simulate_click(pos, Modifiers::default());
        cx.run_until_parked();
    };
    cx.simulate_keystrokes("shift-c");
    cx.run_until_parked();
    click(cx, "theme-library");
    let name = editor.update_in(cx, |v, _, cx| v.test_theme_transfer(temp.path(), cx));
    cx.run_until_parked();
    assert!(cx.debug_bounds("import-confirm").is_none());
    name.update(cx, |f, cx| f.set("蓝色副本".into(), cx));
    cx.run_until_parked();
    click(cx, "import-confirm");
    editor.read_with(cx, |v, _| {
        let ws = &v.ws;
        let lib = ThemeLibrary::load(ws).unwrap();
        assert_eq!(lib.entries().count(), 2);
        let ex = ThemeExceptions::load(ws).unwrap();
        assert_eq!(ex.entries().filter(|(n, _)| *n == "蓝色副本").count(), 1);
        assert_eq!(ex.entries().count(), 3);
        assert!(!ws.any_dirty());
    });
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn theme_exception_manager_window(cx: &mut gpui::TestAppContext) {
    use crate::workspace::ThemeExceptions;
    let temp = tempfile::tempdir().unwrap();
    let (editor, cx) = navigation_fixture(&temp, cx);
    editor.update_in(cx, |v, w, cx| {
        let ws = &v.ws;
        let a = ws.doc().unwrap().entry;
        let b = ws.entries.iter().position(|e| e.id == "b1").unwrap();
        let mut saved = ThemeExceptions::load(ws).unwrap();
        let keys = [
            (a, "base", "fillColor"),
            (a, "base", "lineColor"),
            (a, "deleted", "color"),
            (b, "fill", "fillColor"),
        ];
        saved
            .update(
                ws,
                "暮蓝",
                keys.into_iter()
                    .map(|(entry, id, key)| (ThemeExceptions::key(ws, entry, id, key), true)),
            )
            .unwrap();
        saved
            .update(
                ws,
                "金",
                std::iter::once((ThemeExceptions::key(ws, a, "tail", "fillColor"), true)),
            )
            .unwrap();
        w.focus(&v.canvas_focus);
        cx.notify();
    });
    cx.run_until_parked();
    let click = |cx: &mut gpui::VisualTestContext, id: &'static str| {
        let pos = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"))
            .center();
        cx.simulate_click(pos, Modifiers::default());
        cx.run_until_parked();
    };
    cx.simulate_keystrokes("shift-c");
    cx.run_until_parked();
    click(cx, "theme-library");
    click(cx, "theme-exceptions");
    let query = editor.read_with(cx, |v, _| v.exception_search());
    let search = |cx: &mut gpui::VisualTestContext, q: &str| {
        query.update(cx, |f, cx| f.set(q.into(), cx));
        cx.run_until_parked();
    };
    let count = |cx: &mut gpui::VisualTestContext| {
        editor.read_with(cx, |v, _| {
            ThemeExceptions::load(&v.ws).unwrap().entries().count()
        })
    };
    click(cx, "except-invalid");
    click(cx, "except-all");
    click(cx, "except-restore");
    assert_eq!(count(cx), 5);
    click(cx, "except-restore");
    assert_eq!(count(cx), 3);
    click(cx, "except-invalid");
    search(cx, "A.xml base 填充");
    click(cx, "except-all");
    search(cx, "暮蓝 fillColor");
    click(cx, "except-all");
    click(cx, "except-restore");
    click(cx, "except-restore");
    assert_eq!(count(cx), 1);
    click(cx, "except-back");
    editor.read_with(cx, |v, _| {
        assert!(!v.ws.any_dirty());
        let saved = ThemeExceptions::load(&v.ws).unwrap();
        assert_eq!(saved.entries().next().unwrap().0, "金");
    });
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn skin_property_exclusion_window(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let (editor, cx) = navigation_fixture(&temp, cx);
    let path = temp.path().join("assets/Basic/A.xml");
    editor.update_in(cx, |v, w, cx| {
        v.ws.select_only(0);
        v.ws.save("lineColor", "#123456").unwrap();
        v.ws.flush_tabs(&[v.ws.active]).unwrap();
        let mut lib = crate::workspace::ThemeLibrary::load(&v.ws).unwrap();
        lib.save(
            &v.ws,
            "区分填充和描边",
            vec![
                (
                    [255, 255, 255, 255],
                    Some("fillColor".into()),
                    [0, 255, 255, 255],
                ),
                (
                    [18, 52, 86, 255],
                    Some("lineColor".into()),
                    [255, 255, 0, 255],
                ),
            ],
        )
        .unwrap();
        v.begin_skin(vec![v.ws.doc().unwrap().entry], w, cx);
    });
    cx.run_until_parked();
    let before = fs::read_to_string(&path).unwrap();
    let click = |cx: &mut gpui::VisualTestContext, id: &'static str| {
        let pt = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"))
            .center();
        cx.simulate_click(pt, Modifiers::default());
        cx.run_until_parked();
    };
    click(cx, "skin-scheme-0");
    click(cx, "region-item-0");
    if editor.read_with(cx, |v, _| v.skin_sources().len()) == 1 {
        click(cx, "skin-trace-more");
    }
    editor.read_with(cx, |v, _| {
        let lines = v.skin_sources();
        assert_eq!(lines.len(), 2);
        assert!(lines[1].1.ends_with("fillColor"), "{lines:?}");
    });
    click(cx, "skin-omit-1");
    editor.read_with(cx, |v, _| {
        assert_eq!(
            v.skin_comparison().4,
            1,
            "omitting fill should leave the stroke; sources: {:?}",
            v.skin_sources()
        );
        assert_eq!(v.skin_pixel(10, 10, 200), [255, 255, 255, 255]);
        assert_eq!(v.skin_pixel(0, 10, 200), [0, 255, 255, 255]);
        assert_eq!(v.skin_comparison().4, 1);
        assert!(!v.ws.any_dirty());
    });
    click(cx, "skin-save-exceptions");
    click(cx, "skin-cancel");
    editor.update_in(cx, |v, w, cx| {
        use crate::workspace::ThemeExceptions;
        let ws = &v.ws;
        let mut saved = ThemeExceptions::load(ws).unwrap();
        let key = ThemeExceptions::key(ws, ws.doc().unwrap().entry, "base", "fillColor");
        let b = ws.entries.iter().position(|e| e.id == "b1").unwrap();
        let other = ThemeExceptions::key(ws, b, "fill", "fillColor");
        assert!(saved.contains("区分填充和描边", &key));
        assert!(!saved.contains("其他主题", &key));
        let mut stale = saved.clone();
        saved
            .update(ws, "区分填充和描边", std::iter::once((other, true)))
            .unwrap();
        assert!(stale
            .update(ws, "区分填充和描边", std::iter::once((key, false)))
            .is_err());
        w.focus(&v.canvas_focus);
        cx.notify();
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("shift-c");
    cx.run_until_parked();
    click(cx, "theme-library");
    click(cx, "theme-load-0");
    editor.read_with(cx, |v, _| {
        let frame = v.preview.live.as_ref().unwrap().frame.as_bytes(0).unwrap();
        let i = 4 * (10 * 200 + 10);
        let j = 4 * 10 * 200;
        assert_eq!(&frame[i..i + 4], &[255, 255, 255, 255]);
        assert_eq!(&frame[j..j + 4], &[0, 255, 255, 255]);
        assert!(!v.ws.any_dirty());
    });
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    let reopen = |cx: &mut gpui::VisualTestContext| {
        editor.update_in(cx, |v, w, cx| {
            assert!(!v.ws.any_dirty());
            v.begin_skin(vec![v.ws.doc().unwrap().entry], w, cx);
        });
        cx.run_until_parked();
        click(cx, "skin-scheme-0");
    };
    reopen(cx);
    editor.read_with(cx, |v, _| {
        assert_eq!(v.skin_comparison().4, 1);
        assert_eq!(v.skin_pixel(10, 10, 200), [255, 255, 255, 255]);
    });
    click(cx, "skin-restore-1");
    click(cx, "skin-save-exceptions");
    click(cx, "skin-cancel");
    reopen(cx);
    editor.read_with(cx, |v, _| assert_eq!(v.skin_comparison().4, 2));
    let project = fgui_model::Project::open(temp.path())
        .unwrap()
        .with_journal_dir(temp.path().join("logs"));
    let reopened = Workspace::editor(project);
    let saved = crate::workspace::ThemeExceptions::load(&reopened).unwrap();
    let key = |id: &str, object: &str| {
        crate::workspace::ThemeExceptions::key(
            &reopened,
            reopened.entries.iter().position(|e| e.id == id).unwrap(),
            object,
            "fillColor",
        )
    };
    assert!(saved.contains("区分填充和描边", &key("b1", "fill")));
    assert!(!saved.contains("区分填充和描边", &key("a1", "base")));
    click(cx, "region-item-0");
    if editor.read_with(cx, |v, _| v.skin_sources().len()) == 1 {
        click(cx, "skin-trace-more");
    }
    click(cx, "skin-omit-1");
    click(cx, "skin-apply");
    editor.update_in(cx, |v, _, _| {
        let el = &v.ws.doc().unwrap().elements[0];
        assert_eq!(el.attrs["fillColor"], "#ffffff");
        assert_eq!(el.attrs["lineColor"], "#FFFF00");
        assert_eq!(fs::read_to_string(&path).unwrap(), before);
        v.ws.history(false).unwrap();
        assert!(!v.ws.any_dirty());
        v.ws.history(true).unwrap();
        v.ws.flush_tabs(&[v.ws.active]).unwrap();
        let xml = fs::read_to_string(&path).unwrap();
        assert!(xml.contains("#FFFF00") && xml.contains("#ffffff") && !xml.contains("#00FFFF"));
    });
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn batch_skin_window(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let (editor, cx) = navigation_fixture(&temp, cx);
    let path = temp.path().join("assets/Basic/B.xml");
    let base = fs::read_to_string(&path).unwrap();
    editor.update_in(cx, |v, _, _| {
        let mut lib = crate::workspace::ThemeLibrary::load(&v.ws).unwrap();
        lib.save(
            &v.ws,
            "暮蓝",
            vec![
                (
                    [255, 255, 255, 255],
                    Some("fillColor".into()),
                    [0, 255, 255, 255],
                ),
                ([0, 255, 0, 255], None, [0, 0, 255, 255]),
            ],
        )
        .unwrap();
    });
    let click = |cx: &mut gpui::VisualTestContext, id: &'static str| {
        let pt = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"))
            .center();
        cx.simulate_click(pt, Modifiers::default());
        cx.run_until_parked();
    };
    let start = |cx: &mut gpui::VisualTestContext| {
        editor.update_in(cx, |v, w, cx| {
            let indices = v.skin_targets(&crate::desktop::pointer::Target::Folder("Basic".into()));
            assert_eq!(indices.len(), 2);
            v.begin_skin(indices, w, cx);
        });
        cx.run_until_parked();
        click(cx, "skin-scheme-0");
    };
    editor.update_in(cx, |v, _, cx| {
        let i = v.ws.doc().unwrap().entry;
        v.ws.set_split_library(true);
        v.reveal_resource(i, cx);
        v.ws.split_library.as_mut().unwrap().select_all(true);
        cx.notify();
    });
    cx.run_until_parked();
    let pos = cx.debug_bounds("file-0").expect("split file").center();
    cx.simulate_mouse_move(pos, None, Modifiers::default());
    cx.simulate_mouse_down(pos, MouseButton::Right, Modifiers::default());
    cx.simulate_mouse_up(pos, MouseButton::Right, Modifiers::default());
    cx.run_until_parked();
    click(cx, "context-batch-skin");
    click(cx, "skin-scheme-0");
    editor.read_with(cx, |v, _| {
        assert_eq!(v.skin_pixel(10, 10, 200), [255, 255, 0, 255]);
        assert_eq!(
            v.skin_pixel(30, 30, 200),
            [255, 0, 0, 255],
            "child uses its preview draft"
        );
    });
    let jump = |cx: &mut gpui::VisualTestContext, key: &str| {
        cx.simulate_keystrokes(key);
        cx.run_until_parked();
        editor.read_with(cx, |v, _| v.skin_probe().unwrap())
    };
    let sources = |cx: &mut gpui::VisualTestContext| {
        if cx.debug_bounds("skin-trace-more").is_some()
            && editor.read_with(cx, |v, _| v.skin_sources().is_empty())
        {
            click(cx, "skin-trace-more");
        }
        editor.read_with(cx, |v, _| v.skin_sources())
    };
    let first = jump(cx, "tab");
    assert_eq!(first, ([1, 1], [255, 255, 255, 255], [0, 255, 255, 255]));
    editor.read_with(cx, |v, _| assert_eq!(v.skin_loupe(), 16));
    let parent_source = sources(cx);
    assert_eq!(parent_source.len(), 1);
    assert!(parent_source[0].0.ends_with("A.xml"));
    assert_eq!(parent_source[0].1, "base [base] · fillColor");
    assert_eq!(parent_source[0].2, "填充：#FFFFFF → #00FFFF · 324 px");
    let second = jump(cx, "tab");
    let child_source = sources(cx);
    assert_eq!(child_source.len(), 1);
    assert!(child_source[0].0.ends_with("B.xml"));
    assert_eq!(child_source[0].1, "graph [fill] · fillColor");
    assert_eq!(child_source[0].2, "全部：#00FF00 → #0000FF · 2204 px");
    assert_eq!(second, ([21, 21], [0, 255, 0, 255], [0, 0, 255, 255]));
    click(cx, "skin-omit-1");
    editor.read_with(cx, |v, _| {
        assert_eq!(v.skin_comparison().3, 1);
        assert_eq!(v.skin_pixel(30, 30, 200), [0, 255, 0, 255]);
        assert!(v.skin_sources().is_empty());
    });
    click(cx, "skin-restore-1");
    editor.read_with(cx, |v, _| {
        assert_eq!(v.skin_pixel(30, 30, 200), [255, 0, 0, 255])
    });
    assert_eq!(jump(cx, "tab"), first);
    assert_eq!(jump(cx, "shift-tab"), second);
    click(cx, "region-desc");
    let row = cx.debug_bounds("region-item-1").unwrap().center();
    cx.simulate_mouse_move(row, None, Modifiers::default());
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        assert_eq!(v.skin_link(), (Some(0), Some([1, 1, 19, 19])));
        assert_eq!(v.skin_probe(), Some(second));
    });
    let area = cx.debug_bounds("skin-divider").unwrap();
    let scale = (f32::from(area.size.width) / 200.).min(f32::from(area.size.height) / 120.);
    let at = point(
        area.center().x - px(89.5 * scale),
        area.center().y - px(49.5 * scale),
    );
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.run_until_parked();
    cx.simulate_click(at, Modifiers::default());
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        assert_eq!(v.skin_link(), (Some(1), None));
        assert_eq!(v.skin_probe().unwrap().0, [10, 10]);
        assert_eq!(v.skin_comparison().2, 0.5);
    });
    click(cx, "region-item-0");
    editor.read_with(cx, |v, _| assert_eq!(v.skin_probe(), Some(second)));
    assert_eq!(jump(cx, "tab"), first);
    click(cx, "region-large");
    assert_eq!(jump(cx, "tab"), second);
    assert_eq!(jump(cx, "shift-tab"), second);
    click(cx, "region-small");
    click(cx, "region-item-0");
    editor.read_with(cx, |v, _| {
        assert_eq!(v.skin_probe(), Some(first));
        assert!(!v.ws.any_dirty());
        assert_eq!(v.skin_comparison().3, 2);
    });
    assert_eq!(jump(cx, "tab"), first);
    click(cx, "region-all");
    click(cx, "region-asc");
    click(cx, "region-item-1");
    editor.read_with(cx, |v, _| assert_eq!(v.skin_probe(), Some(second)));
    click(cx, "region-scan");
    click(cx, "probe-free");
    click(cx, "skin-loupe-8");
    editor.read_with(cx, |v, _| assert_eq!(v.skin_loupe(), 8));
    let slider = cx.debug_bounds("skin-divider").unwrap();
    // Sample a green child through the parent, then keep its source coordinate while comparing.
    let fit = (f32::from(slider.size.width) / 200.).min(f32::from(slider.size.height) / 120.);
    let pt = point(
        slider.center().x - px(69.5 * fit),
        slider.center().y - px(29.5 * fit),
    );
    cx.simulate_mouse_move(pt, None, Modifiers::default());
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        assert_eq!(
            v.skin_probe(),
            Some(([30, 30], [0, 255, 0, 255], [0, 0, 255, 255]))
        )
    });
    let nudge = |cx: &mut gpui::VisualTestContext, keys: &str| {
        cx.simulate_keystrokes(keys);
        cx.run_until_parked();
        editor.read_with(cx, |v, _| v.skin_probe().unwrap())
    };
    assert_eq!(
        nudge(cx, "right").0,
        [30, 30],
        "hover alone does not move the sample"
    );
    cx.simulate_mouse_down(pt, MouseButton::Right, Modifiers::default());
    cx.simulate_mouse_up(pt, MouseButton::Right, Modifiers::default());
    cx.run_until_parked();
    for n in ["skin-loupe-16", "skin-loupe-32"] {
        click(cx, n);
    }
    editor.read_with(cx, |v, _| {
        assert_eq!(v.skin_loupe(), 32);
        assert_eq!(v.skin_probe().unwrap().0, [30, 30]);
    });
    click(cx, "probe-copy-2");
    let border = nudge(cx, "shift-left");
    assert_eq!(border.0, [20, 30]);
    assert_eq!(border.1, border.2, "unmodified one-pixel stroke");
    assert_eq!(
        nudge(cx, "right"),
        ([21, 30], [0, 255, 0, 255], [0, 0, 255, 255])
    );
    assert_eq!(nudge(cx, "shift-up shift-up shift-up up").0, [21, 0]);
    assert_eq!(nudge(cx, "shift-left shift-left shift-left left").0, [0, 0]);
    assert_eq!(
        nudge(
            cx,
            "shift-right shift-right shift-right shift-down shift-down shift-down"
        )
        .0,
        [30, 30]
    );
    assert_eq!(nudge(cx, "down").0, [30, 31]);
    assert_eq!(nudge(cx, "up").0, [30, 30]);
    editor.read_with(cx, |v, _| {
        assert!(!v.ws.any_dirty());
        assert_eq!(v.skin_loupe(), 32);
    });

    editor.read_with(cx, |v, _| assert_eq!(v.skin_probe().unwrap().0, [30, 30]));

    let down = slider.center();
    let mut right = down;
    right.x = slider.origin.x + slider.size.width + px(12.);
    cx.simulate_mouse_down(down, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_move(right, Some(MouseButton::Left), Modifiers::default());
    cx.simulate_mouse_up(right, MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        assert_eq!(v.skin_comparison(), (false, false, 1., 2, 2))
    });
    cx.simulate_mouse_down(down, MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        let (_, dragging, x, _, _) = v.skin_comparison();
        assert!(dragging && (x - 0.5).abs() < 0.01);
    });
    cx.simulate_mouse_up(down, MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    let scroll = |cx: &mut gpui::VisualTestContext, position: Point<Pixels>| {
        cx.simulate_event(gpui::ScrollWheelEvent {
            position,
            delta: gpui::ScrollDelta::Pixels(point(px(0.), px(120.))),
            modifiers: Modifiers::default(),
            touch_phase: gpui::TouchPhase::Moved,
        });
        cx.run_until_parked();
    };
    let mut anchor = down;
    anchor.x += px(40.);
    scroll(cx, anchor);
    let zoomed = editor.read_with(cx, |v, _| v.skin_inspection());
    assert_eq!(zoomed.0, 2.);
    assert!(zoomed.1[0] > 0.5);
    let mut drag = anchor;
    drag.x += px(22.);
    drag.y += px(16.);
    cx.simulate_mouse_down(anchor, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_move(drag, Some(MouseButton::Left), Modifiers::default());
    cx.simulate_mouse_up(drag, MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    let panned = editor.read_with(cx, |v, _| {
        let (_, dragging, ratio, _, _) = v.skin_comparison();
        assert!(!dragging && (ratio - 0.5).abs() < 0.01);
        v.skin_inspection()
    });
    assert!(panned.1[0] < zoomed.1[0] && panned.1[1] < zoomed.1[1]);
    cx.simulate_mouse_down(down, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(anchor, MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        assert_eq!(v.skin_inspection(), panned);
        assert!(v.skin_comparison().2 > 0.5);
    });
    click(cx, "skin-mode");
    editor.read_with(cx, |v, _| assert!(v.skin_comparison().0));
    editor.read_with(cx, |v, _| assert_eq!(v.skin_inspection(), panned));
    click(cx, "skin-mode");
    editor.read_with(cx, |v, _| assert!(!v.skin_comparison().0));
    click(cx, "skin-diff-only");
    // The default 1px stroke doesn't change: 18×18 + 58×38 = 2528 fill pixels.
    editor.read_with(cx, |v, _| {
        for x in [0, 19] {
            assert_eq!(v.skin_diff(10 * 200 + x).3, [0; 4]);
        }
        for x in [20, 79] {
            assert_eq!(v.skin_diff(30 * 200 + x).3, [0; 4]);
        }
        for x in [21, 78] {
            assert_eq!(v.skin_diff(30 * 200 + x).3, [45, 183, 255, 255]);
        }
    });
    let parent = 10 * 200 + 10;
    let child = 30 * 200 + 30;
    let tail = 100 * 200 + 160;
    editor.read_with(cx, |v, _| {
        assert_eq!(
            v.skin_diff(tail),
            ("变化 2528 / 24000 像素 · 10.53%".into(), true, 70, [0; 4])
        );
        assert_eq!(v.skin_diff(parent).3, [45, 183, 255, 255]);
        assert_eq!(v.skin_diff(child).3, v.skin_diff(parent).3);
        assert!(!v.ws.any_dirty());
    });
    click(cx, "skin-strength-100");
    editor.read_with(cx, |v, _| assert_eq!(v.skin_diff(parent).2, 100));
    click(cx, "skin-diff-overlay");
    click(cx, "skin-strength-35");
    editor.read_with(cx, |v, _| {
        let (label, only, strength, _) = v.skin_diff(parent);
        assert_eq!(label, "变化 2528 / 24000 像素 · 10.53%");
        assert!(!only);
        assert_eq!(strength, 35);
    });
    click(cx, "skin-diff-only");
    click(cx, "skin-check-1");
    editor.read_with(cx, |v, _| {
        assert_eq!(
            v.skin_diff(child),
            ("变化 324 / 24000 像素 · 1.35%".into(), true, 35, [0; 4])
        );
        assert_eq!(
            v.skin_pixel(30, 30, 200),
            [0, 255, 0, 255],
            "unchecked child in selected parent"
        );
        assert_eq!(v.skin_pixel(10, 10, 200), [255, 255, 0, 255]);
    });
    editor.read_with(cx, |v, _| assert_eq!(v.skin_comparison().4, 1));
    editor.read_with(cx, |v, _| {
        assert_eq!(
            v.skin_probe(),
            Some(([30, 30], [0, 255, 0, 255], [0, 255, 0, 255]))
        )
    });
    click(cx, "skin-none");
    assert_eq!(
        jump(cx, "tab").0,
        [30, 30],
        "empty mask keeps the existing pin"
    );
    editor.read_with(cx, |v, _| {
        assert_eq!(v.skin_diff(parent).0, "变化 0 / 24000 像素 · 0.00%")
    });
    editor.read_with(cx, |v, _| assert_eq!(v.skin_comparison().3, 0));
    editor.read_with(cx, |v, _| {
        assert_eq!(v.skin_pixel(10, 10, 200), [255, 255, 255, 255])
    });
    click(cx, "skin-all");
    editor.read_with(cx, |v, _| {
        assert_eq!(v.skin_diff(child).3, [45, 183, 255, 255])
    });
    editor.read_with(cx, |v, _| assert_eq!(v.skin_inspection(), panned));
    let mid = cx.debug_bounds("skin-divider").unwrap().center();
    cx.simulate_event(MouseDownEvent {
        position: mid,
        button: MouseButton::Left,
        click_count: 2,
        modifiers: Modifiers::default(),
        first_mouse: false,
    });
    cx.simulate_mouse_up(mid, MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    editor.read_with(cx, |v, _| assert_eq!(v.skin_inspection(), (1., [0.5; 2])));
    scroll(cx, mid);
    click(cx, "skin-fit");
    editor.read_with(cx, |v, _| assert_eq!(v.skin_inspection().0, 1.));
    scroll(cx, mid);
    editor.read_with(cx, |v, _| assert_eq!(v.skin_loupe(), 32));
    click(cx, "skin-loupe-0");
    editor.read_with(cx, |v, _| {
        assert_eq!(v.skin_loupe(), 0);
        assert_eq!(v.skin_probe().unwrap().0, [30, 30]);
    });
    assert_eq!(jump(cx, "shift-tab"), second);
    editor.read_with(cx, |v, _| {
        let (zoom, center) = v.skin_inspection();
        assert!(zoom > 1.);
        assert_eq!(center, [21.5 / 200., 21.5 / 120.]);
        assert!(!v.ws.any_dirty());
    });
    click(cx, "skin-diff-off");
    click(cx, "skin-row-1");
    editor.read_with(cx, |v, _| assert!(v.skin_probe().is_none()));
    editor.read_with(cx, |v, _| assert_eq!(v.skin_inspection().0, 1.));
    editor.read_with(cx, |v, _| {
        assert_eq!(v.skin_pixel(10, 10, 60), [255, 0, 0, 255])
    });
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        assert!(v.batch_skin.is_none());
        assert!(!v.ws.any_dirty());
        assert_eq!(v.ws.tabs.len(), 1);
    });
    start(cx);
    fs::write(&path, format!("{base}\n")).unwrap();
    click(cx, "skin-apply");
    editor.read_with(cx, |v, _| {
        assert!(v.batch_skin.is_some());
        assert!(!v.ws.any_dirty());
        assert_eq!(v.ws.tabs.len(), 1);
    });
    click(cx, "skin-cancel");
    fs::write(&path, &base).unwrap();
    start(cx);
    click(cx, "skin-check-1");
    click(cx, "skin-apply");
    editor.update_in(cx, |v, _, _| {
        assert_eq!(v.ws.tabs.len(), 1);
        assert!(v.ws.tabs[0].dirty);
        assert_eq!(v.ws.tabs[0].elements[0].attrs["fillColor"], "#00FFFF");
        assert_eq!(fs::read_to_string(&path).unwrap(), base);
        v.ws.history(false).unwrap();
        assert!(!v.ws.any_dirty());
    });
    start(cx);
    click(cx, "skin-apply");
    editor.update_in(cx, |v, _, _| {
        assert!(v.batch_skin.is_none());
        assert_eq!(v.ws.tabs.len(), 2);
        assert!(v.ws.tabs.iter().all(|t| t.dirty));
        assert_eq!(v.ws.tabs[0].elements[0].attrs["fillColor"], "#00FFFF");
        assert_eq!(v.ws.tabs[1].elements[0].attrs["fillColor"], "#0000FF");
        assert_eq!(fs::read_to_string(&path).unwrap(), base);
        for i in 0..2 {
            v.ws.active = i;
            v.ws.history(false).unwrap();
            assert!(!v.ws.tabs[i].dirty);
            v.ws.history(true).unwrap();
        }
        v.ws.flush_tabs(&[0, 1]).unwrap();
        assert!(fs::read_to_string(&path).unwrap().contains("#0000FF"));
    });
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn theme_library_window(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let (editor, cx) = navigation_fixture(&temp, cx);
    editor.update_in(cx, |v, w, cx| {
        v.ws.select_only(0);
        v.ws.save("fillColor", "#00ff00").unwrap();
        v.ws.flush_tabs(&[v.ws.active]).unwrap();
        w.focus(&v.canvas_focus);
        cx.notify();
    });
    cx.run_until_parked();
    let click = |cx: &mut gpui::VisualTestContext, id: &'static str| {
        let pt = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"))
            .center();
        cx.simulate_click(pt, Modifiers::default());
        cx.run_until_parked();
    };
    let key = |cx: &mut gpui::VisualTestContext, k: &str| {
        cx.simulate_keystrokes(k);
        cx.run_until_parked();
    };
    key(cx, "shift-c");
    click(cx, "scan-filter-fill");
    for (id, value) in [("scan-color-0", "#0000FF"), ("scan-color-1", "#FFAA00")] {
        click(cx, id);
        let field = editor.read_with(cx, |v, _| {
            v.preview.stage.scan.as_ref().unwrap().input.clone()
        });
        field.update(cx, |f, cx| f.set(value.into(), cx));
        cx.run_until_parked();
        click(cx, "scan-pin");
    }
    click(cx, "theme-library");
    let name = editor.read_with(cx, |v, _| {
        v.preview
            .stage
            .scan
            .as_ref()
            .unwrap()
            .library
            .as_ref()
            .unwrap()
            .name
            .clone()
    });
    name.update(cx, |f, cx| f.set("冰蓝".into(), cx));
    cx.run_until_parked();
    click(cx, "theme-save");
    let reopened = Workspace::editor(
        fgui_model::Project::open(temp.path())
            .unwrap()
            .with_journal_dir(temp.path().join("logs")),
    );
    let mut saved = crate::workspace::ThemeLibrary::load(&reopened).unwrap();
    let rules = saved.entries().next().unwrap().1.clone();
    assert_eq!(rules.len(), 2);
    assert_eq!(rules[0].1.as_deref(), Some("fillColor"));
    assert!(saved.save(&reopened, "冰蓝", rules).is_err());
    key(cx, "escape");
    key(cx, "escape");
    editor.update_in(cx, |v, w, cx| {
        assert!(!v.ws.any_dirty());
        let i = v.ws.entries.iter().position(|e| e.id == "b1").unwrap();
        v.open_tab(i, cx);
        w.focus(&v.canvas_focus);
        cx.notify();
    });
    cx.run_until_parked();
    for commit in [false, true] {
        key(cx, "shift-c");
        click(cx, "theme-library");
        click(cx, "theme-load-0");
        editor.read_with(cx, |v, _| {
            assert!(!v.ws.any_dirty());
            let offset = (10 * 60 + 10) * 4;
            let bytes = v.preview.live.as_ref().unwrap().frame.as_bytes(0).unwrap();
            assert_eq!(&bytes[offset..offset + 4], &[255, 0, 0, 255]);
        });
        if commit {
            click(cx, "scan-apply");
        } else {
            key(cx, "escape");
            editor.read_with(cx, |v, _| assert!(!v.ws.any_dirty()));
        }
    }
    editor.read_with(cx, |v, _| {
        assert_eq!(
            v.ws.doc().unwrap().elements[0].attrs["fillColor"],
            "#0000FF"
        )
    });
    editor.update_in(cx, |v, _, cx| v.history(false, cx));
    cx.run_until_parked();
    editor.read_with(cx, |v, _| assert!(!v.ws.any_dirty()));
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn color_theme_window(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let (editor, cx) = navigation_fixture(&temp, cx);
    editor.update_in(cx, |v, w, cx| {
        v.ws.select_only(0);
        v.ws.save("fillColor", "#0000ff").unwrap();
        v.ws.flush_tabs(&[v.ws.active]).unwrap();
        w.focus(&v.canvas_focus);
        cx.notify();
    });
    cx.run_until_parked();
    let click = |cx: &mut gpui::VisualTestContext, id: &'static str| {
        let pt = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"))
            .center();
        cx.simulate_click(pt, Modifiers::default());
        cx.run_until_parked();
    };
    let set = |cx: &mut gpui::VisualTestContext, value: &str| {
        let input = editor.read_with(cx, |v, _| {
            v.preview.stage.scan.as_ref().unwrap().input.clone()
        });
        input.update(cx, |f, cx| f.set(value.into(), cx));
        cx.run_until_parked();
    };
    let swapped = |cx: &mut gpui::VisualTestContext| {
        editor.read_with(cx, |v, _| {
            assert!(!v.ws.any_dirty());
            let pixels = v.preview.live.as_ref().unwrap().frame.as_bytes(0).unwrap();
            for (i, c) in [
                (10 * 200 + 10, [0, 0, 255, 255]),
                (100 * 200 + 160, [255, 0, 0, 255]),
            ] {
                assert_eq!(&pixels[4 * i..4 * i + 4], &c);
            }
        })
    };
    cx.simulate_keystrokes("shift-c");
    cx.run_until_parked();
    click(cx, "scan-color-0");
    set(cx, "#FF0000");
    click(cx, "scan-pin");
    click(cx, "scan-color-1");
    set(cx, "#0000FF");
    swapped(cx);
    click(cx, "scan-pin");
    swapped(cx);
    click(cx, "theme-edit-0");
    set(cx, "#invalid");
    editor.read_with(cx, |v, _| {
        assert!(v.preview.live.is_none());
        assert!(!v.ws.any_dirty());
    });
    set(cx, "#ff0000");
    click(cx, "scan-pin");
    click(cx, "theme-remove-1");
    editor.read_with(cx, |v, _| {
        let p = v.preview.live.as_ref().unwrap().frame.as_bytes(0).unwrap();
        let offset = (100 * 200 + 160) * 4;
        assert_eq!(&p[offset..offset + 4], &[0, 0, 255, 255]);
    });
    click(cx, "scan-color-1");
    set(cx, "#0000FF");
    swapped(cx);
    click(cx, "scan-apply");
    editor.read_with(cx, |v, _| {
        let el = &v.ws.doc().unwrap().elements;
        assert_eq!(el[0].attrs["fillColor"], "#FF0000");
        assert_eq!(el[2].attrs["fillColor"], "#0000FF");
        assert!(v.preview.live.is_none());
    });
    editor.update_in(cx, |v, _, cx| v.history(false, cx));
    cx.run_until_parked();
    editor.read_with(cx, |v, _| assert!(!v.ws.any_dirty()));
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn color_scan_window(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let (editor, cx) = navigation_fixture(&temp, cx);
    editor.update_in(cx, |v, w, cx| {
        v.ws.select_only(2);
        v.ws.save("fillColor", "#FFFFFFFF").unwrap();
        v.ws.save("lineColor", "#ffffff").unwrap();
        v.ws.flush_tabs(&[v.ws.active]).unwrap();
        v.ws.select_only(0);
        w.focus(&v.canvas_focus);
        cx.notify();
    });
    cx.run_until_parked();
    let click = |cx: &mut gpui::VisualTestContext, id: &'static str| {
        let pt = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"))
            .center();
        cx.simulate_click(pt, Modifiers::default());
        cx.run_until_parked();
    };
    let key = |cx: &mut gpui::VisualTestContext, key: &str| {
        cx.simulate_keystrokes(key);
        cx.run_until_parked();
    };
    key(cx, "shift-c");
    click(cx, "scan-color-0");
    click(cx, "scan-place-1");
    editor.read_with(cx, |v, _| {
        assert_eq!(v.ws.doc().unwrap().selection(), vec![2])
    });
    click(cx, "scan-filter-fill");
    click(cx, "scan-picker");
    let input = editor.read_with(cx, |v, _| {
        v.preview.stage.picker.as_ref().unwrap().input.clone()
    });
    input.update(cx, |f, cx| f.set("#00FFFF".into(), cx));
    cx.run_until_parked();
    let preview = |cx: &mut gpui::VisualTestContext| {
        editor.read_with(cx, |v, _| {
            assert!(!v.ws.any_dirty());
            let frame = v.preview.live.as_ref().unwrap().frame.as_bytes(0).unwrap();
            for offset in [(10 * 200 + 10) * 4, (100 * 200 + 160) * 4] {
                assert_eq!(&frame[offset..offset + 4], &[255, 255, 0, 255]);
            }
        })
    };
    preview(cx);
    click(cx, "palette-use");
    preview(cx);
    key(cx, "escape");
    editor.read_with(cx, |v, _| {
        assert!(v.preview.live.is_none());
        assert!(!v.ws.any_dirty());
    });
    key(cx, "shift-c");
    click(cx, "scan-filter-fill");
    click(cx, "scan-color-0");
    let field = editor.read_with(cx, |v, _| {
        v.preview.stage.scan.as_ref().unwrap().input.clone()
    });
    field.update(cx, |f, cx| f.set("#00FFFF".into(), cx));
    cx.run_until_parked();
    preview(cx);
    click(cx, "scan-apply");
    editor.read_with(cx, |v, _| {
        let doc = v.ws.doc().unwrap();
        for i in [0, 2] {
            assert_eq!(
                doc.elements[i].attrs["fillColor"], "#00FFFF",
                "{}",
                v.status
            );
        }
        assert_eq!(doc.elements[2].attrs["lineColor"], "#ffffff");
    });
    editor.update_in(cx, |v, _, cx| v.history(false, cx));
    cx.run_until_parked();
    editor.read_with(cx, |v, _| assert!(!v.ws.any_dirty()));
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn palette_hsv_window(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let (editor, cx) = navigation_fixture(&temp, cx);
    editor.update_in(cx, |v, w, cx| {
        v.ws.select_only(0);
        v.edit_attribute("fillColor", "#ffffff", w, cx);
        cx.notify();
    });
    cx.run_until_parked();
    let click = |cx: &mut gpui::VisualTestContext, id: &'static str| {
        let pt = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"))
            .center();
        cx.simulate_click(pt, Modifiers::default());
        cx.run_until_parked();
    };
    let pixel = |cx: &mut gpui::VisualTestContext| {
        editor.read_with(cx, |v, _| {
            assert!(!v.ws.any_dirty());
            let offset = (10 * 200 + 10) * 4;
            v.preview.frame.as_ref().unwrap().as_bytes(0).unwrap()[offset..offset + 4].to_vec()
        })
    };
    let original = pixel(cx);
    click(cx, "palette-open");
    click(cx, "palette-hue");
    let bounds = cx.debug_bounds("palette-sv").unwrap();
    let end = bounds.origin + point(bounds.size.width + px(15.), px(-4.));
    cx.simulate_mouse_down(bounds.center(), MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    cx.simulate_mouse_move(end, Some(MouseButton::Left), Modifiers::default());
    cx.run_until_parked();
    editor.read_with(cx, |v, cx| {
        let picker = v.preview.stage.picker.as_ref().unwrap();
        assert_eq!(
            picker.input.read(cx).content.as_ref(),
            "#00FFFF",
            "outside drag {bounds:?} to {end:?}, preview {:?}",
            v.preview.group_input
        );
    });
    assert_eq!(pixel(cx), vec![255, 255, 0, 255]);
    cx.simulate_mouse_up(end, MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    click(cx, "palette-alpha");
    editor.read_with(cx, |v, cx| {
        let input = &v.preview.stage.picker.as_ref().unwrap().input;
        assert_eq!(input.read(cx).content.as_ref(), "#8000FFFF");
        assert_eq!(v.value.read(cx).content.as_ref(), "#ffffff");
    });
    click(cx, "palette-cancel");
    assert_eq!(pixel(cx), original);
    click(cx, "palette-open");
    click(cx, "palette-alpha");
    click(cx, "palette-use");
    editor.read_with(cx, |v, cx| {
        assert_eq!(v.value.read(cx).content.as_ref(), "#80FFFFFF");
        assert!(!v.ws.any_dirty());
    });
    click(cx, "stage-attribute");
    editor.read_with(cx, |v, _| {
        assert_eq!(
            v.ws.doc().unwrap().elements[0].attrs["fillColor"],
            "#80FFFFFF"
        )
    });
    editor.update_in(cx, |v, _, cx| v.history(false, cx));
    cx.run_until_parked();
    assert_eq!(pixel(cx), original);
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn palette_window(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let (editor, cx) = navigation_fixture(&temp, cx);
    editor.update_in(cx, |v, w, cx| {
        v.ws.select_only(0);
        v.ws.toggle_selection(2);
        v.preview.stage.view.actual_size = true;
        v.preview.stage.view.zoom = 2.;
        v.preview.stage.view.pan = [12., -8.];
        v.edit_attribute("fillColor", "", w, cx);
        cx.notify();
    });
    cx.run_until_parked();
    let click = |cx: &mut gpui::VisualTestContext, id: &'static str| {
        let pt = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"))
            .center();
        cx.simulate_click(pt, Modifiers::default());
        cx.run_until_parked();
    };
    click(cx, "palette-open");
    click(cx, "palette-sample");
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        assert!(!v.preview.stage.picker.as_ref().unwrap().sampling)
    });
    click(cx, "palette-sample");
    let pt = editor.read_with(cx, |v, _| {
        v.preview
            .stage
            .transform()
            .rect([150., 90., 20., 20.])
            .center()
    });
    cx.simulate_click(pt, Modifiers::default());
    cx.run_until_parked();
    let input = editor.read_with(cx, |v, cx| {
        let p = v.preview.stage.picker.as_ref().unwrap();
        assert_eq!(p.input.read(cx).content.as_ref(), "#FF0000");
        assert!(!v.ws.any_dirty());
        assert_eq!(v.ws.doc().unwrap().selection(), vec![0, 2]);
        p.input.clone()
    });
    input.update(cx, |f, cx| f.set("16,32,48,128".into(), cx));
    cx.run_until_parked();
    click(cx, "palette-favorite");
    click(cx, "palette-use");
    editor.read_with(cx, |v, cx| {
        assert_eq!(v.value.read(cx).content.as_ref(), "#80102030");
        assert!(!v.ws.any_dirty());
    });
    click(cx, "stage-attribute");
    editor.read_with(cx, |v, _| {
        let doc = v.ws.doc().unwrap();
        for i in [0, 2] {
            assert_eq!(
                doc.elements[i].attrs["fillColor"], "#80102030",
                "{}",
                v.status
            );
        }
    });
    editor.update_in(cx, |v, _, cx| v.history(false, cx));
    cx.run_until_parked();
    editor.read_with(cx, |v, _| assert!(!v.ws.any_dirty()));
    let reopened = Workspace::editor(
        fgui_model::Project::open(temp.path())
            .unwrap()
            .with_journal_dir(temp.path().join("logs")),
    );
    let colors = crate::workspace::Palette::load(&reopened).unwrap();
    assert_eq!(colors.favorites, vec![[16, 32, 48, 128]]);
    assert_eq!(colors.recent, colors.favorites);
    editor.update_in(cx, |v, w, cx| {
        v.ws.select_only(0);
        w.focus(&v.canvas_focus);
        cx.notify();
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("shift-b");
    cx.run_until_parked();
    for id in [
        "brush-palette-fillColor",
        "palette-favorites-0",
        "palette-use",
        "brush-presets",
        "preset-new",
        "preset-palette-fillColor",
        "palette-recent-0",
        "palette-use",
        "preset-save",
    ] {
        click(cx, id);
    }
    editor.read_with(cx, |v, _| {
        let library = crate::workspace::StyleLibrary::load(&v.ws).unwrap();
        let preset = library.get("base").unwrap();
        assert_eq!(
            preset
                .fields
                .iter()
                .find(|f| f.key == "fillColor")
                .unwrap()
                .value,
            "#80102030"
        );
        assert!(!v.ws.any_dirty());
    });
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn style_presets_window(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let (editor, cx) = navigation_fixture(&temp, cx);
    editor.update_in(cx, |v, w, cx| {
        v.ws.select_only(2);
        w.focus(&v.canvas_focus);
        cx.notify();
    });
    cx.run_until_parked();
    let click = |cx: &mut gpui::VisualTestContext, id: &'static str| {
        let pt = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"))
            .center();
        cx.simulate_click(pt, Modifiers::default());
        cx.run_until_parked();
    };
    cx.simulate_keystrokes("shift-b");
    cx.run_until_parked();
    for id in [
        "brush-alpha",
        "brush-lineSize",
        "brush-lineColor",
        "brush-presets",
        "preset-new",
    ] {
        click(cx, id);
    }
    let fields = |cx: &mut gpui::VisualTestContext| {
        editor.read_with(cx, |v, _| {
            let form = v
                .preview
                .stage
                .presets
                .as_ref()
                .unwrap()
                .edit
                .as_ref()
                .unwrap();
            assert_eq!(form.fields.len(), 1);
            (form.name.clone(), form.fields[0].2.clone())
        })
    };
    fields(cx)
        .0
        .update(cx, |f, cx| f.set("稀有边框".into(), cx));
    click(cx, "preset-save");
    click(cx, "preset-edit-0");
    let (name, value) = fields(cx);
    name.update(cx, |f, cx| f.set("金币底色".into(), cx));
    value.update(cx, |f, cx| f.set("#ffaa00".into(), cx));
    click(cx, "preset-save");
    let reopened = Workspace::editor(
        fgui_model::Project::open(temp.path())
            .unwrap()
            .with_journal_dir(temp.path().join("logs")),
    );
    let library = crate::workspace::StyleLibrary::load(&reopened).unwrap();
    assert!(library.get("稀有边框").is_err());
    assert_eq!(library.get("金币底色").unwrap().fields[0].value, "#ffaa00");
    editor.update_in(cx, |v, w, cx| {
        assert!(!v.ws.any_dirty());
        let i = v.ws.entries.iter().position(|e| e.id == "b1").unwrap();
        v.open_tab(i, cx);
        v.ws.select_only(0);
        w.focus(&v.canvas_focus);
        cx.notify();
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("shift-p");
    cx.run_until_parked();
    click(cx, "preset-apply-0");
    editor.read_with(cx, |v, _| {
        let el = &v.ws.doc().unwrap().elements[0];
        assert_eq!(el.attrs["fillColor"], "#ffaa00", "{}", v.status);
        assert_eq!(el.id, "fill");
        assert!(!el.attrs.contains_key("alpha"));
    });
    editor.update_in(cx, |v, _, cx| v.history(false, cx));
    cx.run_until_parked();
    editor.read_with(cx, |v, _| assert!(!v.ws.any_dirty()));
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn style_brush_window(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let (editor, cx) = navigation_fixture(&temp, cx);
    editor.update_in(cx, |v, w, cx| {
        v.ws.select_only(2);
        w.focus(&v.canvas_focus);
        cx.notify();
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("shift-b");
    cx.run_until_parked();
    let click = |cx: &mut gpui::VisualTestContext, id: &'static str| {
        let pt = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"))
            .center();
        cx.simulate_click(pt, Modifiers::default());
        cx.run_until_parked();
    };
    let target = |cx: &mut gpui::VisualTestContext| {
        let pt = editor.read_with(cx, |v, _| {
            v.preview
                .stage
                .transform()
                .rect([0., 0., 20., 20.])
                .center()
        });
        cx.simulate_click(pt, Modifiers::default());
        cx.run_until_parked();
    };
    click(cx, "brush-fillColor");
    target(cx);
    editor.read_with(cx, |v, _| assert!(!v.ws.any_dirty()));
    click(cx, "brush-fillColor");
    target(cx);
    editor.read_with(cx, |v, _| {
        let doc = v.ws.doc().unwrap();
        assert_eq!(
            doc.elements[0].attrs["fillColor"], "#ff0000",
            "{}",
            v.status
        );
        assert_eq!(doc.elements[0].name, "base");
        assert_eq!(doc.selection(), vec![2]);
        assert!(v.preview.stage.gesture.is_none());
    });
    editor.update_in(cx, |v, _, cx| v.history(false, cx));
    cx.run_until_parked();
    editor.update_in(cx, |v, _, cx| {
        v.ws.select_only(0);
        v.ws.toggle_selection(2);
        cx.notify();
    });
    cx.run_until_parked();
    click(cx, "brush-apply");
    editor.read_with(cx, |v, _| {
        assert_eq!(
            v.ws.doc().unwrap().elements[0].attrs["fillColor"],
            "#ff0000"
        )
    });
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    editor.read_with(cx, |v, _| assert!(v.preview.stage.brush.is_none()));
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn instance_controls_window(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let assets = temp.path().join("assets/Basic");
    fs::create_dir_all(&assets).unwrap();
    fs::write(assets.join("package.xml"),r#"<packageDescription id="abcdefgh"><resources><component id="a1" name="A.xml" path="/"/><component id="b1" name="B.xml" path="/"/><image id="pic" name="icon.png" path="/"/></resources></packageDescription>"#).unwrap();
    image::RgbaImage::new(8, 8)
        .save(assets.join("icon.png"))
        .unwrap();
    let child = r#"<component size="64,24" extention="Button"><controller name="state" pages="p,Red,q,Blue"/><displayList><text id="txt" name="title" xy="0,0" size="64,24" text="default"/></displayList><Button/></component>"#;
    fs::write(assets.join("B.xml"), child).unwrap();
    let other = temp.path().join("assets/Theme");
    fs::create_dir_all(&other).unwrap();
    fs::write(other.join("package.xml"), r#"<packageDescription id="ijklmnop"><resources><component id="card" name="B.xml" path="/"/><image id="alt" name="icon.png" path="/"/></resources></packageDescription>"#).unwrap();
    fs::write(other.join("B.xml"), child).unwrap();
    image::RgbaImage::new(16, 16)
        .save(other.join("icon.png"))
        .unwrap();
    let original = r#"<component size="200,120"><displayList><component id="a" src="b1" xy="0,0"/><component id="b" src="b1" xy="75,0"><Button title="old" selectedTitle="held"/></component><list id="l" xy="0,35" size="130,75"/><loader id="picSlot" xy="150,35" size="20,20"/></displayList></component>"#;
    let file = assets.join("A.xml");
    fs::write(&file, original).unwrap();
    let project = fgui_model::Project::open(temp.path())
        .unwrap()
        .with_journal_dir(temp.path().join("logs"));
    let (editor, cx) = cx.add_window_view(|w, cx| {
        let mut s = Editor::new(Workspace::editor(project), w, cx);
        let entry = s.ws.entries.iter().position(|e| e.id == "a1").unwrap();
        s.ws.open(entry).unwrap();
        s.ws.select_only(0);
        s
    });
    cx.simulate_resize(size(px(1320.), px(920.)));
    cx.run_until_parked();
    let click = |cx: &mut gpui::VisualTestContext, id: &'static str| {
        let pt = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"))
            .center();
        cx.simulate_click(pt, Modifiers::default());
        cx.run_until_parked();
    };
    let input = |cx: &mut gpui::VisualTestContext, text: &str| {
        editor.update_in(cx, |s, _, cx| {
            assert!(s.editing.is_none());
            s.cell
                .as_ref()
                .expect("inline")
                .input
                .update(cx, |v, cx| v.set(text.into(), cx));
        });
        cx.run_until_parked();
    };
    let key = |cx: &mut gpui::VisualTestContext, k: &str| {
        cx.simulate_keystrokes(k);
        cx.run_until_parked();
    };

    click(cx, "instance-title");
    input(cx, "确定");
    key(cx, "enter");
    editor.read_with(cx, |s, _| {
        assert_eq!(
            s.ws.button_override("title").as_deref(),
            Some("确定"),
            "{}",
            s.status
        )
    });
    click(cx, "instance-buttonIcon-0");
    cx.simulate_input("missing");
    key(cx, "enter");
    assert!(cx.debug_bounds("resource-empty").is_some());
    click(cx, "resource-clear");
    cx.simulate_input("ICON theme ALT");
    key(cx, "enter");
    editor.read_with(cx, |s, _| {
        assert_eq!(
            s.ws.button_override("icon").as_deref(),
            Some("ui://ijklmnopalt")
        );
    });
    click(cx, "instance-buttonIcon-0");
    key(cx, "up");
    key(cx, "escape");
    editor.read_with(cx, |s, _| {
        assert_eq!(
            s.ws.button_override("icon").as_deref(),
            Some("ui://ijklmnopalt")
        );
    });
    click(cx, "instance-buttonIcon-0");
    key(cx, "enter");
    click(cx, "instance-buttonIcon-0");
    click(cx, "select-buttonIcon-0");
    editor.update_in(cx, |s, _, cx| {
        assert_eq!(s.ws.button_override("icon").as_deref(), Some(""));
        s.history(false, cx);
        assert_eq!(
            s.ws.button_override("icon").as_deref(),
            Some("ui://ijklmnopalt")
        );
        s.history(false, cx);
        assert_eq!(s.ws.button_override("icon").as_deref(), Some(""));
    });
    cx.run_until_parked();
    click(cx, "instance-buttonIcon-0");
    click(cx, "select-buttonIcon-1");
    click(cx, "instance-instancePage-0");
    click(cx, "select-instancePage-2");
    editor.update_in(cx, |s, _, cx| {
        assert_eq!(
            s.ws.button_override("icon").as_deref(),
            Some("ui://abcdefghpic")
        );
        assert_eq!(
            s.ws.doc().unwrap().elements[0].attrs["controller"],
            "state,q"
        );
        let select = |s: &mut Editor, id: &str| {
            let row =
                s.ws.doc()
                    .unwrap()
                    .elements
                    .iter()
                    .position(|e| e.depth == 1 && e.id == id)
                    .unwrap();
            s.ws.select_only(row);
        };
        select(s, "b");
        assert_eq!(s.ws.button_override("title").as_deref(), Some("old"));
        assert_eq!(s.ws.button_override("icon").as_deref(), Some(""));
        s.ws.change_button_override("title", "temporary").unwrap();
        assert_eq!(s.ws.button_override("title").as_deref(), Some("temporary"));
        s.ws.history(false).unwrap();
        select(s, "b");
        assert_eq!(s.ws.button_override("title").as_deref(), Some("old"));
        select(s, "picSlot");
        cx.notify();
    });
    cx.run_until_parked();
    click(cx, "instance-loaderSource-0");
    cx.simulate_input("card");
    cx.run_until_parked();
    assert!(cx.debug_bounds("resource-empty").is_some());
    click(cx, "resource-clear");
    cx.simulate_input("theme icon");
    key(cx, "enter");
    click(cx, "instance-loaderSource-0");
    click(cx, "resource-unbind");
    editor.update_in(cx, |s, _, cx| {
        let doc = s.ws.doc().unwrap();
        assert!(!doc.elements[doc.node].attrs.contains_key("url"));
        s.history(false, cx);
        let doc = s.ws.doc().unwrap();
        assert_eq!(doc.elements[doc.node].attrs["url"], "ui://ijklmnopalt");
        let row = doc.elements.iter().position(|e| e.id == "l").unwrap();
        s.ws.select_only(row);
        cx.notify();
    });
    cx.run_until_parked();
    click(cx, "instance-defaultItem-0");
    cx.simulate_input("a.xml");
    cx.run_until_parked();
    assert!(cx.debug_bounds("resource-empty").is_some());
    click(cx, "resource-clear");
    key(cx, "down");
    assert!(cx.debug_bounds("resource-preview").is_some());
    key(cx, "enter");
    editor.read_with(cx, |s, _| {
        assert_eq!(
            s.ws.doc().unwrap().list_node().unwrap().attrs["defaultItem"],
            "ui://ijklmnopcard"
        );
    });
    click(cx, "instance-defaultItem-0");
    click(cx, "select-defaultItem-0");
    click(cx, "instance-selectionMode-0");
    click(cx, "select-selectionMode-1");
    click(cx, "list-auto-size");
    editor.update_in(cx, |s, _, cx| {
        let a = &s.ws.doc().unwrap().list_node().unwrap().attrs;
        assert_eq!(a["defaultItem"], "ui://abcdefghb1");
        assert_eq!(a["selectionMode"], "multiple");
        assert_eq!(a["autoItemSize"], "false");
        s.history(false, cx);
        assert!(!s
            .ws
            .doc()
            .unwrap()
            .list_node()
            .unwrap()
            .attrs
            .contains_key("autoItemSize"));
        s.ws.list_edit("add", "").unwrap();
        s.ws.list_edit("add", "").unwrap();
        s.ws.pick_item(1).unwrap();
        cx.notify();
    });
    cx.run_until_parked();
    click(cx, "instance-itemIcon-0");
    cx.simulate_input("theme");
    key(cx, "enter");
    click(cx, "instance-selectedIcon-0");
    click(cx, "select-selectedIcon-0");
    click(cx, "instance-itemIcon-0");
    click(cx, "resource-unbind");
    editor.update_in(cx, |s, _, cx| {
        let doc = s.ws.doc().unwrap();
        assert!(!doc.list_items()[1].attrs.contains_key("icon"));
        s.history(false, cx);
        assert_eq!(fs::read_to_string(&file).unwrap(), original);
        s.save_tabs(false, cx);
        s.ws.reload_active().unwrap();
        let row =
            s.ws.doc()
                .unwrap()
                .elements
                .iter()
                .position(|e| e.id == "l")
                .unwrap();
        s.ws.select_only(row);
        let items = s.ws.doc().unwrap().list_items();
        assert!(!items[0].attrs.contains_key("icon"));
        assert_eq!(items[1].attrs["icon"], "ui://ijklmnopalt");
        assert_eq!(items[1].attrs["selectedIcon"], "ui://abcdefghpic");
        s.ws.select_only(0);
        assert_eq!(s.ws.button_override("title").as_deref(), Some("确定"));
        assert_eq!(
            s.ws.button_override("icon").as_deref(),
            Some("ui://abcdefghpic")
        );
    });
    cx.run_until_parked();
    let saved = fs::read_to_string(file).unwrap();
    assert!(saved.contains("确定") && saved.contains("held"), "{saved}");
    assert_eq!(fs::read_to_string(assets.join("B.xml")).unwrap(), child);
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn inspector_text_effects_window(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let (editor, cx) = navigation_fixture(&temp, cx);
    let file = temp.path().join("assets/Basic/A.xml");
    let original = r##"<component size="200,120"><displayList><text id="title" name="title" xy="20,20" size="94,32" text="Hello World" fontSize="12" color="#ffffff" autoSize="none"/></displayList></component>"##;
    fs::write(&file, original).unwrap();
    editor.update_in(cx, |s, _, cx| {
        let entry = s.ws.doc().unwrap().entry;
        s.ws.close();
        s.ws.open(entry).unwrap();
        s.preview.key = None;
        s.ws.select_only(0);
        cx.notify();
    });
    cx.run_until_parked();
    let click = |cx: &mut gpui::VisualTestContext, id: &'static str| {
        let pt = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"))
            .center();
        cx.simulate_click(pt, Modifiers::default());
        cx.run_until_parked();
    };
    let input = |cx: &mut gpui::VisualTestContext, text: &str| {
        editor.update_in(cx, |s, _, cx| {
            assert!(s.editing.is_none());
            s.cell
                .as_ref()
                .expect("inline")
                .input
                .update(cx, |v, cx| v.set(text.into(), cx));
        });
        cx.run_until_parked();
    };
    let key = |cx: &mut gpui::VisualTestContext, k: &str| {
        cx.simulate_keystrokes(k);
        cx.run_until_parked();
    };

    let pixels = |cx: &mut gpui::VisualTestContext| {
        editor.read_with(cx, |s, _| {
            s.preview
                .frame
                .as_ref()
                .unwrap()
                .as_bytes(0)
                .unwrap()
                .to_vec()
        })
    };
    let plain = pixels(cx);
    click(cx, "effect-strokeColor");
    assert!(plain != pixels(cx), "描边未显示");
    click(cx, "prop-strokeSize");
    input(cx, "20");
    key(cx, "enter");
    editor.read_with(cx, |s, _| assert!(s.cell.is_some()));
    key(cx, "escape");
    click(cx, "prop-strokeSize");
    input(cx, "2");
    key(cx, "enter");
    click(cx, "prop-strokeColor");
    editor.update_in(cx, |s, _, cx| {
        s.preview
            .stage
            .picker
            .as_ref()
            .unwrap()
            .input
            .update(cx, |v, cx| v.set("#FF0000".into(), cx))
    });
    cx.run_until_parked();
    click(cx, "palette-use");
    assert!(pixels(cx).chunks_exact(4).any(|p| p == [0, 0, 255, 255]));
    let outline = pixels(cx);
    click(cx, "effect-shadowColor");
    click(cx, "prop-shadowX");
    input(cx, "6");
    key(cx, "enter");
    click(cx, "prop-shadowY");
    input(cx, "-4");
    key(cx, "enter");
    assert!(pixels(cx) != outline);
    click(cx, "effect-shadowColor");
    editor.read_with(cx, |s, _| {
        let a = &s.ws.doc().unwrap().elements[0].attrs;
        assert!(!a.contains_key("shadowColor") && !a.contains_key("shadowOffset"));
    });
    editor.update_in(cx, |s, _, cx| s.history(false, cx));
    cx.run_until_parked();
    click(cx, "prop-singleLine");
    click(cx, "prop-autoSize");
    click(cx, "option-autoSize-shrink");
    editor.read_with(cx, |s, _| {
        let a = &s.ws.doc().unwrap().elements[0].attrs;
        assert_eq!(a["strokeSize"], "2");
        assert_eq!(a["shadowOffset"], "6,-4");
        assert_eq!(a["singleLine"], "true");
        assert_eq!(a["autoSize"], "shrink");
    });
    assert_eq!(fs::read_to_string(&file).unwrap(), original);
    editor.update_in(cx, |s, _, cx| s.save_tabs(false, cx));
    cx.run_until_parked();
    let xml = fs::read_to_string(&file).unwrap();
    assert!(
        xml.contains(r#"shadowOffset="6,-4""#) && xml.contains(r#"strokeSize="2""#),
        "{xml}"
    );
    editor.update_in(cx, |s, _, cx| {
        let entry = s.ws.doc().unwrap().entry;
        s.ws.close();
        s.ws.open(entry).unwrap();
        s.ws.select_only(0);
        s.preview.key = None;
        cx.notify();
    });
    cx.run_until_parked();
    editor.read_with(cx, |s, _| {
        let a = &s.ws.doc().unwrap().elements[0].attrs;
        assert_eq!(a["strokeColor"], "#FF0000");
        assert_eq!(a["shadowOffset"], "6,-4");
        assert_eq!(a["autoSize"], "shrink");
    });
    click(cx, "prop-autoSize");
    click(cx, "option-autoSize-height");
    click(cx, "prop-singleLine");
    click(cx, "prop-autoSize");
    click(cx, "option-autoSize-both");
    editor.read_with(cx, |s, _| {
        let a = &s.ws.doc().unwrap().elements[0].attrs;
        assert!(!a.contains_key("autoSize"));
        assert_eq!(a["singleLine"], "false");
    });
    assert_eq!(fs::read_to_string(&file).unwrap(), xml);
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn inspector_special_window(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let (editor, cx) = navigation_fixture(&temp, cx);
    let file = temp.path().join("assets/Basic/A.xml");
    let original = fs::read(&file).unwrap();
    editor.update_in(cx, |s, _, cx| {
        s.ws.select_only(0);
        cx.notify();
    });
    cx.run_until_parked();
    let click = |cx: &mut gpui::VisualTestContext, id: &'static str| {
        let pt = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"))
            .center();
        cx.simulate_click(pt, Modifiers::default());
        cx.run_until_parked();
    };
    let input = |cx: &mut gpui::VisualTestContext, text: &str| {
        editor.update_in(cx, |s, _, cx| {
            assert!(s.editing.is_none());
            s.cell
                .as_ref()
                .expect("inline")
                .input
                .update(cx, |v, cx| v.set(text.into(), cx));
        });
        cx.run_until_parked();
    };
    let key = |cx: &mut gpui::VisualTestContext, k: &str| {
        cx.simulate_keystrokes(k);
        cx.run_until_parked();
    };

    click(cx, "aspect-lock");
    click(cx, "prop-height");
    input(cx, "36");
    editor.read_with(cx, |s, _| {
        assert_eq!(s.preview.stage.hits.rect(0), Some([0, 0, 36, 36]))
    });
    key(cx, "enter");
    click(cx, "pivot-options");
    click(cx, "pivot-point-5");
    editor.read_with(cx, |s, _| {
        let a = &s.ws.doc().unwrap().elements[0].attrs;
        assert_eq!(a["size"], "36,36");
        assert_eq!(a["pivot"], "1,0.5");
    });
    editor.update_in(cx, |s, _, cx| {
        s.ws.select_only(1);
        assert!(!s.aspect_active());
        cx.notify();
    });
    cx.run_until_parked();
    click(cx, "aspect-lock");
    click(cx, "prop-width");
    input(cx, "61");
    key(cx, "enter");
    click(cx, "prop-height");
    input(cx, "100");
    key(cx, "enter");
    editor.read_with(cx, |s, _| {
        assert_eq!(s.ws.doc().unwrap().elements[1].attrs["size"], "150,100")
    });
    click(cx, "prop-height");
    input(cx, "65536");
    key(cx, "enter");
    editor.read_with(cx, |s, _| {
        assert!(s.cell.is_some());
        assert_eq!(s.ws.doc().unwrap().elements[1].attrs["size"], "150,100");
    });
    key(cx, "escape");
    editor.update_in(cx, |s, _, cx| s.history(false, cx));
    cx.run_until_parked();
    editor.read_with(cx, |s, _| {
        assert_eq!(s.ws.doc().unwrap().elements[1].attrs["size"], "61,41")
    });
    assert_eq!(fs::read(&file).unwrap(), original);
    let xml = r#"<component size="200,120"><displayList><text id="t" name="label" font="Arial" xy="0,0" size="100,24" text="Demo"/><list id="l" xy="0,30" size="110,70" layout="flow_hz" lineGap="2" colGap="4" lineItemCount="2"/></displayList></component>"#;
    fs::write(&file, xml).unwrap();
    editor.update_in(cx, |s, _, cx| {
        let project = fgui_model::Project::open(temp.path())
            .unwrap()
            .with_journal_dir(temp.path().join("other"));
        s.ws = Workspace::editor(project);
        s.preview.key = None;
        s.ws.open(0).unwrap();
        s.ws.select_only(0);
        cx.notify();
    });
    cx.run_until_parked();
    click(cx, "choices-fontSize");
    click(cx, "pick-fontSize-6");
    click(cx, "choices-font");
    click(cx, "pick-font-0");
    editor.update_in(cx, |s, _, cx| {
        let a = &s.ws.doc().unwrap().elements[0].attrs;
        assert_eq!(a["fontSize"], "16");
        assert!(a.get("font").is_none_or(|f| f.is_empty()), "{}", s.status);
        s.ws.select_only(1);
        cx.notify();
    });
    cx.run_until_parked();
    for (id, val) in [
        ("prop-colGap", "8"),
        ("prop-lineGap", "5"),
        ("prop-lineItemCount", "3"),
    ] {
        click(cx, id);
        input(cx, val);
        key(cx, "enter");
        editor.read_with(cx, |s, _| assert!(s.cell.is_none(), "{}", s.status));
    }
    editor.read_with(cx, |s, _| {
        let a = &s.ws.doc().unwrap().list_node().unwrap().attrs;
        assert_eq!(a["colGap"], "8");
        assert_eq!(a["lineGap"], "5");
        assert_eq!(a["lineItemCount"], "3");
    });
    assert_eq!(fs::read_to_string(&file).unwrap(), xml);
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn inline_properties_window(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let (editor, cx) = navigation_fixture(&temp, cx);
    let file = temp.path().join("assets/Basic/A.xml");
    let original = fs::read(&file).unwrap();
    editor.update_in(cx, |s, _, cx| {
        s.ws.select_only(0);
        cx.notify();
    });
    cx.run_until_parked();
    let click = |cx: &mut gpui::VisualTestContext, id: &'static str| {
        let pt = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"))
            .center();
        cx.simulate_click(pt, Modifiers::default());
        cx.run_until_parked();
    };
    let input = |cx: &mut gpui::VisualTestContext, text: &str| {
        editor.update_in(cx, |s, _, cx| {
            assert!(s.editing.is_none());
            s.cell
                .as_ref()
                .expect("inline")
                .input
                .update(cx, |v, cx| v.set(text.into(), cx));
        });
        cx.run_until_parked();
    };
    let key = |cx: &mut gpui::VisualTestContext, k: &str| {
        cx.simulate_keystrokes(k);
        cx.run_until_parked();
    };
    for (field, input) in [
        ("prop-x", "prop-input-x"),
        ("prop-y", "prop-input-y"),
        ("prop-width", "prop-input-width"),
        ("prop-height", "prop-input-height"),
        ("prop-scaleX", "prop-input-scaleX"),
        ("prop-skewY", "prop-input-skewY"),
        ("prop-pivotX", "prop-input-pivotX"),
    ] {
        click(cx, field);
        let slot = cx.debug_bounds(field).unwrap();
        let focus = cx.debug_bounds(input).unwrap();
        assert!(
            focus.origin.x >= slot.origin.x + px(20.)
                && focus.right() <= slot.right()
                && focus.size.width > px(20.),
            "{field}: {focus:?} in {slot:?}"
        );
        key(cx, "escape");
    }
    click(cx, "prop-width");
    key(cx, "up");
    key(cx, "shift-up");
    let at = cx.debug_bounds("prop-input-width").unwrap().center();
    cx.simulate_event(gpui::ScrollWheelEvent {
        position: at,
        delta: gpui::ScrollDelta::Pixels(point(px(0.), px(24.))),
        ..Default::default()
    });
    cx.run_until_parked();
    editor.read_with(cx, |s, _| {
        assert_eq!(s.preview.stage.hits.rect(0), Some([0, 0, 32, 20]))
    });
    key(cx, "down");
    editor.read_with(cx, |s, _| {
        assert_eq!(s.preview.stage.hits.rect(0), Some([0, 0, 31, 20]))
    });
    key(cx, "escape");
    let tag = cx.debug_bounds("scrub-width").unwrap().center();
    let to = gpui::point(tag.x + px(24.), tag.y);
    cx.simulate_mouse_down(tag, gpui::MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    cx.simulate_mouse_move(to, Some(gpui::MouseButton::Left), Modifiers::default());
    cx.run_until_parked();
    cx.simulate_mouse_up(to, gpui::MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    editor.read_with(cx, |s, _| {
        assert_eq!(s.ws.doc().unwrap().elements[0].attrs["size"], "28,20")
    });
    editor.update_in(cx, |s, _, cx| s.history(false, cx));
    cx.run_until_parked();
    click(cx, "prop-fillColor");
    editor.update_in(cx, |s, _, cx| {
        assert!(s.editing.is_none());
        s.preview
            .stage
            .picker
            .as_ref()
            .unwrap()
            .input
            .update(cx, |f, cx| f.set("#123456".into(), cx));
    });
    cx.run_until_parked();
    click(cx, "palette-use");
    editor.read_with(cx, |s, _| {
        assert_eq!(
            s.ws.doc().unwrap().elements[0].attrs["fillColor"],
            "#123456"
        )
    });
    editor.update_in(cx, |s, _, cx| s.history(false, cx));
    cx.run_until_parked();
    let pos = cx.debug_bounds("prop-y").unwrap();
    click(cx, "prop-x");
    input(cx, "17");
    editor.read_with(cx, |s, _| {
        assert_eq!(s.preview.stage.hits.rect(0), Some([17, 0, 20, 20]));
        assert!(!s.ws.any_dirty());
    });
    click(cx, "prop-y");
    input(cx, "9");
    key(cx, "tab");
    assert_eq!(cx.debug_bounds("prop-y").unwrap(), pos);
    editor.read_with(cx, |s, _| {
        assert_eq!(s.cell.as_ref().unwrap().slot, "width");
        assert_eq!(s.ws.doc().unwrap().elements[0].attrs["xy"], "17,9");
    });
    input(cx, "-");
    click(cx, "prop-height");
    editor.read_with(cx, |s, _| {
        assert_eq!(s.cell.as_ref().unwrap().slot, "width")
    });
    key(cx, "escape");
    click(cx, "prop-width");
    input(cx, "42");
    key(cx, "enter");
    editor.read_with(cx, |s, _| {
        assert!(s.cell.is_none(), "{}", s.status);
        assert_eq!(s.ws.doc().unwrap().elements[0].attrs["size"], "42,20");
    });
    editor.update_in(cx, |s, _, cx| s.history(false, cx));
    cx.run_until_parked();
    editor.read_with(cx, |s, _| {
        assert_eq!(s.ws.doc().unwrap().elements[0].attrs["size"], "20,20")
    });
    click(cx, "prop-lineSize");
    input(cx, "3");
    key(cx, "enter");
    editor.read_with(cx, |s, _| {
        assert_eq!(s.ws.doc().unwrap().elements[0].attrs["lineSize"], "3")
    });
    assert_eq!(fs::read(&file).unwrap(), original);
    click(cx, "prop-rotation");
    input(cx, "30");
    key(cx, "ctrl-s");
    assert!(fs::read_to_string(&file)
        .unwrap()
        .contains(r#"rotation="30""#));
    let xml = r#"<component size="200,120"><displayList><text id="label" name="label" xy="0,0" size="100,32" text="before" fontSize="14"/></displayList></component>"#;
    fs::write(&file, xml).unwrap();
    editor.update_in(cx, |s, _, cx| {
        let entry = s.ws.doc().unwrap().entry;
        s.ws.close();
        s.ws.open(entry).unwrap();
        s.ws.select_only(0);
        cx.notify();
    });
    cx.run_until_parked();
    click(cx, "prop-fontSize");
    input(cx, "18");
    key(cx, "enter");
    click(cx, "style-bold");
    click(cx, "style-center");
    click(cx, "attr-text");
    input(cx, "标题");
    key(cx, "enter");
    editor.read_with(cx, |s, _| {
        let attrs = &s.ws.doc().unwrap().elements[0].attrs;
        assert_eq!(attrs["text"], "标题");
        assert_eq!(attrs["bold"], "true");
        assert_eq!(attrs["align"], "center");
        assert_eq!(attrs["fontSize"], "18");
    });
    assert_eq!(fs::read_to_string(&file).unwrap(), xml);
    let image = r#"<component size="200,120"><displayList><image id="pic" name="icon" xy="0,0" size="32,32"/></displayList></component>"#;
    fs::write(&file, image).unwrap();
    // Reopen the on-disk image fixture independently of the unsaved text overlay.
    editor.update_in(cx, |s, _, cx| {
        let project = fgui_model::Project::open(temp.path())
            .unwrap()
            .with_journal_dir(temp.path().join("image-logs"));
        s.ws = Workspace::editor(project);
        s.preview.key = None;
        let entry = s.ws.entries.iter().position(|e| e.id == "a1").unwrap();
        s.ws.open(entry).unwrap();
        s.ws.select_only(0);
        cx.notify();
    });
    cx.run_until_parked();
    editor.read_with(cx, |s, _| {
        let doc = s.ws.doc().unwrap();
        assert_eq!(doc.elements[doc.node].kind, "image");
        assert!(s.can_inline("flip"));
    });
    click(cx, "prop-flip");
    click(cx, "option-flip-hz");
    click(cx, "prop-fillMethod");
    click(cx, "option-fillMethod-horizontal");
    click(cx, "prop-fillOrigin");
    click(cx, "option-fillOrigin-1");
    editor.read_with(cx, |s, _| {
        let attrs = &s.ws.doc().unwrap().elements[0].attrs;
        assert_eq!(
            attrs.get("flip").map(String::as_str),
            Some("hz"),
            "{}",
            s.status
        );
        assert_eq!(attrs["fillMethod"], "horizontal");
        assert_eq!(attrs["fillOrigin"], "1");
    });
    assert_eq!(fs::read_to_string(&file).unwrap(), image);
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn batch_properties_window(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let (editor, cx) = navigation_fixture(&temp, cx);
    editor.update_in(cx, |v, _, cx| {
        v.ws.select_only(0);
        v.ws.toggle_selection(1);
        cx.notify();
    });
    cx.run_until_parked();
    let click = |cx: &mut gpui::VisualTestContext, id: &'static str| {
        let pt = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"))
            .center();
        cx.simulate_click(pt, Modifiers::default());
        cx.run_until_parked();
    };
    let width = |cx: &mut gpui::VisualTestContext| {
        click(cx, "batch-batchWidth");
        editor.update_in(cx, |v, _, cx| {
            assert!(v.editing.is_none());
            let input = &v.cell.as_ref().unwrap().input;
            assert!(input.read(cx).content.is_empty());
            input.update(cx, |f, cx| f.set("48".into(), cx));
        });
        cx.run_until_parked();
        editor.read_with(cx, |v, _| {
            assert!(!v.ws.any_dirty());
            assert_eq!(v.preview.stage.hits.rect(0), Some([0, 0, 48, 20]));
            assert_eq!(v.preview.stage.hits.rect(1), Some([20, 20, 48, 40]));
        });
    };
    width(cx);
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        assert_eq!(v.preview.stage.hits.rect(0), Some([0, 0, 20, 20]));
        assert!(!v.ws.any_dirty());
    });
    width(cx);
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        let doc = v.ws.doc().unwrap();
        assert_eq!(doc.elements[0].attrs["size"], "48,20", "{}", v.status);
        assert_eq!(doc.elements[1].attrs["size"], "48,40");
        assert!(v.ws.any_dirty());
    });
    editor.update_in(cx, |v, _, cx| v.history(false, cx));
    cx.run_until_parked();
    editor.read_with(cx, |v, _| assert!(!v.ws.any_dirty()));
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn selection_shortcut_focus_window(cx: &mut gpui::TestAppContext) {
    cx.update(|cx| input::bind(cx));
    let temp = tempfile::tempdir().unwrap();
    let (editor, cx) = navigation_fixture(&temp, cx);
    editor.update_in(cx, |v, w, cx| {
        v.ws.select_only(0);
        w.focus(&v.canvas_focus);
        cx.notify();
    });
    cx.run_until_parked();
    for (key, expected) in [("ctrl-a", vec![0, 1, 2]), ("ctrl-shift-a", vec![])] {
        cx.simulate_keystrokes(key);
        cx.run_until_parked();
        editor.read_with(cx, |v, _| {
            let doc = v.ws.doc().unwrap();
            assert_eq!(doc.selection(), expected);
            assert!(!doc.dirty);
            println!("focus-key\tcanvas\t{key}\t{}\t-", doc.selection().len());
        });
    }
    editor.update_in(cx, |v, _, cx| {
        v.ws.select_only(0);
        cx.notify();
    });
    cx.run_until_parked();
    let pt = cx.debug_bounds("prop-name").expect("name field").center();
    cx.simulate_click(pt, Modifiers::default());
    cx.run_until_parked();
    let input = editor.read_with(cx, |v, _| v.cell.as_ref().unwrap().input.clone());
    editor.update_in(cx, |_, w, cx| {
        let field = input.focus_handle(cx);
        assert!(field.is_focused(w), "name input did not receive focus");
    });
    cx.simulate_keystrokes("home");
    cx.run_until_parked();
    input.read_with(cx, |i, _| assert!(i.test_selection().is_empty()));
    for key in ["ctrl-a", "ctrl-shift-a"] {
        cx.simulate_keystrokes(key);
        cx.run_until_parked();
        editor.read_with(cx, |v, cx| {
            let doc = v.ws.doc().unwrap();
            assert_eq!(doc.selection(), [0]);
            assert!(!doc.dirty);
            let field = input.read(cx);
            let range = field.test_selection();
            println!(
                "focus-key\tinput\t{key}\t1\t{}:{}:{}",
                range.start,
                range.end,
                field.content.len()
            );
            assert_eq!(range, 0..field.content.len());
            assert!(!field.content.is_empty());
        });
    }
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn clipboard_center_window(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let (editor, cx) = navigation_fixture(&temp, cx);
    editor.update_in(cx, |v, w, cx| {
        v.ws.select_only(1);
        v.ws.toggle_selection(0);
        w.focus(&v.canvas_focus);
        cx.notify();
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("ctrl-a");
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        assert_eq!(v.ws.doc().unwrap().selection(), [0, 1, 2])
    });
    editor.update_in(cx, |v, _, cx| {
        v.ws.toggle_selection(2);
        cx.notify();
    });
    cx.run_until_parked();
    for key in ["ctrl-c", "ctrl-shift-a"] {
        cx.simulate_keystrokes(key);
        cx.run_until_parked();
    }
    editor.update_in(cx, |v, w, cx| {
        assert!(v.ws.has_clipboard());
        assert!(v.ws.doc().unwrap().selection().is_empty(), "{}", v.status);
        let stage = &mut v.preview.stage;
        stage.view.actual_size = true;
        stage.view.zoom = 2.;
        stage.view.pan = [-12., -12.];
        v.canvas_command("paste-center", w, cx);
        let doc = v.ws.doc().unwrap();
        assert_eq!(doc.selection(), [3, 4], "{}", v.status);
        // 200x120 panel, viewport center (106,66), selection bounds (0,0,80,60).
        assert_eq!(doc.elements[3].attrs["xy"], "66,36");
        assert_eq!(doc.elements[4].attrs["xy"], "86,56");
        v.history(false, cx);
        assert!(!v.ws.any_dirty());
        w.focus(&v.canvas_focus);
    });
    cx.run_until_parked();
    for key in ["ctrl-shift-v", "ctrl-v", "ctrl-v"] {
        cx.simulate_keystrokes(key);
        cx.run_until_parked();
    }
    editor.read_with(cx, |v, _| {
        let d = v.ws.doc().unwrap();
        assert_eq!(d.elements.len(), 9, "{}", v.status);
        for (row, xy) in [
            (3, "0,0"),
            (4, "20,20"),
            (5, "66,36"),
            (6, "86,56"),
            (7, "66,36"),
            (8, "86,56"),
        ] {
            assert_eq!(d.elements[row].attrs["xy"], xy);
        }
    });
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn serial_name_window(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let (editor, cx) = navigation_fixture(&temp, cx);
    editor.update_in(cx, |v, w, cx| {
        v.ws.select_only(2);
        v.ws.toggle_selection(0);
        v.ws.toggle_selection(1);
        w.focus(&v.canvas_focus);
        cx.notify();
    });
    cx.run_until_parked();
    let names = |cx: &gpui::VisualTestContext| {
        editor.read_with(cx, |v, _| {
            v.ws.doc()
                .unwrap()
                .elements
                .iter()
                .take(3)
                .map(|n| n.name.clone())
                .collect::<Vec<_>>()
        })
    };
    let before = names(cx);
    let pt = cx
        .debug_bounds("batch-name")
        .expect("multi-select name field")
        .center();
    cx.simulate_click(pt, Modifiers::default());
    cx.run_until_parked();
    let input = editor.read_with(cx, |v, _| {
        let cell = v.cell.as_ref().expect("name input");
        assert_eq!(cell.slot, "name");
        cell.input.clone()
    });
    for invalid in ["same", "a##"] {
        input.update(cx, |i, cx| i.set(invalid.into(), cx));
        cx.simulate_keystrokes("enter");
        cx.run_until_parked();
        assert_eq!(names(cx), before);
        editor.read_with(cx, |v, _| assert!(v.cell.is_some() && !v.ws.any_dirty()));
    }
    input.update(cx, |i, cx| i.set("a#".into(), cx));
    cx.run_until_parked();
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    editor.read_with(cx, |v, cx| {
        assert!(
            v.cell.is_none(),
            "{} {:?} {:?}",
            v.status,
            v.ws.doc().unwrap().selection(),
            v.cell
                .as_ref()
                .map(|c| (&c.slot, c.input.read(cx).content.to_string()))
        )
    });
    assert_eq!(names(cx), ["a1", "a2", "a0"]);
    editor.update_in(cx, |v, _, cx| v.history(false, cx));
    cx.run_until_parked();
    assert_eq!(names(cx), before);
    editor.update_in(cx, |v, _, cx| v.history(true, cx));
    cx.run_until_parked();
    assert_eq!(names(cx), ["a1", "a2", "a0"]);
    editor.update_in(cx, |v, _, cx| v.save_tabs(false, cx));
    cx.run_until_parked();
    editor.read_with(cx, |v, _| assert!(!v.ws.any_dirty(), "{}", v.status));
    let xml = fs::read_to_string(temp.path().join("assets/Basic/A.xml")).unwrap();
    for name in ["a0", "a1", "a2"] {
        assert!(xml.contains(&format!("name=\"{name}\"")), "{xml}");
    }
    eprintln!("serial\t3,1,2\ta#\t{}", names(cx).join("\t"));
    editor.update_in(cx, |v, _, cx| {
        v.ws.select_only(1);
        v.ws.toggle_selection(0);
        v.ws.toggle_selection(2);
        cx.notify();
    });
    cx.run_until_parked();
    let pt = cx.debug_bounds("batch-name").unwrap().center();
    cx.simulate_click(pt, Modifiers::default());
    cx.run_until_parked();
    let input = editor.read_with(cx, |v, _| v.cell.as_ref().unwrap().input.clone());
    input.update(cx, |i, cx| i.set("item_#".into(), cx));
    cx.run_until_parked();
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(names(cx), ["item_1", "item_0", "item_2"]);
    editor.update_in(cx, |v, _, cx| v.save_tabs(false, cx));
    cx.run_until_parked();
    editor.read_with(cx, |v, _| assert!(!v.ws.any_dirty(), "{}", v.status));
    let xml = fs::read_to_string(temp.path().join("assets/Basic/A.xml")).unwrap();
    let positions = names(cx)
        .iter()
        .map(|n| xml.find(&format!("name=\"{n}\"")).unwrap())
        .collect::<Vec<_>>();
    assert!(positions.windows(2).all(|p| p[0] < p[1]));
    eprintln!("serial\t2,1,3\titem_#\t{}", names(cx).join("\t"));
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn batch_rename_window(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let (editor, cx) = navigation_fixture(&temp, cx);
    editor.update_in(cx, |v, w, cx| {
        v.ws.select_only(0);
        v.ws.toggle_selection(1);
        w.focus(&v.canvas_focus);
        cx.notify();
    });
    cx.run_until_parked();
    let key = |cx: &mut gpui::VisualTestContext, k: &str| {
        cx.simulate_keystrokes(k);
        cx.run_until_parked();
    };
    key(cx, "shift-f2");
    let fields = editor.read_with(cx, |v, _| {
        v.preview
            .stage
            .rename_input
            .as_ref()
            .expect("rename input")
            .fields
            .clone()
    });
    for (f, value) in fields.iter().zip(["背包_", "_icon", "9", "3"]) {
        f.update(cx, |f, cx| f.set(value.into(), cx));
    }
    cx.run_until_parked();
    let pt = cx.debug_bounds("rename-layers").unwrap().center();
    cx.simulate_click(pt, Modifiers::default());
    cx.run_until_parked();
    editor.read_with(cx, |v, _| assert!(!v.ws.any_dirty()));
    key(cx, "enter");
    editor.read_with(cx, |v, _| {
        let doc = v.ws.doc().unwrap();
        assert_eq!(doc.elements[0].name, "背包_009_icon", "{}", v.status);
        assert_eq!(doc.elements[1].name, "背包_010_icon");
        assert_eq!(doc.elements[2].name, "tail");
        assert!(v.preview.stage.rename_input.is_none());
    });
    editor.update_in(cx, |v, _, cx| v.history(false, cx));
    cx.run_until_parked();
    key(cx, "shift-f2");
    key(cx, "escape");
    editor.read_with(cx, |v, _| {
        assert!(v.preview.stage.rename_input.is_none());
        assert!(!v.ws.any_dirty());
    });
    key(cx, "shift-f2");
    editor.update_in(cx, |v, _, cx| {
        v.ws.select_only(2);
        cx.notify();
    });
    cx.run_until_parked();
    editor.read_with(cx, |v, _| assert!(v.preview.stage.rename_input.is_none()));
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn array_copy_window(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let (editor, cx) = navigation_fixture(&temp, cx);
    editor.update_in(cx, |v, w, cx| {
        v.ws.select_only(2);
        v.ws.copy_selection().unwrap();
        v.ws.select_only(0);
        w.focus(&v.canvas_focus);
        cx.notify();
    });
    cx.run_until_parked();
    let key = |cx: &mut gpui::VisualTestContext, k: &str| {
        cx.simulate_keystrokes(k);
        cx.run_until_parked();
    };
    let input = |cx: &mut gpui::VisualTestContext, i: usize, raw: &str| {
        let field = editor.read_with(cx, |v, _| {
            v.preview
                .stage
                .matrix_input
                .as_ref()
                .expect("array input")
                .fields[i]
                .clone()
        });
        field.update(cx, |f, cx| f.set(raw.to_owned(), cx));
        cx.run_until_parked();
    };
    let preview = |cx: &mut gpui::VisualTestContext, i: usize| {
        editor.read_with(cx, |v, _| {
            assert!(!v.ws.any_dirty());
            assert_eq!(v.ws.doc().unwrap().elements.len(), 3);
            v.preview.live.as_ref().and_then(|live| live.hits.rect(i))
        })
    };
    key(cx, "shift-d");
    assert_eq!(preview(cx, 3), Some([20, 0, 20, 20]));
    for invalid in ["1", "65536", "0", "-"] {
        input(cx, 0, invalid);
        key(cx, "enter");
        assert_eq!(preview(cx, 3), None);
    }
    input(cx, 0, "3");
    input(cx, 2, "40000");
    assert_eq!(preview(cx, 3), None);
    input(cx, 2, "5");
    input(cx, 1, "2");
    input(cx, 3, "-4");
    assert_eq!(preview(cx, 7), Some([50, 16, 20, 20]));
    key(cx, "escape");
    assert_eq!(preview(cx, 3), None);
    key(cx, "shift-d");
    input(cx, 0, "6");
    input(cx, 1, "5");
    input(cx, 2, "5");
    input(cx, 3, "-4");
    assert_eq!(preview(cx, 31), Some([125, 64, 20, 20]));
    key(cx, "enter");
    editor.read_with(cx, |v, _| {
        let doc = v.ws.doc().unwrap();
        assert_eq!(doc.elements.len(), 32, "{}", v.status);
        assert_eq!(doc.elements[0].attrs["xy"], "0,0");
        assert_eq!(doc.elements[31].attrs["xy"], "125,64");
        assert_eq!(doc.selection().len(), 29);
        assert!(v.preview.live.is_none());
    });
    editor.update_in(cx, |v, _, cx| v.history(false, cx));
    cx.run_until_parked();
    assert_eq!(preview(cx, 3), None);
    editor.update_in(cx, |v, w, cx| {
        v.ws.select_only(0);
        v.ws.toggle_selection(1);
        w.focus(&v.canvas_focus);
        cx.notify();
    });
    cx.run_until_parked();
    key(cx, "shift-d");
    assert_eq!(preview(cx, 3), Some([80, 0, 20, 20]));
    assert_eq!(preview(cx, 4), Some([100, 20, 60, 40]));
    key(cx, "escape");
    editor.update_in(cx, |v, _, _| {
        v.ws.paste().unwrap();
        assert_eq!(v.ws.doc().unwrap().elements[3].attrs["xy"], "160,100");
    });
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn matrix_layout_window(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let (editor, cx) = navigation_fixture(&temp, cx);
    editor.update_in(cx, |v, w, cx| {
        v.ws.select_only(2);
        v.ws.toggle_selection(0);
        v.ws.toggle_selection(1);
        w.focus(&v.canvas_focus);
        cx.notify();
    });
    cx.run_until_parked();
    let key = |cx: &mut gpui::VisualTestContext, k: &str| {
        cx.simulate_keystrokes(k);
        cx.run_until_parked();
    };
    let input = |cx: &mut gpui::VisualTestContext, i: usize, raw: &str| {
        let field = editor.read_with(cx, |v, _| {
            v.preview
                .stage
                .matrix_input
                .as_ref()
                .expect("matrix input")
                .fields[i]
                .clone()
        });
        field.update(cx, |f, cx| f.set(raw.to_owned(), cx));
        cx.run_until_parked();
    };
    let preview = |cx: &mut gpui::VisualTestContext| {
        editor.read_with(cx, |v, _| {
            assert!(!v.ws.any_dirty());
            assert_eq!(v.ws.doc().unwrap().elements[2].attrs["xy"], "150,90");
            v.preview.live.as_ref().map(|live| {
                [0, 1, 2].map(|i| {
                    let r = live.hits.rect(i).unwrap();
                    [r[0], r[1]]
                })
            })
        })
    };
    editor.update_in(cx, |v, w, cx| v.start_table(w, cx));
    cx.run_until_parked();
    input(cx, 0, "2");
    input(cx, 2, "7");
    input(cx, 3, "4");
    assert_eq!(preview(cx), Some([[0, 0], [27, 0], [0, 44]]));
    key(cx, "escape");
    assert_eq!(preview(cx), None);
    editor.update_in(cx, |v, w, cx| v.start_table(w, cx));
    cx.run_until_parked();
    input(cx, 0, "0");
    assert_eq!(preview(cx), None);
    input(cx, 0, "1");
    input(cx, 3, "4");
    assert_eq!(preview(cx), Some([[0, 0], [0, 24], [0, 68]]));
    key(cx, "enter");
    editor.read_with(cx, |v, _| {
        assert_eq!(v.ws.doc().unwrap().elements[2].attrs["xy"], "0,68")
    });
    editor.update_in(cx, |v, _, cx| v.history(false, cx));
    cx.run_until_parked();
    assert_eq!(preview(cx), None);
    key(cx, "shift-m");
    assert_eq!(preview(cx), Some([[0, 0], [60, 0], [0, 40]]));
    input(cx, 0, "1");
    key(cx, "enter");
    assert_eq!(preview(cx), None);
    input(cx, 1, "3");
    assert_eq!(preview(cx), Some([[0, 0], [0, 40], [0, 80]]));
    input(cx, 0, "2");
    input(cx, 1, "2");
    for invalid in ["-", "65536"] {
        input(cx, 2, invalid);
        assert_eq!(preview(cx), None);
    }
    input(cx, 2, "8");
    input(cx, 3, "-4");
    assert_eq!(preview(cx), Some([[0, 0], [68, 0], [0, 36]]));
    for id in ["matrix-column", "matrix-center", "matrix-bottom"] {
        let pt = cx.debug_bounds(id).unwrap().center();
        cx.simulate_click(pt, Modifiers::default());
        cx.run_until_parked();
    }
    assert_eq!(preview(cx), Some([[20, 20], [0, 36], [88, 20]]));
    key(cx, "enter");
    editor.read_with(cx, |v, _| {
        assert!(v.preview.stage.matrix_input.is_none(), "{}", v.status);
        assert!(v.preview.live.is_none());
        let doc = v.ws.doc().unwrap();
        assert_eq!(
            [0, 1, 2].map(|i| doc.elements[i].attrs["xy"].as_str()),
            ["20,20", "0,36", "88,20"]
        );
        assert!(v.ws.any_dirty());
    });
    editor.update_in(cx, |v, _, cx| v.history(false, cx));
    cx.run_until_parked();
    assert_eq!(preview(cx), None);
    key(cx, "shift-m");
    input(cx, 2, "14");
    key(cx, "escape");
    assert_eq!(preview(cx), None);
    key(cx, "shift-m");
    editor.update_in(cx, |v, _, cx| {
        v.ws.select_only(1);
        cx.notify();
    });
    cx.run_until_parked();
    assert_eq!(preview(cx), None);
    editor.read_with(cx, |v, _| assert!(v.preview.stage.matrix_input.is_none()));
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn exact_gap_window(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let (editor, cx) = navigation_fixture(&temp, cx);
    editor.update_in(cx, |v, w, cx| {
        v.ws.select_only(2);
        v.ws.toggle_selection(0);
        v.ws.toggle_selection(1);
        w.focus(&v.canvas_focus);
        cx.notify();
    });
    cx.run_until_parked();
    let key = |cx: &mut gpui::VisualTestContext, k: &str| {
        cx.simulate_keystrokes(k);
        cx.run_until_parked();
    };
    let input = |cx: &mut gpui::VisualTestContext, raw: &str| {
        let field = editor.read_with(cx, |v, _| {
            v.preview
                .stage
                .gap_input
                .as_ref()
                .expect("gap input")
                .field
                .clone()
        });
        field.update(cx, |f, cx| f.set(raw.to_owned(), cx));
    };
    let check = |cx: &mut gpui::VisualTestContext, expected: [&str; 3], dirty: bool| {
        editor.read_with(cx, |v, _| {
            let doc = v.ws.doc().unwrap();
            assert_eq!(
                [0, 1, 2].map(|row| doc.elements[row].attrs["xy"].as_str()),
                expected,
                "{}",
                v.status
            );
            assert_eq!(v.ws.any_dirty(), dirty);
        })
    };
    let initial = ["0,0", "20,20", "150,90"];
    // With just the two outer objects selected the toolbar should prefill
    // their existing edge-to-edge distance, and never move them on open.
    for (axis, expected) in [(0, "130"), (1, "70")] {
        editor.update_in(cx, |v, w, cx| {
            v.ws.select_only(2);
            v.ws.toggle_selection(0);
            v.start_toolbar_gap(axis, w, cx);
        });
        cx.run_until_parked();
        editor.read_with(cx, |v, cx| {
            let gap = v.preview.stage.gap_input.as_ref().expect("toolbar spacing");
            assert_eq!(gap.field.read(cx).content.as_str(), expected);
        });
        check(cx, initial, false);
        key(cx, "escape");
        check(cx, initial, false);
    }
    editor.update_in(cx, |v, w, cx| {
        v.ws.toggle_selection(1);
        v.start_toolbar_gap(1, w, cx);
    });
    cx.run_until_parked();
    input(cx, "7");
    key(cx, "enter");
    check(cx, ["0,0", "20,27", "150,74"], true);
    editor.update_in(cx, |v, _, cx| v.history(false, cx));
    cx.run_until_parked();
    check(cx, initial, false);
    key(cx, "shift-g");
    for invalid in ["bad", "40000"] {
        input(cx, invalid);
        key(cx, "enter");
        check(cx, initial, false);
    }
    input(cx, "12");
    key(cx, "enter");
    check(cx, ["0,0", "32,20", "104,90"], true);
    editor.update_in(cx, |v, _, cx| v.history(false, cx));
    cx.run_until_parked();
    check(cx, initial, false);
    key(cx, "shift-g");
    let vertical = cx.debug_bounds("gap-vertical").unwrap().center();
    cx.simulate_click(vertical, Modifiers::default());
    cx.run_until_parked();
    input(cx, "-5");
    key(cx, "enter");
    check(cx, ["0,0", "20,15", "150,50"], true);
    editor.update_in(cx, |v, _, cx| v.history(false, cx));
    cx.run_until_parked();
    check(cx, initial, false);
    key(cx, "shift-g");
    input(cx, "14");
    key(cx, "escape");
    check(cx, initial, false);
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn measurement_group_window(cx: &mut gpui::TestAppContext) {
    use super::measure::Reading;
    let temp = tempfile::tempdir().unwrap();
    let (editor, cx) = overlap_fixture(&temp, cx);
    editor.update_in(cx, |v, window, cx| {
        let row = |id: &str| {
            v.ws.doc()
                .unwrap()
                .elements
                .iter()
                .position(|e| e.id == id)
                .unwrap()
        };
        let (group, member) = (row("g"), row("b"));
        v.enter_group(group, window, cx);
        v.ws.select_only(member);
        cx.notify();
    });
    cx.run_until_parked();
    let pos = editor.read_with(cx, |v, _| {
        v.preview.stage.transform().rect([100., 75., 0., 0.]).origin
    });
    cx.simulate_mouse_move(pos, None, Modifiers::default());
    cx.simulate_event(gpui::KeyDownEvent {
        keystroke: Keystroke::parse("m").unwrap(),
        is_held: false,
    });
    cx.run_until_parked();
    editor.update_in(cx, |v, window, cx| {
        let reading = v.preview.stage.measurement(&v.ws).unwrap().reading;
        assert_eq!(reading, Reading::Margins([5, 5, 5, 5]));
        window.focus(&v.layer_search.focus_handle(cx));
        assert!(v.layer_search.focus_handle(cx).is_focused(window));
        cx.notify();
    });
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        assert!(!v.preview.stage.measuring);
        assert!(!v.ws.any_dirty());
    });
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn measurement_window(cx: &mut gpui::TestAppContext) {
    use super::measure::Reading;
    let temp = tempfile::tempdir().unwrap();
    let (editor, cx) = navigation_fixture(&temp, cx);
    editor.update_in(cx, |v, window, cx| {
        v.ws.select_only(1);
        window.focus(&v.canvas_focus);
        cx.notify();
    });
    cx.run_until_parked();
    let hover = |cx: &mut gpui::VisualTestContext, x, y| {
        let pos = editor.read_with(cx, |v, _| {
            v.preview.stage.transform().rect([x, y, 0., 0.]).origin
        });
        cx.simulate_mouse_move(pos, None, Modifiers::default());
        cx.run_until_parked();
    };
    let reading = |cx: &mut gpui::VisualTestContext| {
        editor.read_with(cx, |v, _| {
            v.preview.stage.measurement(&v.ws).map(|m| m.reading)
        })
    };
    hover(cx, 160., 100.);
    let m = Keystroke::parse("m").unwrap();
    cx.simulate_event(gpui::KeyDownEvent {
        keystroke: m.clone(),
        is_held: false,
    });
    cx.run_until_parked();
    assert_eq!(reading(cx), Some(Reading::Gap([70, 30])));
    hover(cx, 120., 72.);
    assert_eq!(reading(cx), Some(Reading::Margins([20, 20, 120, 60])));
    editor.update_in(cx, |v, _, cx| {
        v.preview.stage.view.zoom = 2.;
        v.preview.stage.view.pan = [-12., 7.];
        cx.notify();
    });
    cx.run_until_parked();
    hover(cx, 160., 100.);
    assert_eq!(reading(cx), Some(Reading::Gap([70, 30])));
    editor.update_in(cx, |v, _, cx| {
        v.ws.toggle_selection(0);
        cx.notify();
    });
    cx.run_until_parked();
    hover(cx, 120., 72.);
    assert_eq!(reading(cx), Some(Reading::Margins([0, 0, 120, 60])));
    cx.simulate_event(gpui::KeyUpEvent { keystroke: m });
    cx.run_until_parked();
    assert_eq!(reading(cx), None);
    editor.read_with(cx, |v, _| {
        assert_eq!(v.ws.doc().unwrap().selection(), [0, 1]);
        assert!(!v.ws.any_dirty());
    });
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn minimap_navigation_window(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let (editor, cx) = navigation_fixture(&temp, cx);
    editor.update_in(cx, |v, window, cx| {
        v.ws.select_only(1);
        v.apply_zoom(zoom::Zoom::Scale(12.), window, cx);
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("ctrl-m");
    cx.run_until_parked();
    let map = editor.read_with(cx, |v, _| v.preview.stage.map().expect("minimap"));
    let dest = map.thumb.rect([155., 80., 0., 0.]).origin;
    assert!(!map.viewport.unwrap().contains(&dest));
    cx.simulate_mouse_move(dest, None, Modifiers::default());
    cx.simulate_click(dest, Modifiers::default());
    cx.run_until_parked();
    let check = |cx: &mut gpui::VisualTestContext, x: f32, y: f32| {
        editor.read_with(cx, |v, _| {
            let s = &v.preview.stage;
            let center = s.transform().local(coords(s.bounds.get().center()));
            assert!(
                (center[0] - x).abs() < 0.05 && (center[1] - y).abs() < 0.05,
                "{center:?} {}",
                v.status
            );
            assert!(s.gesture.is_none());
            assert_eq!(v.ws.doc().unwrap().selection(), [1]);
            assert!(!v.ws.any_dirty());
        })
    };
    check(cx, 155., 80.);
    let start = map.thumb.rect([150., 78., 0., 0.]).origin;
    let end = map.thumb.rect([115., 68., 0., 0.]).origin;
    for cancel in [true, false] {
        cx.simulate_mouse_move(start, None, Modifiers::default());
        cx.simulate_mouse_down(start, MouseButton::Left, Modifiers::default());
        cx.simulate_mouse_move(end, Some(MouseButton::Left), Modifiers::default());
        cx.run_until_parked();
        editor.read_with(cx, |v, _| {
            let s = &v.preview.stage;
            assert!(matches!(s.gesture, Some(Gesture::Map(_))));
            let p = s.transform().local(coords(s.bounds.get().center()));
            assert!((p[0] - 120.).abs() < 0.05 && (p[1] - 70.).abs() < 0.05);
        });
        if cancel {
            cx.simulate_keystrokes("escape");
        }
        cx.simulate_mouse_up(end, MouseButton::Left, Modifiers::default());
        cx.run_until_parked();
        if cancel {
            check(cx, 155., 80.);
        } else {
            check(cx, 120., 70.);
        }
    }
    cx.simulate_keystrokes("ctrl-0");
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        let map = v.preview.stage.map().unwrap();
        let viewport = map.viewport.unwrap();
        assert!((f32::from(viewport.size.width) - map.thumb.size[0]).abs() < 0.05);
    });
    cx.simulate_keystrokes("ctrl-m");
    cx.run_until_parked();
    editor.read_with(cx, |v, _| assert!(v.preview.stage.map().is_none()));
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn stage_rail_window(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let (editor, cx) = navigation_fixture(&temp, cx);
    let view = |cx: &mut gpui::VisualTestContext| {
        editor.read_with(cx, |v, _| {
            let stage = &v.preview.stage;
            (stage.bounds.get(), stage.view.pan, stage.transform().scale)
        })
    };
    for axis in 0..2 {
        let (b, initial, scale) = view(cx);
        let at = if axis == 0 {
            point(b.center().x, b.bottom() + px(6.))
        } else {
            point(b.right() + px(6.), b.center().y)
        };
        let to = if axis == 0 {
            at + point(px(31.), px(-20.))
        } else {
            at + point(px(-20.), px(31.))
        };
        cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
        cx.run_until_parked();
        cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::default());
        cx.run_until_parked();
        let (_, moved, zoom) = view(cx);
        assert!(
            moved[axis] < initial[axis],
            "axis={axis} {b:?} {at:?} {moved:?}"
        );
        assert_eq!(moved[1 - axis], initial[1 - axis]);
        assert_eq!(zoom, scale);
        cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::default());
        cx.simulate_mouse_move(at, None, Modifiers::default());
        cx.run_until_parked();
        assert_eq!(view(cx).1, moved);
    }
    editor.read_with(cx, |v, _| assert!(!v.ws.any_dirty()));
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn zoom_navigation_window(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let (editor, cx) = navigation_fixture(&temp, cx);
    let click = |cx: &mut gpui::VisualTestContext, id: &'static str| {
        let at = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"))
            .center();
        cx.simulate_mouse_move(at, None, Modifiers::default());
        cx.simulate_click(at, Modifiers::default());
        cx.run_until_parked();
    };
    click(cx, "zoom-picker");
    click(cx, "zoom-200%");
    editor.read_with(cx, |v, _| {
        assert_eq!(v.preview.stage.transform().scale, 2., "{}", v.status);
        assert!(v.preview.stage.zoom_input.is_none());
    });
    click(cx, "zoom-picker");
    let input = editor.read_with(cx, |v, _| v.preview.stage.zoom_input.clone().unwrap());
    input.update(cx, |f, cx| f.set("0%".into(), cx));
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        assert_eq!(v.preview.stage.transform().scale, 2.);
        assert!(v.preview.stage.zoom_input.is_some());
    });
    input.update(cx, |f, cx| f.set("137.5%".into(), cx));
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    editor.update_in(cx, |v, _, cx| {
        assert_eq!(v.preview.stage.percent(), "137.5%", "{}", v.status);
        v.ws.select_only(0);
        v.ws.toggle_selection(1);
        cx.notify();
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("ctrl-2");
    cx.run_until_parked();
    let center = editor.read_with(cx, |v, _| {
        let stage = &v.preview.stage;
        let b = stage.bounds.get();
        let t = stage.transform();
        let p = t.local(coords(b.center()));
        assert!(
            (p[0] - 40.).abs() < 0.01 && (p[1] - 30.).abs() < 0.01,
            "{p:?} {}",
            v.status
        );
        assert!(t.size[0] * 0.4 <= f32::from(b.size.width) - 47.);
        assert!(t.size[1] * 0.5 <= f32::from(b.size.height) - 47.);
        b.center()
    });
    cx.simulate_keystrokes("ctrl-1");
    cx.run_until_parked();
    let initial = editor.read_with(cx, |v, _| {
        let stage = &v.preview.stage;
        assert_eq!(stage.transform().scale, 1.);
        let p = stage.transform().local(coords(center));
        assert!((p[0] - 40.).abs() < 0.01 && (p[1] - 30.).abs() < 0.01);
        stage.view.pan
    });
    let end = point(center.x + px(23.), center.y - px(19.));
    for early in [true, false] {
        let space = Keystroke::parse("space").unwrap();
        cx.simulate_event(gpui::KeyDownEvent {
            keystroke: space.clone(),
            is_held: false,
        });
        cx.run_until_parked();
        cx.simulate_mouse_down(center, MouseButton::Left, Modifiers::default());
        cx.simulate_mouse_move(end, Some(MouseButton::Left), Modifiers::default());
        if early {
            cx.simulate_event(gpui::KeyUpEvent {
                keystroke: space.clone(),
            });
        }
        cx.simulate_mouse_up(end, MouseButton::Left, Modifiers::default());
        if !early {
            cx.simulate_event(gpui::KeyUpEvent { keystroke: space });
        }
        cx.run_until_parked();
        editor.read_with(cx, |v, _| {
            let s = &v.preview.stage;
            let n = if early { 1. } else { 2. };
            assert_eq!(s.view.pan, [initial[0] + 23. * n, initial[1] - 19. * n]);
            assert!(!s.hand_active() && s.gesture.is_none());
            assert_eq!(v.ws.doc().unwrap().selection(), [0, 1]);
            assert!(!v.ws.any_dirty());
        });
    }
    cx.simulate_keystrokes("ctrl-0");
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        let s = &v.preview.stage;
        let p = s.transform().local(coords(center));
        assert!((p[0] - 100.).abs() < 0.01 && (p[1] - 60.).abs() < 0.01);
        assert_eq!(s.view.pan, [0., 0.]);
        assert!(!v.ws.any_dirty());
    });
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn ruler_guides_window(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let (editor, cx) = navigation_fixture(&temp, cx);
    let point_at = |cx: &mut gpui::VisualTestContext, x: f32, y: f32| {
        editor.read_with(cx, |v, _| {
            v.preview.stage.transform().rect([x, y, 0., 0.]).origin
        })
    };
    let start = point_at(cx, 10., 10.);
    cx.simulate_click(start, Modifiers::default());
    cx.run_until_parked();
    cx.simulate_keystrokes("ctrl-r");
    cx.run_until_parked();
    let b = editor.read_with(cx, |v, _| {
        assert!(v.preview.stage.rulers);
        v.preview.stage.bounds.get()
    });
    let left = point(b.origin.x + px(12.), start.y);
    let top = point(start.x, b.origin.y + px(8.));
    let drag = |cx: &mut gpui::VisualTestContext, from, to, cancel: bool| {
        let m = Modifiers::default();
        cx.simulate_mouse_move(from, None, m);
        cx.simulate_mouse_down(from, MouseButton::Left, m);
        cx.simulate_mouse_move(to, Some(MouseButton::Left), m);
        cx.run_until_parked();
        if cancel {
            cx.simulate_keystrokes("escape");
        }
        cx.simulate_mouse_up(to, MouseButton::Left, m);
        cx.run_until_parked();
    };
    let x = point_at(cx, 116., 10.);
    let y = point_at(cx, 10., 73.);
    drag(cx, left, x, false);
    drag(cx, top, y, false);
    let check = |cx: &mut gpui::VisualTestContext, x: &[i32], y: &[i32]| {
        editor.read_with(cx, |v, _| {
            let doc = v.ws.doc().unwrap();
            assert_eq!(doc.guide_lines, [x.to_vec(), y.to_vec()], "{}", v.status);
            assert!(!v.ws.any_dirty());
        })
    };
    check(cx, &[116], &[73]);
    let moved = point_at(cx, 125., 10.);
    drag(cx, x, moved, true);
    check(cx, &[116], &[73]);
    drag(cx, x, moved, false);
    check(cx, &[125], &[73]);
    // Exercise persistence with a fresh workspace, independent of any surviving tab.
    let reopen = || {
        let project = fgui_model::Project::open(temp.path())
            .unwrap()
            .with_journal_dir(temp.path().join("logs"));
        let mut fresh = Workspace::editor(project);
        let i = fresh.entries.iter().position(|e| e.id == "a1").unwrap();
        fresh.open(i).unwrap();
        fresh
    };
    assert_eq!(reopen().doc().unwrap().guide_lines, [vec![125], vec![73]]);
    let near = point_at(cx, 133., 10.);
    for (visible, expected) in [(true, "125,0"), (false, "123,0")] {
        if !visible {
            cx.simulate_keystrokes("ctrl-r");
            cx.run_until_parked();
        }
        drag(cx, start, near, false);
        editor.update_in(cx, |v, _, cx| {
            assert_eq!(
                v.ws.doc().unwrap().elements[0].attrs["xy"],
                expected,
                "{}",
                v.status
            );
            v.history(false, cx);
        });
        cx.run_until_parked();
        check(cx, &[125], &[73]);
    }
    cx.simulate_keystrokes("ctrl-r");
    cx.run_until_parked();
    let switch = |cx: &mut gpui::VisualTestContext, id: &str| {
        editor.update_in(cx, |v, _, cx| {
            let i = v.ws.entries.iter().position(|e| e.id == id).unwrap();
            v.open_tab(i, cx);
        });
        cx.run_until_parked();
    };
    switch(cx, "b1");
    check(cx, &[], &[]);
    switch(cx, "a1");
    check(cx, &[125], &[73]);
    editor.update_in(cx, |v, _, cx| {
        let stage = &mut v.preview.stage;
        stage.view.zoom = 2.;
        stage.view.pan = [-15., 7.];
        cx.notify();
    });
    cx.run_until_parked();
    let at_zoom = point_at(cx, 125., 35.);
    drag(cx, at_zoom, left, false);
    check(cx, &[], &[73]);
    let at_zoom = point_at(cx, 60., 73.);
    drag(cx, at_zoom, top, false);
    check(cx, &[], &[]);
    assert_eq!(
        reopen().doc().unwrap().guide_lines,
        [Vec::<i32>::new(), vec![]]
    );
    editor.update_in(cx, |v, window, cx| {
        v.preview.stage.view.zoom = 1.;
        v.preview.stage.view.pan = [0.; 2];
        window.focus(&v.canvas_focus);
        cx.notify();
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("ctrl-alt-g");
    cx.run_until_parked();
    let field = editor.read_with(cx, |v, _| {
        v.preview
            .stage
            .grid_input
            .as_ref()
            .expect("grid settings")
            .clone()
    });
    field.update(cx, |f, cx| f.set("0".into(), cx));
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        assert_eq!(v.ws.grid.step, 10);
        assert!(v.preview.stage.grid_input.is_some());
    });
    field.update(cx, |f, cx| f.set("16".into(), cx));
    let click = |cx: &mut gpui::VisualTestContext, label: &'static str| {
        let p = cx
            .debug_bounds(label)
            .unwrap_or_else(|| panic!("missing {label}"))
            .center();
        cx.simulate_click(p, Modifiers::default());
        cx.run_until_parked();
    };
    click(cx, "grid-显示网格");
    assert!(reopen().grid.visible);
    assert!(!reopen().grid.snap);
    click(cx, "grid-网格吸附");
    click(cx, "grid-显示网格");
    click(cx, "grid-应用");
    let fresh = reopen();
    assert!(fresh.grid.snap && !fresh.grid.visible);
    assert_eq!(fresh.grid.step, 16);
    let origin = point_at(cx, 10., 10.);
    let target = point_at(cx, 136., 10.);
    drag(cx, origin, target, false);
    editor.update_in(cx, |v, _, cx| {
        assert_eq!(
            v.ws.doc().unwrap().elements[0].attrs["xy"],
            "128,0",
            "{}",
            v.status
        );
        v.history(false, cx);
        assert!(!v.ws.any_dirty());
    });
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn mouse_ux_window(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let assets = temp.path().join("assets/Basic");
    fs::create_dir_all(&assets).unwrap();
    fs::write(
        assets.join("package.xml"),
        r#"<packageDescription id="abcdefgh"><resources><component id="a1" name="A.xml" path="/"/><component id="b1" name="B.xml" path="/"/></resources></packageDescription>"#,
    )
    .unwrap();
    fs::write(
        assets.join("A.xml"),
        r##"<component size="200,120">
  <displayList>
    <graph id="base" name="base" xy="0,0" size="20,20" type="rect" fillColor="#ffffff"/>
    <component id="kid" name="kid" xy="20,20" src="b1" size="60,40"/>
    <graph id="tail" name="tail" xy="150,90" size="20,20" type="rect" fillColor="#ff0000"/>
  </displayList>
</component>"##,
    )
    .unwrap();
    fs::write(
        assets.join("B.xml"),
        r##"<component size="60,40"><displayList><graph id="fill" xy="0,0" size="60,40" type="rect" fillColor="#00ff00"/></displayList></component>"##,
    )
    .unwrap();
    let project = fgui_model::Project::open(temp.path())
        .unwrap()
        .with_journal_dir(temp.path().join("logs"));
    let (editor, cx) = cx.add_window_view(|window, cx| {
        let mut v = Editor::new(Workspace::editor(project), window, cx);
        let i = v.ws.entries.iter().position(|e| e.id == "a1").unwrap();
        v.open_tab(i, cx);
        v
    });
    cx.simulate_resize(size(px(1320.), px(800.)));
    cx.run_until_parked();
    editor.update_in(cx, |v, _, cx| {
        v.switch_browser(crate::desktop::docks::Browser::Layers, cx);
        cx.notify();
    });
    cx.run_until_parked();
    let double_click = |cx: &mut gpui::VisualTestContext, pos| {
        cx.simulate_mouse_move(pos, None, Modifiers::default());
        cx.simulate_event(MouseDownEvent {
            button: MouseButton::Left,
            position: pos,
            modifiers: Modifiers::default(),
            click_count: 2,
            first_mouse: false,
        });
        cx.simulate_event(MouseUpEvent {
            button: MouseButton::Left,
            position: pos,
            modifiers: Modifiers::default(),
            click_count: 2,
        });
        cx.run_until_parked();
    };
    let canvas_pos = editor.read_with(cx, |v, _| {
        let s = &v.preview.stage;
        let rect = s.hits.rect(1).expect("kid hit rect");
        s.transform().rect(rect.map(|n| n as f32)).center()
    });
    double_click(cx, canvas_pos);
    editor.read_with(cx, |v, _| {
        assert_eq!(
            v.ws.entries[v.ws.doc().unwrap().entry].id,
            "b1",
            "{}",
            v.status
        );
        assert!(v.status.contains("已进入组件"), "{}", v.status);
    });
    // Alt held on press duplicates; pressing Alt after mouse-down only bypasses snapping.
    cx.simulate_keystrokes("alt-left");
    cx.run_until_parked();
    let alt = Modifiers {
        alt: true,
        ..Default::default()
    };
    let end = editor.read_with(cx, |v, _| {
        let scale = v.preview.stage.transform().scale;
        point(
            canvas_pos.x + px(70. * scale),
            canvas_pos.y + px(12. * scale),
        )
    });
    editor.update_in(cx, |v, _, cx| {
        v.ws.select_only(2);
        v.ws.copy_selection().unwrap();
        v.ws.select_only(0);
        v.ws.toggle_selection(1);
        cx.notify();
    });
    cx.run_until_parked();
    for cancel in [true, false] {
        cx.simulate_mouse_move(canvas_pos, None, alt);
        cx.simulate_mouse_down(canvas_pos, MouseButton::Left, alt);
        cx.simulate_mouse_move(end, Some(MouseButton::Left), alt);
        cx.run_until_parked();
        editor.read_with(cx, |v, _| {
            let live = v.preview.live.as_ref().expect("duplicate preview");
            assert_eq!(live.hits.rect(1), Some([20, 20, 60, 40]));
            // The selection center aligns with the original component center.
            let Some(Gesture::Move(drag)) = &v.preview.stage.gesture else {
                unreachable!()
            };
            assert_eq!(drag.feedback.lines[1], Some(40));
            assert_eq!(live.hits.rect(4), Some([90, 30, 60, 40]));
            assert_eq!(v.ws.doc().unwrap().elements.len(), 3);
            assert!(!v.ws.any_dirty());
        });
        if cancel {
            cx.simulate_keystrokes("escape");
        }
        cx.simulate_mouse_up(end, MouseButton::Left, alt);
        cx.run_until_parked();
        editor.update_in(cx, |v, _, cx| {
            if !cancel {
                let doc = v.ws.doc().unwrap();
                assert_eq!(doc.selection(), [3, 4], "{}", v.status);
                assert_eq!(doc.elements[3].attrs["xy"], "70,10");
                assert_eq!(doc.elements[4].attrs["xy"], "90,30");
                v.history(false, cx);
            }
            assert_eq!(v.ws.doc().unwrap().elements.len(), 3);
            assert!(!v.ws.any_dirty());
        });
    }
    editor.update_in(cx, |v, _, cx| {
        v.ws.paste().unwrap();
        assert_eq!(v.ws.doc().unwrap().elements[3].attrs["xy"], "160,100");
        v.history(false, cx);
        assert!(!v.ws.any_dirty());
    });
    cx.run_until_parked();
    editor.update_in(cx, |v, _, cx| {
        assert_eq!(v.ws.entries[v.ws.doc().unwrap().entry].id, "a1");
        v.ws.select_only(0);
        v.ws.copy_selection().unwrap();
        v.ws.select_only(1);
        cx.notify();
    });
    cx.run_until_parked();
    let context = |cx: &mut gpui::VisualTestContext, command: &'static str| {
        cx.simulate_mouse_move(canvas_pos, None, Modifiers::default());
        cx.simulate_mouse_down(canvas_pos, MouseButton::Right, Modifiers::default());
        cx.simulate_mouse_up(canvas_pos, MouseButton::Right, Modifiers::default());
        cx.run_until_parked();
        let button = cx.debug_bounds(command).expect(command).center();
        cx.simulate_click(button, Modifiers::default());
        cx.run_until_parked();
    };
    context(cx, "context-duplicate");
    editor.update_in(cx, |v, _, cx| {
        let doc = v.ws.doc().unwrap();
        assert_eq!(doc.elements.len(), 4, "{}", v.status);
        assert_eq!(doc.elements[3].attrs["src"], "b1");
        assert_eq!(doc.elements[3].attrs["xy"], "30,30");
        v.history(false, cx);
        assert!(!v.ws.any_dirty());
    });
    cx.simulate_keystrokes("ctrl-v");
    cx.run_until_parked();
    editor.update_in(cx, |v, _, cx| {
        let doc = v.ws.doc().unwrap();
        assert_eq!(
            doc.elements[3].kind, "graph",
            "duplicate replaced the clipboard"
        );
        // The copied graph is 20×20; the duplicate must not replace it on the clipboard.
        let [x, y] = v
            .preview
            .stage
            .viewport_center()
            .map(|n| (n - 10.).round() as i32);
        assert_eq!(doc.elements[3].attrs["xy"], format!("{x},{y}"));
        v.history(false, cx);
        v.ws.select_only(0);
        v.ws.toggle_selection(1);
        cx.notify();
    });
    cx.run_until_parked();
    context(cx, "context-lock");
    cx.simulate_keystrokes("delete ctrl-x ctrl-d");
    cx.run_until_parked();
    editor.update_in(cx, |v, _, cx| {
        let doc = v.ws.doc().unwrap();
        assert_eq!(doc.elements.len(), 3);
        assert!(crate::workspace::locked(&doc.elements[0]));
        assert!(crate::workspace::locked(&doc.elements[1]));
        assert!(v.ws.begin_move(1).is_err());
        v.history(false, cx);
        assert!(!v.ws.any_dirty());
        v.ws.select_only(1);
        cx.notify();
    });
    cx.run_until_parked();
    context(cx, "context-hide");
    editor.update_in(cx, |v, _, cx| {
        assert_eq!(v.ws.doc().unwrap().elements[1].attrs["visible"], "false");
        v.history(false, cx);
        assert!(!v.ws.any_dirty());
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("ctrl-d");
    cx.run_until_parked();
    editor.update_in(cx, |v, _, cx| {
        assert_eq!(v.ws.doc().unwrap().elements.len(), 4, "{}", v.status);
        v.history(false, cx);
        v.ws.select_only(1);
        cx.notify();
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("ctrl-x");
    cx.run_until_parked();
    editor.update_in(cx, |v, _, cx| {
        assert_eq!(v.ws.doc().unwrap().elements.len(), 2, "{}", v.status);
        v.history(false, cx);
        assert!(!v.ws.any_dirty());
    });
    cx.run_until_parked();
    context(cx, "context-enter");
    editor.read_with(cx, |v, _| {
        assert_eq!(v.ws.entries[v.ws.doc().unwrap().entry].id, "b1")
    });
    let open_a = |cx: &mut gpui::VisualTestContext| {
        editor.update_in(cx, |v, _, cx| {
            let i = v.ws.entries.iter().position(|e| e.id == "a1").unwrap();
            v.open_tab(i, cx);
            cx.notify();
        });
        cx.run_until_parked();
    };
    open_a(cx);
    let layer = cx.debug_bounds("layer-1").expect("kid layer row");
    double_click(cx, layer.center());
    editor.read_with(cx, |v, _| {
        assert_eq!(v.ws.entries[v.ws.doc().unwrap().entry].id, "b1");
    });
    open_a(cx);
    let from = cx.debug_bounds("layer-0").expect("base row").center();
    let tail_row = cx.debug_bounds("layer-2").expect("tail row");
    let to = point(
        tail_row.center().x,
        tail_row.origin.y + tail_row.size.height * 0.75,
    );
    cx.simulate_mouse_move(from, None, Modifiers::default());
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    cx.simulate_mouse_move(
        point(from.x + px(8.), from.y),
        Some(MouseButton::Left),
        Modifiers::default(),
    );
    cx.run_until_parked();
    cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::default());
    cx.run_until_parked();
    assert!(
        cx.debug_bounds("layer-drop-2").is_some(),
        "missing insertion line"
    );
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        let ids =
            v.ws.doc()
                .unwrap()
                .elements
                .iter()
                .filter(|e| e.depth == 1)
                .map(|e| e.id.clone())
                .collect::<Vec<_>>();
        assert_eq!(ids, ["kid", "tail", "base"], "{}", v.status);
        assert_eq!(v.status, "已调整图层顺序");
        assert_eq!(v.ws.doc().unwrap().selection(), vec![2]);
    });
    editor.update_in(cx, |v, _, cx| {
        v.history(false, cx);
        cx.notify();
    });
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        let ids =
            v.ws.doc()
                .unwrap()
                .elements
                .iter()
                .filter(|e| e.depth == 1)
                .map(|e| e.id.clone())
                .collect::<Vec<_>>();
        assert_eq!(ids, ["base", "kid", "tail"]);
        assert!(!v.ws.any_dirty());
    });
    let at = |cx: &mut gpui::VisualTestContext, x: f32, y: f32| {
        editor.read_with(cx, |v, _| {
            let p = v.preview.stage.transform().rect([x, y, 1., 1.]).origin;
            point(p.x + px(0.5), p.y + px(0.5))
        })
    };
    let start = at(cx, 40., 10.);
    let end = at(cx, 100., 60.);
    cx.simulate_mouse_move(start, None, Modifiers::default());
    cx.simulate_mouse_down(start, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_move(end, Some(MouseButton::Left), Modifiers::default());
    cx.simulate_mouse_up(end, MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        assert_eq!(v.ws.doc().unwrap().selection(), vec![1], "{}", v.status);
    });
    let shift = Modifiers {
        shift: true,
        ..Default::default()
    };
    let kid = at(cx, 50., 40.);
    let drag_to = at(cx, 90., 70.);
    cx.simulate_mouse_move(kid, None, shift);
    cx.simulate_mouse_down(kid, MouseButton::Left, shift);
    cx.simulate_mouse_move(drag_to, Some(MouseButton::Left), shift);
    cx.simulate_mouse_up(drag_to, MouseButton::Left, shift);
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        let doc = v.ws.doc().unwrap();
        let kid = doc.elements.iter().find(|e| e.id == "kid").unwrap();
        assert_eq!(kid.attrs["xy"], "60,20", "{}", v.status);
        assert_eq!(doc.selection(), vec![1]);
    });
    editor.update_in(cx, |v, _, cx| {
        v.history(false, cx);
        cx.notify();
    });
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        let doc = v.ws.doc().unwrap();
        let kid = doc.elements.iter().find(|e| e.id == "kid").unwrap();
        assert_eq!(kid.attrs["xy"], "20,20");
        assert!(!v.ws.any_dirty());
    });
    // Shift 点击未选中项追加；Shift 点击已选中项仍是切换移除。
    let tail = at(cx, 160., 100.);
    cx.simulate_mouse_move(tail, None, shift);
    cx.simulate_mouse_down(tail, MouseButton::Left, shift);
    cx.simulate_mouse_up(tail, MouseButton::Left, shift);
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        assert_eq!(v.ws.doc().unwrap().selection(), vec![1, 2]);
    });
    cx.simulate_mouse_move(kid, None, shift);
    cx.simulate_mouse_down(kid, MouseButton::Left, shift);
    cx.simulate_mouse_up(kid, MouseButton::Left, shift);
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        assert_eq!(v.ws.doc().unwrap().selection(), vec![2]);
    });
    // 选区 80×60，从左上角缩到 75% 后右下角仍在 (80,60)。
    editor.update_in(cx, |v, _, cx| {
        v.ws.select_only(0);
        v.ws.toggle_selection(1);
        cx.notify();
    });
    cx.run_until_parked();
    let corner = at(cx, 0., 0.);
    let end = at(cx, 20., 5.);
    cx.simulate_mouse_move(corner, None, shift);
    cx.simulate_mouse_down(corner, MouseButton::Left, shift);
    cx.simulate_mouse_move(end, Some(MouseButton::Left), shift);
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        let live = v.preview.live.as_ref().expect("multi resize preview");
        assert_eq!(live.hits.rect(0), Some([20, 15, 15, 15]));
        assert_eq!(live.hits.rect(1), Some([35, 30, 45, 30]));
        assert!(!v.ws.any_dirty());
    });
    cx.simulate_event(gpui::ModifiersChangedEvent::default());
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        assert_eq!(v.preview.stage.offset(), Some([20, 5]))
    });
    cx.simulate_mouse_up(end, MouseButton::Left, shift);
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        let doc = v.ws.doc().unwrap();
        assert_eq!(doc.elements[0].attrs["xy"], "20,15");
        assert_eq!(doc.elements[1].attrs["size"], "45,30");
        assert_eq!(doc.selection(), vec![0, 1]);
    });
    editor.update_in(cx, |v, _, cx| {
        v.history(false, cx);
        assert!(!v.ws.any_dirty());
    });
    // 多选整批拖动：base + kid 一起拖到 tail 之后。
    editor.update_in(cx, |v, _, cx| {
        v.ws.select_only(0);
        v.ws.toggle_selection(1);
        cx.notify();
    });
    cx.run_until_parked();
    let from = cx.debug_bounds("layer-0").expect("base row").center();
    let tail_row = cx.debug_bounds("layer-2").expect("tail row");
    let to = point(
        tail_row.center().x,
        tail_row.origin.y + tail_row.size.height * 0.75,
    );
    cx.simulate_mouse_move(from, None, Modifiers::default());
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    cx.simulate_mouse_move(
        point(from.x + px(8.), from.y),
        Some(MouseButton::Left),
        Modifiers::default(),
    );
    cx.run_until_parked();
    cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::default());
    cx.run_until_parked();
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        let doc = v.ws.doc().unwrap();
        let ids = doc
            .elements
            .iter()
            .filter(|e| e.depth == 1)
            .map(|e| e.id.clone())
            .collect::<Vec<_>>();
        assert_eq!(ids, ["tail", "base", "kid"], "{}", v.status);
        assert_eq!(doc.selection(), vec![1, 2]);
        assert_eq!(v.status, "已调整 2 个图层");
    });
    editor.update_in(cx, |v, _, cx| {
        v.history(false, cx);
        cx.notify();
    });
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        let doc = v.ws.doc().unwrap();
        let ids = doc
            .elements
            .iter()
            .filter(|e| e.depth == 1)
            .map(|e| e.id.clone())
            .collect::<Vec<_>>();
        assert_eq!(ids, ["base", "kid", "tail"]);
        assert!(!v.ws.any_dirty());
    });
    println!(
        "MOUSE_UX enter=canvas+layer reorder=drop+multi undo=clean marquee=intersect shift=axis+toggle+resize"
    );
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn component_path_window(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let assets = temp.path().join("assets/Basic");
    fs::create_dir_all(&assets).unwrap();
    let widgets = temp.path().join("assets/Widgets");
    fs::create_dir_all(widgets.join("Cards/Parts")).unwrap();
    fs::write(assets.join("package.xml"), r#"<packageDescription id="abcdefgh"><resources><component id="a1" name="A.xml" path="/"/></resources></packageDescription>"#).unwrap();
    fs::write(widgets.join("package.xml"), r#"<packageDescription id="ijklmnop"><resources><component id="b1" name="B.xml" path="/Cards/"/><component id="c1" name="C.xml" path="/Cards/Parts/"/></resources></packageDescription>"#).unwrap();
    for (file, child, pkg) in [
        (assets.join("A.xml"), "b1", r#"pkg="ijklmnop""#),
        (widgets.join("Cards/B.xml"), "c1", ""),
    ] {
        fs::write(file, format!(r#"<component size="200,120"><displayList><graph id="other" xy="0,0" size="15,15" type="rect"/><component id="kid" xy="30,20" size="80,60" src="{child}" {pkg}/></displayList></component>"#)).unwrap();
    }
    fs::write(widgets.join("Cards/Parts/C.xml"), r#"<component size="80,60"><displayList><graph id="fill" xy="0,0" size="80,60" type="rect"/></displayList></component>"#).unwrap();
    let project = fgui_model::Project::open(temp.path())
        .unwrap()
        .with_journal_dir(temp.path().join("logs"));
    let (editor, cx) = cx.add_window_view(|window, cx| {
        let mut v = Editor::new(Workspace::editor(project), window, cx);
        let a = v.ws.entries.iter().position(|e| e.id == "a1").unwrap();
        v.open_tab(a, cx);
        v
    });
    cx.simulate_resize(size(px(1320.), px(800.)));
    cx.run_until_parked();
    let enter = |cx: &mut gpui::VisualTestContext, zoom: f32, pan: [f32; 2]| {
        editor.update_in(cx, |v, window, cx| {
            v.ws.select_only(1);
            v.preview.stage.view.zoom = zoom;
            v.preview.stage.view.pan = pan;
            v.enter_component(1, window, cx);
        });
        cx.run_until_parked();
    };
    let scroll = editor.read_with(cx, |v, _| v.preview.stage.scroll.clone());
    editor.update_in(cx, |v, _, cx| {
        v.ws.set_split_library(true);
        v.ws.scope_library(Some("Basic".into()));
        v.ws.fold_library(None);
        v.search.update(cx, |q, cx| q.set("A.xml".into(), cx));
        cx.notify();
    });
    cx.run_until_parked();
    let located = |cx: &mut gpui::VisualTestContext, folder: &str| {
        editor.read_with(cx, |v, app| {
            let active = v.ws.doc().unwrap().entry;
            assert_eq!(v.project_tools.selected, Some(active), "{}", v.status);
            assert!(v.search.read(app).content.is_empty());
            let split = v.ws.split_library.as_ref().unwrap();
            assert_eq!(split.folder, folder);
            assert!(split.files.contains(&active));
            assert_eq!(split.marked.len(), 1);
            assert!(split.marked.contains(&active));
            assert!(v.ws.rows.iter().any(|row| row.entry == Some(active)));
            assert!(!v.follow_document);
        });
    };
    editor.update_in(cx, |v, _, _| {
        v.ws.select_only(0);
        v.ws.copy_selection().unwrap();
    });
    enter(cx, 1.5, [20., -14.]);
    located(cx, "Widgets/Cards");
    cx.simulate_keystrokes("ctrl-shift-v");
    cx.run_until_parked();
    editor.update_in(cx, |v, _, cx| {
        let doc = v.ws.doc().unwrap();
        assert_eq!(doc.elements.len(), 3, "{}", v.status);
        assert_eq!(doc.elements[2].attrs["xy"], "0,0");
        v.history(false, cx);
        assert!(!v.ws.any_dirty(), "{}", v.status);
        v.history(true, cx);
        assert_eq!(v.ws.doc().unwrap().elements[2].attrs["xy"], "0,0");
        v.history(false, cx);
        assert!(!v.ws.any_dirty(), "{}", v.status);
    });
    cx.run_until_parked();
    enter(cx, 2., [-17., 25.]);
    located(cx, "Widgets/Cards/Parts");
    let root = cx
        .debug_bounds("component-crumb-0")
        .expect("root breadcrumb");
    assert!(cx.debug_bounds("component-crumb-1").is_some());
    cx.simulate_keystrokes("alt-left");
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        assert_eq!(v.ws.entries[v.ws.doc().unwrap().entry].id, "b1");
        assert_eq!(v.ws.doc().unwrap().selection(), [1]);
        assert_eq!(v.preview.stage.view.pan, [-17., 25.]);
        assert_eq!(v.preview.stage.view.zoom, 2.);
    });
    located(cx, "Widgets/Cards");
    enter(cx, 2., [-17., 25.]);
    cx.simulate_click(root.center(), Modifiers::default());
    cx.run_until_parked();
    located(cx, "Basic");
    editor.read_with(cx, |v, _| {
        assert_eq!(v.ws.entries[v.ws.doc().unwrap().entry].id, "a1");
        assert_eq!(v.ws.doc().unwrap().selection(), [1]);
        assert_eq!(v.preview.stage.view.pan, [20., -14.]);
        assert_eq!(v.preview.stage.view.zoom, 1.5);
        assert!(std::rc::Rc::ptr_eq(&v.preview.stage.scroll.0, &scroll.0));
        assert!(!v.ws.any_dirty());
        assert_eq!(v.ws.tabs.len(), 3);
    });
    cx.simulate_keystrokes("alt-left");
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        assert_eq!(v.ws.entries[v.ws.doc().unwrap().entry].id, "a1")
    });
    enter(cx, 1.5, [20., -14.]);
    let back = cx.debug_bounds("component-back").expect("back button");
    cx.simulate_click(back.center(), Modifiers::default());
    cx.run_until_parked();
    located(cx, "Basic");
    editor.read_with(cx, |v, _| {
        assert_eq!(v.ws.entries[v.ws.doc().unwrap().entry].id, "a1");
        assert!(v.preview.navigation.parents.is_empty());
    });
    enter(cx, 1.5, [20., -14.]);
    editor.update_in(cx, |v, _, cx| {
        let c = v.ws.entries.iter().position(|e| e.id == "c1").unwrap();
        v.open_tab(c, cx);
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("alt-left");
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        assert_eq!(v.ws.entries[v.ws.doc().unwrap().entry].id, "c1");
        assert!(v.preview.navigation.parents.is_empty());
        assert!(!v.ws.any_dirty());
    });
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn group_context_window(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let assets = temp.path().join("assets/Basic");
    fs::create_dir_all(&assets).unwrap();
    fs::write(
        assets.join("package.xml"),
        r#"<packageDescription id="abcdefgh"><resources><component id="a1" name="A.xml" path="/"/></resources></packageDescription>"#,
    )
    .unwrap();
    fs::write(
        assets.join("A.xml"),
        r##"<component size="160,80">
  <displayList>
    <group id="g" name="G" xy="10,10" size="70,20"/>
    <graph id="a" group="g" xy="10,10" size="20,20" type="rect" fillColor="#ff0000"/>
    <graph id="b" group="g" xy="40,10" size="20,20" type="rect" fillColor="#00ff00"/>
    <graph id="out" xy="100,50" size="20,20" type="rect" fillColor="#0000ff"/>
  </displayList>
</component>"##,
    )
    .unwrap();
    let project = fgui_model::Project::open(temp.path())
        .unwrap()
        .with_journal_dir(temp.path().join("logs"));
    let (editor, cx) = cx.add_window_view(|window, cx| {
        let mut v = Editor::new(Workspace::editor(project), window, cx);
        let i = v.ws.entries.iter().position(|e| e.id == "a1").unwrap();
        v.open_tab(i, cx);
        v
    });
    cx.simulate_resize(size(px(1320.), px(800.)));
    cx.run_until_parked();
    editor.update_in(cx, |v, _, cx| {
        v.switch_browser(crate::desktop::docks::Browser::Layers, cx);
        cx.notify();
    });
    cx.run_until_parked();
    let double_click = |cx: &mut gpui::VisualTestContext, pos| {
        cx.simulate_mouse_move(pos, None, Modifiers::default());
        cx.simulate_event(MouseDownEvent {
            button: MouseButton::Left,
            position: pos,
            modifiers: Modifiers::default(),
            click_count: 2,
            first_mouse: false,
        });
        cx.simulate_event(MouseUpEvent {
            button: MouseButton::Left,
            position: pos,
            modifiers: Modifiers::default(),
            click_count: 2,
        });
        cx.run_until_parked();
    };
    let member = editor.read_with(cx, |v, _| {
        let s = &v.preview.stage;
        let rect = s.hits.rect(1).expect("member hit rect");
        s.transform().rect(rect.map(|n| n as f32)).center()
    });
    // A dragged object beside a closed group sees a single peer. Inside a group the
    // two members can instead be used as independent spacing references.
    editor.read_with(cx, |v, _| {
        let doc = v.ws.doc().unwrap();
        assert_eq!(
            doc.guide_rects(&v.preview.stage.hits, true),
            [[10, 10, 50, 20], [100, 50, 20, 20]]
        );
    });
    // Copy a closed group as a unit. Preview and release use offsets from the original press.
    let alt = Modifiers {
        alt: true,
        ..Default::default()
    };
    let scale = editor.read_with(cx, |v, _| v.preview.stage.transform().scale);
    let destination = point(member.x + px(25. * scale), member.y + px(17. * scale));
    cx.simulate_mouse_move(member, None, alt);
    cx.simulate_mouse_down(member, MouseButton::Left, alt);
    cx.simulate_mouse_move(destination, Some(MouseButton::Left), alt);
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        let live = v
            .preview
            .live
            .as_ref()
            .unwrap_or_else(|| panic!("{}", v.status));
        assert_eq!(live.hits.rect(1), Some([10, 10, 20, 20]));
        let first = v.ws.doc().unwrap().elements.len();
        let Some(Gesture::Move(drag)) = &v.preview.stage.gesture else {
            unreachable!()
        };
        assert_eq!(drag.feedback.lines[1], Some(30));
        assert_eq!(live.hits.rect(first + 1), Some([35, 30, 20, 20]));
        assert!(!v.ws.any_dirty());
    });
    cx.simulate_mouse_up(destination, MouseButton::Left, alt);
    cx.run_until_parked();
    editor.update_in(cx, |v, _, cx| {
        let elems = &v.ws.doc().unwrap().elements;
        let copies = &elems[elems.len() - 3..];
        assert_eq!(copies[0].kind, "group");
        assert_ne!(copies[0].id, "g");
        assert_eq!(copies[1].attrs["group"], copies[0].id);
        assert_eq!(copies[2].attrs["group"], copies[0].id);
        assert_eq!(copies[1].attrs["xy"], "35,30");
        v.history(false, cx);
        assert!(!v.ws.any_dirty());
    });
    cx.run_until_parked();
    double_click(cx, member);
    editor.read_with(cx, |v, _| {
        assert_eq!(v.ws.doc().unwrap().opened_group(), Some("g"));
        assert!(v.status.contains("已进入组"), "{}", v.status);
    });
    cx.update(|window, cx| redraw(window, cx));
    editor.read_with(cx, |v, _| {
        assert_eq!(v.ws.doc().unwrap().layer_rows(""), vec![(1, 1), (2, 2)]);
    });
    assert!(cx.debug_bounds("group-context").is_some());
    assert!(cx.debug_bounds("layer-1").is_some());
    assert!(cx.debug_bounds("layer-2").is_some());
    // Alt-copy the second member to continue the row at a 10 design-pixel gap.
    let second = point(member.x + px(30. * scale), member.y);
    let near = point(second.x + px(28. * scale), second.y);
    cx.simulate_mouse_move(second, None, alt);
    cx.simulate_mouse_down(second, MouseButton::Left, alt);
    cx.simulate_mouse_move(near, Some(MouseButton::Left), alt);
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        let Some(Gesture::Move(drag)) = &v.preview.stage.gesture else {
            panic!("{}", v.status)
        };
        assert_eq!(drag.feedback.spacing[0].unwrap().gap, 10);
        assert_eq!(
            v.preview.live.as_ref().unwrap().hits.rect(4),
            Some([70, 10, 20, 20])
        );
        assert!(!v.ws.any_dirty());
    });
    cx.simulate_mouse_up(near, MouseButton::Left, alt);
    cx.run_until_parked();
    editor.update_in(cx, |v, _, cx| {
        assert_eq!(v.ws.doc().unwrap().elements[4].attrs["xy"], "70,10");
        v.history(false, cx);
        assert!(!v.ws.any_dirty());
    });
    cx.run_until_parked();
    cx.simulate_click(member, Modifiers::default());
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        assert_eq!(v.ws.doc().unwrap().selection(), vec![1]);
    });
    let scale = editor.read_with(cx, |v, _| v.preview.stage.transform().scale);
    let to = point(member.x + px(5. * scale), member.y + px(4. * scale));
    let free = Modifiers {
        alt: true,
        ..Default::default()
    };
    // Press Alt after starting a move to bypass snapping without copying.
    cx.simulate_mouse_down(member, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::default());
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        let Some(Gesture::Move(drag)) = &v.preview.stage.gesture else {
            panic!("{}", v.status)
        };
        assert_eq!(drag.delta, [5, 0]);
        assert_eq!(drag.feedback.lines[1], Some(10));
    });
    cx.simulate_mouse_move(to, Some(MouseButton::Left), free);
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        let Some(Gesture::Move(drag)) = &v.preview.stage.gesture else {
            panic!("{}", v.status)
        };
        assert_eq!(drag.delta, [5, 4]);
        assert_eq!(drag.feedback.lines, [None; 2]);
        assert_eq!(drag.feedback.spacing, [None; 2]);
        let edits = v.preview.stage.changes().unwrap();
        let group = edits
            .iter()
            .find(|op| op.element == "g")
            .expect("live group bounds");
        assert_eq!(group.attrs["xy"], "15,10");
        assert_eq!(group.attrs["size"], "45,24");
        assert!(!v.ws.any_dirty());
    });
    cx.simulate_mouse_up(to, MouseButton::Left, free);
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        let doc = v.ws.doc().unwrap();
        assert_eq!(doc.elements[0].attrs["size"], "45,24");
        assert_eq!(doc.elements[1].attrs["xy"], "15,14");
    });
    editor.update_in(cx, |v, _, cx| v.history(false, cx));
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        assert!(!v.ws.any_dirty());
        assert_eq!(v.ws.doc().unwrap().opened_group(), Some("g"));
    });
    editor.update_in(cx, |v, window, cx| {
        v.edit_attribute("xy", "10,10", window, cx);
        v.value
            .update(cx, |field, cx| field.set("15,14".into(), cx));
    });
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        assert_eq!(v.preview.stage.hits.rect(1), Some([15, 14, 20, 20]));
        assert_eq!(v.ws.doc().unwrap().elements[1].attrs["xy"], "10,10");
        assert!(!v.ws.any_dirty());
    });
    editor.update_in(cx, |v, _, cx| v.discard_pending(cx));
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        assert_eq!(v.preview.stage.hits.rect(1), Some([10, 10, 20, 20]));
        assert!(!v.ws.any_dirty());
    });
    editor.update_in(cx, |v, window, cx| {
        v.edit_attribute("size", "20,20", window, cx);
        v.value
            .update(cx, |field, cx| field.set("22,32".into(), cx));
        v.stage_attribute(cx);
        let doc = v.ws.doc().unwrap();
        assert_eq!(doc.elements[0].attrs["size"], "50,32", "{}", v.status);
        assert_eq!(doc.elements[1].attrs["size"], "22,32");
        v.history(false, cx);
        assert!(!v.ws.any_dirty());
        window.focus(&v.canvas_focus);
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        assert_eq!(v.ws.doc().unwrap().opened_group(), None);
        assert_eq!(v.ws.doc().unwrap().selection(), vec![0]);
        assert!(v.status.contains("已返回上级"), "{}", v.status);
    });
    editor.read_with(cx, |v, _| {
        assert_eq!(v.ws.doc().unwrap().layer_rows("").len(), 4);
    });
    // 显示列表双击组行同样进入组内。
    let group_row = cx.debug_bounds("layer-0").expect("group row").center();
    double_click(cx, group_row);
    editor.read_with(cx, |v, _| {
        assert_eq!(v.ws.doc().unwrap().opened_group(), Some("g"));
    });
    let leave = cx.debug_bounds("leave-group").expect("leave group button");
    cx.simulate_click(leave.center(), Modifiers::default());
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        assert_eq!(v.ws.doc().unwrap().opened_group(), None);
    });
    println!("GROUP_CONTEXT enter=canvas+layer bounds=preview+commit+undo esc=parent leave=button");
}
#[gpui::test]
#[ignore = "requires Builder UI"]
async fn layer_scroll_window(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let assets = temp.path().join("assets/Basic");
    fs::create_dir_all(&assets).unwrap();
    fs::write(
        assets.join("package.xml"),
        r#"<packageDescription id="abcdefgh"><resources><component id="a1" name="A.xml" path="/"/></resources></packageDescription>"#,
    )
    .unwrap();
    let mut xml = String::from("<component size=\"200,200\">\n  <displayList>\n");
    for i in 0..30 {
        xml.push_str(&format!(
            "    <graph id=\"g{i}\" name=\"g{i}\" xy=\"0,{i}\" size=\"10,10\" type=\"rect\"/>\n"
        ));
    }
    xml.push_str("  </displayList>\n</component>");
    fs::write(assets.join("A.xml"), xml).unwrap();
    let project = fgui_model::Project::open(temp.path())
        .unwrap()
        .with_journal_dir(temp.path().join("logs"));
    let (editor, cx) = cx.add_window_view(|window, cx| {
        let mut v = Editor::new(Workspace::editor(project), window, cx);
        let i = v.ws.entries.iter().position(|e| e.id == "a1").unwrap();
        v.open_tab(i, cx);
        v
    });
    cx.simulate_resize(size(px(1320.), px(800.)));
    cx.run_until_parked();
    editor.update_in(cx, |v, _, cx| {
        v.switch_browser(crate::desktop::docks::Browser::Layers, cx);
        cx.notify();
    });
    cx.run_until_parked();
    let handle = editor.read_with(cx, |v, _| {
        v.preview.stage.scroll.0.borrow().base_handle.clone()
    });
    let bounds = handle.bounds();
    let maximum = handle.max_offset().height;
    assert!(maximum > px(0.));
    let thumb = point(bounds.right() + px(6.), bounds.top() + px(8.));
    let outside = point(bounds.right() + px(85.), bounds.bottom() + px(30.));
    cx.simulate_mouse_down(thumb, MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    cx.simulate_mouse_move(outside, Some(MouseButton::Left), Modifiers::default());
    cx.run_until_parked();
    assert_eq!(handle.offset().y, -maximum, "drag past track");
    cx.simulate_mouse_up(outside, MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    cx.simulate_mouse_move(thumb, None, Modifiers::default());
    cx.run_until_parked();
    assert_eq!(handle.offset().y, -maximum, "release outside");
    let bottom = point(thumb.x, bounds.bottom() - px(7.));
    cx.simulate_mouse_down(bottom, MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    cx.simulate_mouse_move(thumb, Some(MouseButton::Left), Modifiers::default());
    cx.run_until_parked();
    cx.simulate_mouse_up(thumb, MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    assert_eq!(handle.offset().y, px(0.));
    editor.read_with(cx, |v, _| {
        assert!(!v.ws.any_dirty());
        assert_eq!(v.ws.tabs.len(), 1);
    });
    let list = cx.debug_bounds("layer-list").expect("layer list");
    let from = cx.debug_bounds("layer-0").expect("first row").center();
    cx.simulate_mouse_move(from, None, Modifiers::default());
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    cx.simulate_mouse_move(
        point(from.x + px(8.), from.y),
        Some(MouseButton::Left),
        Modifiers::default(),
    );
    cx.run_until_parked();
    let edge = point(list.center().x, list.bottom() - px(4.));
    cx.simulate_mouse_move(edge, Some(MouseButton::Left), Modifiers::default());
    cx.update(|window, cx| redraw(window, cx));
    let offset = editor.read_with(cx, |v, _| {
        v.preview.stage.scroll.0.borrow().base_handle.offset().y
    });
    assert!(
        offset < px(0.),
        "layer list did not auto-scroll: {offset:?}"
    );
    cx.simulate_mouse_up(edge, MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    println!("LAYER_SCROLL offset={offset:?}");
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
        assert_eq!(v.ws.active, 0);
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
    let cancel = cx.debug_bounds("confirm-cancel").unwrap();
    cx.simulate_click(cancel.center(), Modifiers::default());
    cx.run_until_parked();
    // Close Others keeps the active document even when the menu was opened on a sibling.
    let choose_tab = |cx: &mut gpui::VisualTestContext, id: &'static str, cmd: &'static str| {
        let tab = cx.debug_bounds(id).unwrap();
        right_at(cx, tab.center());
        let item = cx.debug_bounds(cmd).unwrap();
        cx.simulate_mouse_move(item.center(), None, Modifiers::default());
        cx.simulate_click(item.center(), Modifiers::default());
        closed(cx);
    };
    choose_tab(cx, "pointer-tab-au3n2s", "context-close-others");
    editor.read_with(cx, |v, cx| {
        assert_eq!(v.ws.tabs.len(), 1);
        assert_eq!(
            v.ws.doc().unwrap().elements[0].attrs["text"],
            "unsaved-menu-test"
        );
        assert!(v.dirty_tab(0, cx));
    });
    choose_tab(cx, "pointer-tab-pstgu6v", "context-close");
    editor.update_in(cx, |v, _, cx| {
        assert!(v.prompt.is_some());
        v.prompt = None;
        assert_eq!(v.ws.tabs.len(), 1);
        v.ws.history(false).unwrap();
        assert!(!v.dirty_tab(0, cx));
        cx.notify();
    });
    cx.run_until_parked();
    choose_tab(cx, "pointer-tab-pstgu6v", "context-close-all");
    editor.read_with(cx, |v, _| assert!(v.ws.tabs.is_empty()));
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
    // The corner itself can fall outside the object hit box. Shift must still grab it.
    let corner = point(r.right(), r.bottom());
    let to = point(corner.x + px(55.), corner.y + px(3.));
    let shift = Modifiers {
        shift: true,
        ..Default::default()
    };
    cx.simulate_mouse_move(corner, None, shift);
    cx.simulate_mouse_down(corner, MouseButton::Left, shift);
    cx.simulate_mouse_move(to, Some(MouseButton::Left), shift);
    cx.simulate_keystrokes("escape");
    cx.simulate_mouse_up(to, MouseButton::Left, shift);
    cx.run_until_parked();
    check(cx, None, 55);
    assert!(!editor.read_with(cx, |v, _| v.ws.any_dirty()));
    cx.simulate_mouse_move(corner, None, shift);
    cx.simulate_mouse_down(corner, MouseButton::Left, shift);
    cx.simulate_mouse_move(to, Some(MouseButton::Left), shift);
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        let live = v
            .preview
            .live
            .as_ref()
            .expect("Shift corner resize preview");
        assert_eq!(live.hits.rect(index), Some([87, 6, 110, 32]));
        assert!(!v.ws.any_dirty());
    });
    cx.simulate_mouse_up(to, MouseButton::Left, shift);
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        assert_eq!(v.ws.doc().unwrap().elements[row].attrs["size"], "110,32");
    });
    editor.update_in(cx, |v, _, cx| v.history(false, cx));
    cx.run_until_parked();
    check(cx, None, 55);
    assert!(!editor.read_with(cx, |v, _| v.ws.any_dirty()));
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
    // Shift on an edge midpoint still edits only that dimension.
    let side = point(east.x + px(16.), east.y + px(24.));
    cx.simulate_mouse_down(east, MouseButton::Left, shift);
    cx.simulate_mouse_move(side, Some(MouseButton::Left), shift);
    cx.run_until_parked();
    editor.read_with(cx, |v, _| {
        let live = v.preview.live.as_ref().expect("edge resize preview");
        let [x, y, width, height] = live.hits.rect(index).unwrap();
        assert_eq!([x, y, height], [87, 6, 16]);
        assert!(width > 55);
    });
    cx.simulate_keystrokes("escape");
    cx.simulate_mouse_up(side, MouseButton::Left, shift);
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
#[ignore = "requires isolated overlap fixture and Builder UI"]
async fn menu_states_window(cx: &mut gpui::TestAppContext) {
    let root = std::path::PathBuf::from(std::env::var_os("REA_PARITY_OVERLAP").unwrap());
    assert!(root.join("overlap.tsv").is_file());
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
    for (step, x, y, locked, initial) in [
        ("blank", 175., 25., false, "other"),
        ("single", 20., 30., false, "other"),
        ("multi", 20., 30., false, "base,other"),
        ("locked-only", 95., 35., true, "other"),
        ("mixed", 20., 30., true, "base,cover"),
        ("through", 55., 35., true, "other"),
        ("copied", 20., 30., true, "base"),
        ("copied-empty", 175., 25., true, "other"),
        ("copied-mixed", 20., 30., true, "base,cover"),
    ] {
        editor.update_in(cx, |v, w, cx| {
            let doc = v.ws.doc().unwrap();
            let row = doc.elements.iter().position(|n| n.id == "cover").unwrap();
            if doc.elements[row]
                .attrs
                .get("locked")
                .is_some_and(|v| v == "true")
                != locked
            {
                v.ws.toggle_layer(row, "locked").unwrap();
            }
            v.ws.clear_selection();
            for id in initial.split(',') {
                let index =
                    v.ws.doc()
                        .unwrap()
                        .elements
                        .iter()
                        .filter(|el| el.depth == 1)
                        .position(|el| el.id == id)
                        .unwrap();
                v.ws.toggle_selection(index);
            }
            if step == "copied" {
                v.ws.copy_selection().unwrap();
            }
            w.focus(&v.canvas_focus);
            cx.notify();
        });
        cx.run_until_parked();
        let point = editor.read_with(cx, |v, _| {
            v.preview.stage.transform().rect([x, y, 0., 0.]).origin
        });
        cx.simulate_mouse_move(point, None, Modifiers::default());
        cx.simulate_mouse_down(point, MouseButton::Right, Modifiers::default());
        cx.simulate_mouse_up(point, MouseButton::Right, Modifiers::default());
        cx.run_until_parked();
        editor.read_with(cx, |v, _| {
            assert!(v.popup.is_some());
            let doc = v.ws.doc().unwrap();
            let ids = doc
                .selection()
                .into_iter()
                .map(|i| doc.elements[doc.row(i).unwrap()].id.as_str())
                .collect::<Vec<_>>();
            let selected = if ids.is_empty() {
                "-".to_owned()
            } else {
                ids.join(",")
            };
            let rows = v.canvas_commands();
            let bits: String = ["cut", "copy", "paste", "delete", "all", "clear"]
                .into_iter()
                .map(|key| {
                    if rows.iter().find(|r| r.0 == key).unwrap().3 {
                        '1'
                    } else {
                        '0'
                    }
                })
                .collect();
            let expected = match step {
                "blank" | "locked-only" => ("-", "000010"),
                "single" | "through" => ("base", "110111"),
                "multi" => ("base,other", "110111"),
                "mixed" => ("base,cover", "000011"),
                "copied" => ("base", "111111"),
                "copied-empty" => ("-", "001010"),
                "copied-mixed" => ("base,cover", "001011"),
                _ => unreachable!(),
            };
            assert_eq!((selected.as_str(), bits.as_str()), expected, "{step}");
            println!("menu\t{step}\t{initial}\t{selected}\t{bits}");
        });
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
    }
}
#[gpui::test]
#[ignore = "requires isolated overlap fixture and Builder UI"]
async fn closed_group_click_window(cx: &mut gpui::TestAppContext) {
    let root = std::path::PathBuf::from(std::env::var_os("REA_PARITY_OVERLAP").unwrap());
    assert!(root.join("overlap.tsv").is_file());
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
    let selection = |cx: &gpui::VisualTestContext| {
        editor.read_with(cx, |v, _| {
            let doc = v.ws.doc().unwrap();
            let ids = doc
                .selection()
                .into_iter()
                .map(|i| doc.elements[doc.row(i).unwrap()].id.as_str())
                .collect::<Vec<_>>();
            if ids.is_empty() {
                "-".to_string()
            } else {
                ids.join(",")
            }
        })
    };
    for (step, x, y, initial, right, expected) in [
        ("left", 30., 35., "other", false, "pair"),
        ("right", 85., 35., "other", true, "pair"),
        ("selected", 85., 35., "pair", true, "pair"),
        ("multi", 85., 35., "pair,other", true, "pair,other"),
        ("reverse", 30., 35., "other,pair", true, "pair,other"),
        ("outside", 30., 35., "other,third", true, "pair"),
        ("sibling", 135., 85., "pair,other", true, "pair,other"),
        ("blank", 175., 25., "pair,other", true, "-"),
    ] {
        editor.update_in(cx, |v, w, cx| {
            v.ws.clear_selection();
            for id in initial.split(',') {
                let i =
                    v.ws.doc()
                        .unwrap()
                        .elements
                        .iter()
                        .filter(|el| el.depth == 1)
                        .position(|el| el.id == id)
                        .unwrap();
                v.ws.toggle_selection(i);
            }
            w.focus(&v.canvas_focus);
            cx.notify();
        });
        cx.run_until_parked();
        let before = selection(cx);
        assert_eq!(
            before,
            if step == "reverse" {
                "pair,other"
            } else {
                initial
            }
        );
        let point = editor.read_with(cx, |v, _| {
            v.preview.stage.transform().rect([x, y, 0., 0.]).origin
        });
        cx.simulate_mouse_move(point, None, Modifiers::default());
        cx.run_until_parked();
        if right {
            cx.simulate_mouse_down(point, MouseButton::Right, Modifiers::default());
            cx.simulate_mouse_up(point, MouseButton::Right, Modifiers::default());
        } else {
            cx.simulate_click(point, Modifiers::default());
        }
        cx.run_until_parked();
        let after = selection(cx);
        editor.read_with(cx, |v, _| {
            assert_eq!(v.popup.is_some(), right, "{step}");
            assert!(!v.ws.any_dirty());
        });
        println!("group-click\t{step}\t{initial}\t{after}\t{right}");
        assert_eq!(after, expected, "{step}");
        if right {
            cx.simulate_keystrokes("escape");
            cx.run_until_parked();
        }
    }
}
#[gpui::test]
#[ignore = "requires isolated overlap fixture and Builder UI"]
async fn overlap_hit_window(cx: &mut gpui::TestAppContext) {
    let root = std::path::PathBuf::from(std::env::var_os("REA_PARITY_OVERLAP").unwrap());
    assert!(root.join("overlap.tsv").is_file());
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
    for (step, x, y, locked, right, expected) in [
        ("lower", 20., 30., false, false, "base"),
        ("upper", 55., 35., false, false, "cover"),
        ("locked", 55., 35., true, false, "base"),
        ("only", 95., 35., true, false, "-"),
        ("right", 55., 35., true, true, "base"),
        ("right-only", 95., 35., true, true, "-"),
        ("restored", 55., 35., false, false, "cover"),
    ] {
        editor.update_in(cx, |v, w, cx| {
            let doc = v.ws.doc().unwrap();
            let row = doc.elements.iter().position(|e| e.id == "cover").unwrap();
            let old = doc.elements[row]
                .attrs
                .get("locked")
                .is_some_and(|v| v == "true");
            if old != locked {
                v.ws.toggle_layer(row, "locked").unwrap();
            }
            let other =
                v.ws.doc()
                    .unwrap()
                    .elements
                    .iter()
                    .position(|e| e.id == "other")
                    .unwrap();
            v.ws.select_only(other);
            w.focus(&v.canvas_focus);
            cx.notify();
        });
        cx.run_until_parked();
        let point = editor.read_with(cx, |v, _| {
            v.preview.stage.transform().rect([x, y, 0., 0.]).origin
        });
        cx.simulate_mouse_move(point, None, Modifiers::default());
        cx.run_until_parked();
        let hover = editor.read_with(cx, |v, _| {
            v.preview
                .stage
                .hover_row()
                .map(|i| v.ws.doc().unwrap().elements[i].id.clone())
                .unwrap_or_else(|| "-".to_owned())
        });
        assert_eq!(hover, expected, "hover {step}");
        if right {
            cx.simulate_mouse_down(point, MouseButton::Right, Modifiers::default());
            cx.simulate_mouse_up(point, MouseButton::Right, Modifiers::default());
        } else {
            cx.simulate_click(point, Modifiers::default());
        }
        cx.run_until_parked();
        editor.read_with(cx, |v, _| {
            let doc = v.ws.doc().unwrap();
            let ids = doc
                .elements
                .iter()
                .enumerate()
                .filter(|(i, n)| n.depth == 1 && doc.selected(*i))
                .map(|(_, n)| n.id.as_str())
                .collect::<Vec<_>>();
            let result = if ids.is_empty() {
                "-".to_string()
            } else {
                ids.join(",")
            };
            println!("overlap\t{step}\t{hover}\t{result}");
            assert_eq!(result, expected, "{step}");
            assert_eq!(v.popup.is_some(), right);
        });
        if right {
            cx.simulate_keystrokes("escape");
            cx.run_until_parked();
        }
    }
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
    for expected in ["ctxlock", "ctxsolo", "ctxgroup"] {
        assert!(
            all.iter().any(|id| id == expected),
            "missing {expected}: {all:?}"
        );
    }
    assert!(!all
        .iter()
        .any(|id| matches!(id.as_str(), "ctxone" | "ctxtwo")));
    right(cx, one);
    assert_eq!(ids(cx), all);
    disabled(cx, "context-delete");
    disabled(cx, "context-cut");
    disabled(cx, "context-rename-batch");
    disabled(cx, "context-copy");
    disabled(cx, "context-duplicate");
    assert_eq!(ids(cx), all);
    escape(cx);
    println!(
        "CTX multi group-protected count={} locked=included members=collapsed",
        all.len()
    );
    cx.simulate_keystrokes("ctrl-shift-a");
    cx.run_until_parked();
    assert!(ids(cx).is_empty());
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
#[ignore = "requires isolated Basic/Builder UI"]
async fn cross_package_trash_window(cx: &mut gpui::TestAppContext) {
    let tmp = isolated_builder_panel();
    let root = tmp.path();
    let project = fgui_model::Project::open(root)
        .unwrap()
        .with_journal_dir(root.join("logs"));
    let target = root.join("assets/Basic/ColorPicker/ColorInputWithPreset.xml");
    let user = root.join("assets/Builder/inspectors/ImagePropsPanel.xml");
    let catalog = root.join("assets/Basic/package.xml");
    let snapshot = || [&target, &user, &catalog].map(|p| fs::read(p).unwrap());
    let before = snapshot();
    let (editor, cx) = cx.add_window_view(|window, cx| {
        let mut v = Editor::new(Workspace::editor(project), window, cx);
        while v.ws.doc().is_some() {
            assert!(!v.ws.any_dirty());
            v.ws.close();
        }
        v.project_tools.selected = Some(
            v.ws.entries
                .iter()
                .position(|e| {
                    e.id == "p06b7x" && v.ws.project.packages[e.package].info.dir == "Basic"
                })
                .unwrap(),
        );
        v
    });
    cx.simulate_resize(size(px(1320.), px(800.)));
    cx.run_until_parked();
    for id in ["menu-label-资源", "menu-command-移入回收站"] {
        let p = cx.debug_bounds(id).unwrap().center();
        cx.simulate_mouse_move(p, None, Modifiers::default());
        cx.simulate_click(p, Modifiers::default());
        cx.run_until_parked();
    }
    editor.update_in(cx, |v, _, cx| {
        assert_eq!(v.editing.as_ref().unwrap().0, "移入回收站");
        v.value.update(cx, |input, cx| {
            input.set("删除 ColorInputWithPreset.xml".into(), cx)
        });
        v.apply(cx);
        assert!(
            v.status.contains("正在引用该资源")
                && v.status.contains("Builder")
                && v.status.contains("节点"),
            "{}",
            v.status
        );
        println!("TRASH\tblocked\t{}", v.status);
        assert!(v
            .ws
            .project
            .find_refs("Basic", "p06b7x")
            .unwrap()
            .iter()
            .any(|hit| hit.package == "Builder"
                && hit.component == "ImagePropsPanel.xml"
                && hit.element_id == "n72"));
    });
    assert!(snapshot() == before);
    assert!(!root.join(".rea-trash").exists());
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
    assert!(!editor.read_with(cx, |v, _| v.resource_picker.is_some() || v.ws.any_dirty()));
    println!("REPLACE self=blocked escape=clean");
    open(cx);
    assert!(editor.read_with(cx, |v, _| v.resource_picker.is_some()));
    cx.simulate_input("au3n5y");
    cx.run_until_parked();
    editor.read_with(cx, |v, cx| {
        assert_eq!(
            v.resource_picker
                .as_ref()
                .unwrap()
                .query
                .read(cx)
                .content
                .to_string(),
            "au3n5y"
        )
    });
    assert!(cx.debug_bounds("resource-preview").is_some());
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(!editor.read_with(cx, |v, _| v.resource_picker.is_some()));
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
        assert!(!editor.read_with(cx, |v, _| v.resource_picker.is_some()));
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
            editor.read_with(cx, |v, _| v.resource_picker.is_some()),
            "{id} replacement unavailable"
        );
        cx.simulate_input(query);
        cx.run_until_parked();
        click(cx, row);
        assert!(!editor.read_with(cx, |v, _| v.resource_picker.is_some()));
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
        this.release(reduced, Modifiers::default(), cx);
        assert_eq!(fs::read(file).unwrap(), regular);
        this.canvas_down(&down(right), window, cx);
        this.release(reduced, Modifiers::default(), cx);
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
        this.release(moved, Modifiers::default(), cx);
        assert_eq!(fs::read(file).unwrap(), triangle);
        this.canvas_down(&down(top), window, cx);
        this.release(moved, Modifiers::default(), cx);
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
        this.release(at(center[0], center[1]), Modifiers::default(), cx);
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
        this.release(to, Modifiers::default(), cx);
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
                    .object_fields(this, kind, &Default::default(), false, cx)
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

#[gpui::test]
#[ignore = "requires Builder UI"]
async fn inspector_wheel_window(cx: &mut gpui::TestAppContext) {
    use gpui::ScrollDelta::{Lines, Pixels};
    let temp = tempfile::tempdir().unwrap();
    let (editor, cx) = navigation_fixture(&temp, cx);
    editor.update_in(cx, |s, _, cx| {
        s.ws.select_only(0);
        cx.notify();
    });
    cx.run_until_parked();
    for (field, slot, start, up, fast) in [
        ("prop-width", "prop-input-width", "20", "21", "30"),
        ("prop-scaleX", "prop-input-scaleX", "1", "1.01", "1.1"),
    ] {
        let pos = cx.debug_bounds(field).unwrap().center();
        cx.simulate_click(pos, Modifiers::default());
        cx.run_until_parked();
        let position = cx.debug_bounds(slot).unwrap().center();
        for (delta, shift, expected) in [
            (Lines(point(0., 3.)), false, up),
            (Lines(point(0., -5.)), false, start),
            (Lines(point(3., 0.)), true, fast),
            (Lines(point(0., -1.)), true, start),
            (Pixels(point(px(0.), px(12.))), false, start),
            (Pixels(point(px(0.), px(12.))), false, up),
        ] {
            cx.simulate_event(gpui::ScrollWheelEvent {
                position,
                delta,
                modifiers: Modifiers {
                    shift,
                    ..Default::default()
                },
                ..Default::default()
            });
            cx.run_until_parked();
            editor.read_with(cx, |s, cx| {
                let input = s.cell.as_ref().unwrap().input.read(cx);
                assert_eq!(input.content.as_ref(), expected, "{field}");
            });
        }
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        assert!(!editor.read_with(cx, |s, _| s.ws.any_dirty()));
    }
}
