//! One occurrence is one explicit XML attribute, not one rendered pixel or object.
pub(in crate::desktop) mod batch;
mod library;
use super::super::LiveKey;
use super::{div, palette, px, rgb, Context, Div, Editor, Stage};
use crate::{
    input::TextInput,
    workspace::{AttributeChange, Workspace},
};
use gpui::{prelude::*, Entity, Focusable, Window};
use std::collections::BTreeMap;

type Color = [u8; 4];
const KEYS: [(&str, &str); 3] = [
    ("color", "颜色"),
    ("fillColor", "填充"),
    ("lineColor", "描边"),
];
// Each source/attribute pair is looked up in the original scan exactly once.
// A narrowly scoped rule takes priority over an all-attributes fallback.
pub(in crate::desktop) type Theme = BTreeMap<(Color, Option<usize>), Color>;
fn scope_name(filter: Option<usize>) -> &'static str {
    filter.map_or("全部", |i| KEYS[i].1)
}
struct Usage {
    row: usize,
    locate: usize,
    id: String,
    label: String,
    kind: usize,
    writable: bool,
}
pub(super) struct Scan {
    entry: usize,
    revision: u64,
    group: Option<String>,
    uses: BTreeMap<Color, Vec<Usage>>,
    filter: Option<usize>,
    source: Option<Color>,
    exceptions: std::collections::BTreeSet<(usize, usize)>,
    loaded_theme: Option<String>,
    rules: Theme,
    pub(super) library: Option<library::Library>,
    pub input: Entity<TextInput>,
    error: String,
}
impl Scan {
    fn new(ws: &Workspace, input: Entity<TextInput>) -> Result<Self, String> {
        let doc = ws.doc().ok_or("请打开组件")?;
        if !doc.pending.is_empty() {
            return Err("请先处理暂存属性".into());
        }
        let mut uses = BTreeMap::<Color, Vec<Usage>>::new();
        let mut ids = BTreeMap::new();
        for el in &doc.elements {
            *ids.entry(&el.id).or_insert(0usize) += 1;
        }
        for (index, row) in doc.layer_rows("") {
            let el = &doc.elements[row];
            let locate = if el.attrs.contains_key("group") {
                doc.group_index(index)
                    .and_then(|i| doc.row(i))
                    .unwrap_or(row)
            } else {
                row
            };
            for (kind, (key, label)) in KEYS.iter().copied().enumerate() {
                let Some(color) = el
                    .attrs
                    .get(key)
                    .filter(|v| v.starts_with('#'))
                    .and_then(|v| palette::parse(v))
                else {
                    continue;
                };
                let writable =
                    ws.writable() && ids[&el.id] == 1 && doc.batch_value(row, key, None).is_some();
                let name = if el.name.is_empty() {
                    el.kind.as_str()
                } else {
                    &el.name
                };
                uses.entry(color).or_default().push(Usage {
                    row,
                    locate,
                    id: el.id.clone(),
                    label: format!(
                        "{name} [{}] · {label}{}",
                        el.id,
                        if writable { "" } else { " · 只读" }
                    ),
                    kind,
                    writable,
                });
            }
        }
        Ok(Self {
            entry: doc.entry,
            revision: doc.revision,
            group: doc.opened_group().map(str::to_owned),
            uses,
            filter: None,
            source: None,
            exceptions: Default::default(),
            loaded_theme: None,
            rules: Theme::new(),
            library: None,
            input,
            error: String::new(),
        })
    }
    fn current(&self, ws: &Workspace) -> bool {
        ws.doc().is_some_and(|doc| {
            doc.entry == self.entry
                && doc.revision == self.revision
                && doc.pending.is_empty()
                && doc.opened_group() == self.group.as_deref()
        })
    }
    fn matching(&self, c: Color) -> impl Iterator<Item = &Usage> {
        self.uses
            .get(&c)
            .into_iter()
            .flatten()
            .filter(|u| self.filter.is_none_or(|k| k == u.kind))
    }
    fn theme(&self, to: Option<Color>) -> Theme {
        let mut rules = self.rules.clone();
        if let (Some(from), Some(to)) = (self.source, to) {
            let key = (from, self.filter);
            if to == from {
                rules.remove(&key);
            } else if self.matching(from).any(|u| u.writable) {
                rules.insert(key, to);
            }
        }
        rules
    }
    fn replacements<'a>(
        &'a self,
        rules: &'a Theme,
    ) -> impl Iterator<Item = (&'a Usage, Color)> + 'a {
        self.replacements_except(rules, &self.exceptions)
    }
    fn replacements_except<'a>(
        &'a self,
        rules: &'a Theme,
        except: &'a std::collections::BTreeSet<(usize, usize)>,
    ) -> impl Iterator<Item = (&'a Usage, Color)> + 'a {
        self.uses.iter().flat_map(move |(&from, uses)| {
            let fallback = rules.get(&(from, None));
            uses.iter()
                .filter(|u| u.writable && !except.contains(&(u.row, u.kind)))
                .filter_map(move |u| {
                    let to = *rules.get(&(from, Some(u.kind))).or(fallback)?;
                    Some((u, to))
                })
        })
    }
    fn changes(&self, rules: &Theme) -> Vec<AttributeChange> {
        self.replacements(rules)
            .map(|(u, to)| AttributeChange {
                row: u.row,
                id: u.id.clone(),
                key: KEYS[u.kind].0.to_owned(),
                value: palette::hex(to),
            })
            .collect()
    }
    fn choose(
        &mut self,
        from: Color,
        filter: Option<usize>,
        w: &mut Window,
        cx: &mut Context<Editor>,
    ) {
        self.source = Some(from);
        self.filter = filter;
        self.error.clear();
        let value = self.rules.get(&(from, filter)).copied().unwrap_or(from);
        self.input
            .update(cx, |f, cx| f.set(palette::hex(value), cx));
        w.focus(&self.input.focus_handle(cx));
        cx.notify();
    }
    fn active_theme(&self, cx: &gpui::App, override_color: Option<Color>) -> Option<Theme> {
        let target = if self.source.is_some() {
            Some(override_color.or_else(|| palette::parse(&self.input.read(cx).content))?)
        } else {
            None
        };
        Some(self.theme(target))
    }
}
#[gpui::test]
async fn color_scan_protects_locked_and_bound_uses(cx: &mut gpui::TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let assets = temp.path().join("assets/Basic");
    std::fs::create_dir_all(&assets).unwrap();
    std::fs::write(assets.join("package.xml"),r#"<packageDescription id="abcdefgh"><resources><component id="a1" name="A.xml" path="/"/></resources></packageDescription>"#).unwrap();
    let xml = r##"<component size="150,60">
  <displayList>
    <graph id="a" xy="0,0" size="20,20" type="rect" fillColor="#ff0000" lineColor="#FFFF0000"/>
    <graph id="b" xy="25,0" size="20,20" type="rect" locked="true" fillColor="#FF0000"/>
    <text id="c" xy="50,0" size="20,20" color="#ff0000"><gearColor controller="mode"/></text>
    <graph id="d" xy="75,0" size="20,20" type="rect" fillColor="#80FF0000"/>
  </displayList>
</component>"##;
    std::fs::write(assets.join("A.xml"), xml).unwrap();
    let mut ws = Workspace::editor(
        fgui_model::Project::open(temp.path())
            .unwrap()
            .with_journal_dir(temp.path().join("logs")),
    );
    ws.open(ws.entries.iter().position(|e| e.id == "a1").unwrap())
        .unwrap();
    let mut scan = Scan::new(&ws, cx.new(|cx| TextInput::new("", cx))).unwrap();
    let red = [255, 0, 0, 255];
    assert_eq!(scan.matching(red).count(), 4);
    assert_eq!(scan.matching([255, 0, 0, 128]).count(), 1);
    scan.source = Some(red);
    let green = [0, 255, 0, 255];
    let blue = [0, 0, 255, 255];
    scan.rules = scan.theme(Some(green));
    scan.filter = Some(2);
    let changes = scan.changes(&scan.theme(Some(blue)));
    assert_eq!(changes.len(), 2);
    ws.save_changes(&changes).unwrap();
    assert!(!scan.current(&ws));
    let el = &ws.doc().unwrap().elements;
    assert_eq!(el[0].attrs["fillColor"], "#00FF00");
    assert_eq!(el[0].attrs["lineColor"], "#0000FF");
    assert_eq!(el[1].attrs["fillColor"], "#FF0000");
    assert_eq!(el[2].attrs["color"], "#ff0000");
    assert_eq!(el[4].attrs["fillColor"], "#80FF0000");
    ws.history(false).unwrap();
    assert!(!ws.any_dirty());
}
impl Stage {
    pub(in crate::desktop) fn scan_key(
        &mut self,
        ws: &Workspace,
        cx: &Context<Editor>,
    ) -> Option<LiveKey> {
        let scan = self.scan.as_ref()?;
        if !scan.current(ws)
            || self.matrix_input.is_some()
            || self.rename_input.is_some()
            || self.gap_input.is_some()
            || self.presets.is_some()
            || self.brush.is_some()
            || self.grid_input.is_some()
        {
            self.scan = None;
            self.picker = None;
            return None;
        }
        if self.picker.as_ref().is_some_and(|p| p.sampling) {
            return None;
        }
        let to = self
            .picker_preview(&scan.input, cx)
            .and_then(|v| palette::parse(&v));
        let rules = scan.active_theme(cx, to)?;
        scan.replacements(&rules).next()?;
        Some(LiveKey::Recolor(rules))
    }
    pub(in crate::desktop) fn scan_preview(
        &self,
        ws: &Workspace,
        rules: &Theme,
    ) -> Result<Vec<fgui_model::SetOp>, String> {
        let scan = self.scan.as_ref().ok_or("配色面板已关闭")?;
        ws.preview_changes(&scan.changes(rules))
    }
    pub(in crate::desktop) fn scan_error(&mut self, err: String) {
        if let Some(scan) = &mut self.scan {
            scan.error = err;
        }
    }
}
impl Editor {
    pub(in crate::desktop) fn toggle_scan(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.preview.stage.gesture.is_some() || !self.leave(cx) {
            return;
        }
        let stage = &mut self.preview.stage;
        if stage.scan.take().is_none() {
            let input = cx.new(|cx| TextInput::new("目标色", cx));
            cx.observe(&input, |this, _, cx| {
                if let Some(scan) = &mut this.preview.stage.scan {
                    scan.error.clear();
                }
                cx.notify()
            })
            .detach();
            match Scan::new(&self.ws, input) {
                Ok(scan) => {
                    stage.scan = Some(scan);
                    stage.brush = None;
                    stage.presets = None;
                    stage.end_measure();
                }
                Err(e) => self.status = e,
            }
        }
        w.focus(&self.canvas_focus);
        cx.notify();
    }
    fn pin_color(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(scan) = &mut self.preview.stage.scan else {
            return;
        };
        let Some(theme) = scan.active_theme(cx, None) else {
            return;
        };
        scan.rules = theme;
        scan.source = None;
        scan.error.clear();
        w.focus(&self.canvas_focus);
        cx.notify();
    }
    fn replace_color(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let stage = &mut self.preview.stage;
        let Some(scan) = &mut stage.scan else {
            return;
        };
        if !scan.current(&self.ws)
            || !self.ws.writable()
            || self.editing.is_some()
            || stage.gesture.is_some()
        {
            return;
        }
        let Some(theme) = scan.active_theme(cx, None).filter(|r| !r.is_empty()) else {
            return;
        };
        if !matches!(self.preview.live.as_ref().map(|l|&l.key),Some(LiveKey::Recolor(shown)) if shown==&theme)
        {
            scan.error = "请等待换色预览完成".into();
            cx.notify();
            return;
        }
        let changes = scan.changes(&theme);
        if changes.is_empty() {
            return;
        }
        match self.ws.save_changes(&changes) {
            Ok(()) => {
                self.status = format!("已替换 {} 处颜色", changes.len());
                stage.scan = None;
                w.focus(&self.canvas_focus);
            }
            Err(err) => scan.error = err,
        }
        cx.notify();
    }
}
pub(super) fn panel(scan: &Scan, cx: &mut Context<Editor>) -> Div {
    if let Some(lib) = &scan.library {
        return library::panel(scan, lib, cx);
    }
    let mut head = div()
        .flex()
        .flex_wrap()
        .gap_1()
        .items_center()
        .child("组件配色");
    for (id, label, filter) in [
        ("all", "全部", None),
        ("color", "颜色", Some(0)),
        ("fill", "填充", Some(1)),
        ("line", "描边", Some(2)),
    ] {
        head = head.child(
            div()
                .id(id)
                .debug_selector(move || format!("scan-filter-{id}"))
                .cursor_pointer()
                .rounded_sm()
                .px_2()
                .py_1()
                .bg(rgb(if scan.filter == filter {
                    0x335e84
                } else {
                    0x454545
                }))
                .hover(|d| d.bg(rgb(0x456780)))
                .child(label)
                .on_click(cx.listener(move |this, _, w, cx| {
                    if let Some(scan) = &mut this.preview.stage.scan {
                        if scan.filter == filter {
                            return;
                        }
                        scan.filter = filter;
                        scan.error.clear();
                        if let Some(from) =
                            scan.source.filter(|&c| scan.matching(c).next().is_some())
                        {
                            scan.choose(from, filter, w, cx);
                            return;
                        }
                        scan.source = None;
                        w.focus(&this.canvas_focus);
                        cx.notify();
                    }
                })),
        );
    }
    let mut colors = div().id("scan-list").flex_1().min_w_0().overflow_y_scroll();
    let mut n = 0usize;
    let mut total = 0;
    for &color in scan.uses.keys() {
        let count = scan.matching(color).count();
        if count == 0 {
            continue;
        }
        total += count;
        let i = n;
        n += 1;
        colors = colors.child(
            div()
                .id(("scan", i))
                .debug_selector(move || format!("scan-color-{i}"))
                .flex()
                .items_center()
                .gap_2()
                .cursor_pointer()
                .px_1()
                .py_1()
                .bg(rgb(if scan.source == Some(color) {
                    0x335e84
                } else {
                    0x242a30
                }))
                .hover(|d| d.bg(rgb(0x456780)))
                .child(palette::chip(color))
                .child(format!("{}  ·  {count} 处", palette::hex(color)))
                .on_click(cx.listener(move |this, _, w, cx| {
                    if let Some(scan) = &mut this.preview.stage.scan {
                        scan.choose(color, scan.filter, w, cx);
                    }
                })),
        );
    }
    let mut places = div()
        .id("scan-places")
        .flex_1()
        .min_w_0()
        .overflow_y_scroll();
    let mut count = 0;
    if let Some(from) = scan.source {
        for (i, u) in scan.matching(from).enumerate() {
            let row = u.locate;
            let excepted = scan.exceptions.contains(&(u.row, u.kind));
            count += usize::from(u.writable && !excepted);
            places = places.child(
                div()
                    .id(("scan-place", i))
                    .debug_selector(move || format!("scan-place-{i}"))
                    .cursor_pointer()
                    .px_2()
                    .py_1()
                    .hover(|d| d.bg(rgb(0x456780)))
                    .text_color(rgb(if u.writable { 0xe3eef6 } else { 0xb9b9b9 }))
                    .child(if excepted {
                        format!("{} · 主题例外", u.label)
                    } else {
                        u.label.clone()
                    })
                    .on_click(cx.listener(move |this, _, w, cx| {
                        if this
                            .preview
                            .stage
                            .scan
                            .as_ref()
                            .is_some_and(|v| v.current(&this.ws))
                        {
                            this.pick_overlap(row, w, cx);
                            this.center_selection(w, cx);
                        }
                    })),
            );
        }
    } else {
        places = places.child(if total == 0 {
            "当前范围没有显式用色"
        } else {
            "选颜色查看用处，点击对象定位"
        });
    }
    let mut panel = div()
        .flex()
        .flex_col()
        .flex_none()
        .gap_1()
        .py_1()
        .px_2()
        .text_xs()
        .text_color(rgb(0xeeeeee))
        .bg(rgb(0x2d333a))
        .child(
            head.child(format!("{n} 色 · {total} 处"))
                .child(
                    super::button("方案库")
                        .debug_selector(|| "theme-library".into())
                        .on_click(cx.listener(|this, _, w, cx| this.toggle_theme_library(w, cx))),
                )
                .child(
                    super::button("关闭 Esc")
                        .on_click(cx.listener(|this, _, w, cx| this.toggle_scan(w, cx))),
                ),
        )
        .child(div().flex().gap_2().h(px(104.)).child(colors).child(places));
    if let Some(from) = scan.source {
        let to = palette::parse(&scan.input.read(cx).content);
        let input = scan.input.clone();
        let mut bar = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .child(format!("{} →", palette::hex(from)))
            .child(div().w(px(112.)).child(scan.input.clone()))
            .child(
                super::button("调色板")
                    .debug_selector(|| "scan-picker".into())
                    .on_click(cx.listener(move |this, _, w, cx| {
                        this.open_palette(palette::Target::Field(input.clone()), w, cx)
                    })),
            );
        if count == 0 {
            bar = bar.child("该颜色的用处均为只读或主题例外");
        } else if let Some(to) = to {
            bar = bar.child(palette::chip(to));
            let existing = scan.rules.contains_key(&(from, scan.filter));
            if from != to || existing {
                bar = bar.child(
                    super::button(if existing {
                        "更新规则"
                    } else {
                        "加入主题"
                    })
                    .debug_selector(|| "scan-pin".into())
                    .on_click(cx.listener(|this, _, w, cx| this.pin_color(w, cx))),
                );
            }
            bar = bar.child(format!("可替换 {count} 处"));
        } else {
            bar = bar.child("请输入 HEX 或 RGBA");
        }
        panel = panel.child(bar);
    }
    if !scan.rules.is_empty() {
        let mut list = div().id("theme-rules").max_h(px(88.)).overflow_y_scroll();
        for (i, (&(from, filter), &to)) in scan.rules.iter().enumerate() {
            let mut row = div()
                .id(("theme-row", i))
                .flex()
                .items_center()
                .gap_2()
                .py_1()
                .child(scope_name(filter))
                .child(palette::chip(from))
                .child(format!("{} → {}", palette::hex(from), palette::hex(to)))
                .child(palette::chip(to));
            row = row
                .child(
                    super::button("编辑")
                        .debug_selector(move || format!("theme-edit-{i}"))
                        .on_click(cx.listener(move |this, _, w, cx| {
                            if let Some(scan) = &mut this.preview.stage.scan {
                                scan.choose(from, filter, w, cx);
                            }
                        })),
                )
                .child(
                    super::button("移除")
                        .debug_selector(move || format!("theme-remove-{i}"))
                        .on_click(cx.listener(move |this, _, w, cx| {
                            if let Some(scan) = &mut this.preview.stage.scan {
                                scan.rules.remove(&(from, filter));
                                if scan.source == Some(from) && scan.filter == filter {
                                    scan.source = None;
                                }
                                scan.error.clear();
                                w.focus(&this.canvas_focus);
                                cx.notify();
                            }
                        })),
                );
            list = list.child(row);
        }
        panel = panel.child(list);
    }
    if let Some(theme) = scan
        .active_theme(cx, None)
        .filter(|theme| !theme.is_empty())
    {
        let total = scan.replacements(&theme).count();
        let mut summary = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .child(format!("预览 {} 条规则 · 共 {total} 处", theme.len()));
        if theme
            .keys()
            .any(|(c, k)| k.is_some() && theme.contains_key(&(*c, None)))
        {
            summary = summary.child("指定属性优先于全部");
        }
        if scan.source.is_some() && theme != scan.rules {
            summary = summary.child("含当前输入");
        }
        panel = panel.child(summary.when(total == 0, |d| d.child("无可替换项")).when(
            total > 0,
            |summary| {
                summary.child(
                    super::button(if theme.len() > 1 {
                        "应用主题"
                    } else {
                        "确认替换"
                    })
                    .debug_selector(|| "scan-apply".into())
                    .on_click(cx.listener(|this, _, w, cx| this.replace_color(w, cx))),
                )
            },
        ));
    }
    panel
        .when(!scan.error.is_empty(), |d| {
            d.child(div().text_color(rgb(0xffae8c)).child(scan.error.clone()))
        })
        .on_key_down(cx.listener(|this, e: &gpui::KeyDownEvent, w, cx| {
            if e.keystroke.key == "escape" {
                this.toggle_scan(w, cx);
                cx.stop_propagation();
            }
        }))
}
