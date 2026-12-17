//! Eight-connected regions. Bounds describe the outline; only changed pixels count toward area.
use super::{button, div, rgb, Context, Div, Editor};
use gpui::{prelude::*, px};
use image::RgbaImage;

const PER_PAGE: usize = 4;
#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Filter {
    #[default]
    All,
    Small,
    Large,
}
#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Order {
    #[default]
    Position,
    Largest,
    Smallest,
}
#[derive(Clone, Copy, Default)]
struct Options {
    filter: Filter,
    order: Order,
}
// Runs are exact, unlike bounding boxes: a hole can itself contain another region.
struct Run {
    start: u32,
    end: u32,
    region: usize,
}
struct Region {
    // The first changed pixel may differ from the bounding box's upper left.
    first: u32,
    left: u32,
    top: u32,
    right: u32,
    bottom: u32,
    pixels: u32,
}
#[derive(Default)]
pub(super) struct Regions {
    items: Vec<Region>,
    runs: Vec<Run>,
    hovered: Option<usize>,
    scroll: gpui::ScrollHandle,
    width: u32,
    options: Options,
    visible: Vec<usize>,
    current: Option<usize>,
    page: usize,
}
impl Regions {
    pub(super) fn from_mask(mask: &RgbaImage) -> Self {
        let width = mask.width() as usize;
        let mut items = Vec::new();
        let mut runs = Vec::new();
        let mut pending: Vec<u8> = mask.pixels().map(|p| p[3]).collect();
        let mut stack = Vec::new();
        for first in 0..pending.len() {
            if pending[first] == 0 {
                continue;
            }
            let mut region = Region {
                first: first as u32,
                left: (first % width) as u32,
                top: (first / width) as u32,
                right: 0,
                bottom: 0,
                pixels: 0,
            };
            stack.push(first);
            while let Some(seed) = stack.pop() {
                if pending[seed] == 0 {
                    continue;
                }
                let row = seed / width * width;
                let mut left = seed;
                let mut right = seed + 1;
                while left > row && pending[left - 1] != 0 {
                    left -= 1;
                }
                while right < row + width && pending[right] != 0 {
                    right += 1;
                }
                region.left = region.left.min((left - row) as u32);
                region.right = region.right.max((right - row) as u32);
                region.bottom = region.bottom.max((row / width + 1) as u32);
                region.pixels += (right - left) as u32;
                runs.push(Run {
                    start: left as u32,
                    end: right as u32,
                    region: items.len(),
                });
                pending[left..right].fill(0);
                let lo = (left - row).saturating_sub(1);
                let hi = (right - row + 1).min(width);
                for base in [row.checked_sub(width), Some(row + width)]
                    .into_iter()
                    .flatten()
                {
                    if base >= pending.len() {
                        continue;
                    }
                    let mut run = false;
                    for (i, &pixel) in pending[base + lo..base + hi].iter().enumerate() {
                        if pixel != 0 && !run {
                            stack.push(base + lo + i);
                        }
                        run = pixel != 0;
                    }
                }
            }
            items.push(region);
        }
        runs.sort_unstable_by_key(|run| run.start);
        let mut result = Self {
            runs,
            items,
            width: mask.width(),
            ..Default::default()
        };
        result.rebuild(Options::default());
        result
    }
    pub(super) fn clear(&mut self) {
        *self = Self {
            options: self.options,
            ..Default::default()
        };
    }
    pub(super) fn refresh(&mut self, mask: &RgbaImage) {
        let options = self.options;
        *self = Self::from_mask(mask);
        if options.filter != Filter::All || options.order != Order::Position {
            self.rebuild(options);
        }
    }
    fn rebuild(&mut self, options: Options) {
        let previous = self.current.map(|i| self.visible[i]);
        self.hovered = None;
        self.options = options;
        self.visible.clear();
        self.visible
            .extend(self.items.iter().enumerate().filter_map(|(index, region)| {
                match options.filter {
                    Filter::All => true,
                    Filter::Small => region.pixels <= 512,
                    Filter::Large => region.pixels >= 1024,
                }
                .then_some(index)
            }));
        let items = &self.items;
        match options.order {
            Order::Position => {}
            Order::Largest => self
                .visible
                .sort_unstable_by_key(|&i| (std::cmp::Reverse(items[i].pixels), i)),
            Order::Smallest => self.visible.sort_unstable_by_key(|&i| (items[i].pixels, i)),
        }
        self.current = previous.and_then(|id| self.visible.iter().position(|&i| i == id));
        self.page = self.current.unwrap_or(0) / PER_PAGE;
    }
    fn select(&mut self, i: usize) -> Option<[usize; 2]> {
        let at = self.items[*self.visible.get(i)?].first;
        self.current = Some(i);
        self.page = i / PER_PAGE;
        // The four direct children above the rows are the title, filters, order and headings.
        self.scroll.scroll_to_item(4 + i % PER_PAGE);
        Some([(at % self.width) as usize, (at / self.width) as usize])
    }
    pub(super) fn hit(&self, [x, y]: [usize; 2]) -> Option<usize> {
        if x >= self.width as usize {
            return None;
        }
        let pixel = y * self.width as usize + x;
        let index = self.runs.partition_point(|run| run.end as usize <= pixel);
        let Some(run) = self
            .runs
            .get(index)
            .filter(|run| run.start as usize <= pixel)
        else {
            return None;
        };
        Some(run.region)
    }
    pub(super) fn pick(&mut self, at: [usize; 2]) -> bool {
        let Some(id) = self.hit(at) else {
            return false;
        };
        if !self.visible.contains(&id) {
            self.rebuild(Options {
                filter: Filter::All,
                ..self.options
            });
        }
        self.hovered = None;
        self.visible
            .iter()
            .position(|&n| n == id)
            .and_then(|i| self.select(i))
            .is_some()
    }
    pub(super) fn outline(&self) -> Option<[u32; 4]> {
        let item = self.items.get(self.hovered?)?;
        Some([item.left, item.top, item.right, item.bottom])
    }
    pub(super) fn current_id(&self) -> Option<usize> {
        self.current.and_then(|i| self.visible.get(i).copied())
    }
    pub(super) fn spans(&self, id: usize) -> impl Iterator<Item = std::ops::Range<usize>> + '_ {
        self.runs
            .iter()
            .filter(move |run| run.region == id)
            .map(|run| run.start as usize..run.end as usize)
    }
    pub(super) fn step(&mut self, backward: bool) -> Option<[usize; 2]> {
        let n = self.visible.len();
        if n == 0 {
            return None;
        }
        let i = match (self.current, backward) {
            (None, false) => 0,
            (None, true) => n - 1,
            (Some(i), true) => (i + n - 1) % n,
            (Some(i), false) => (i + 1) % n,
        };
        self.select(i)
    }
    pub(super) fn label(&self) -> String {
        let n = self.visible.len();
        match self.current {
            Some(i) => format!("区域 {}/{n} · Tab 下一个 · Shift+Tab 上一个", i + 1),
            None if n > 0 => format!("{n} 处差异 · Tab 下一个 · Shift+Tab 上一个"),
            None if self.items.is_empty() => "无差异区域".into(),
            None => "当前筛选没有匹配区域".into(),
        }
    }
    pub(super) fn list(&self, cx: &mut Context<Editor>) -> gpui::Stateful<Div> {
        let total = self.items.len();
        let n = self.visible.len();
        let pages = n.div_ceil(PER_PAGE);
        let mut header = div()
            .flex()
            .items_center()
            .gap_1()
            .child(format!("差异区域 {n}/{total}"));
        if pages > 1 {
            for (label, page) in [
                ("上页", (self.page + pages - 1) % pages),
                ("下页", (self.page + 1) % pages),
            ] {
                header = header.child(button(label).on_click(cx.listener(move |v, _, _, cx| {
                    if let Some(p) = v.batch_skin.as_mut().and_then(|b| b.plan.as_mut()) {
                        p.difference.regions.hovered = None;
                        p.difference.regions.page = page;
                        cx.notify();
                    }
                })));
            }
            header = header.child(format!("{}/{pages}", self.page + 1));
        }
        let mut filters = div().flex().flex_wrap().items_center().gap_1();
        for (filter, label, id) in [
            (Filter::All, "全部", "region-all"),
            (Filter::Small, "细小 ≤512 px", "region-small"),
            (Filter::Large, "大块 ≥1024 px", "region-large"),
        ] {
            let active = self.options.filter == filter;
            filters = filters.child(
                button(label)
                    .debug_selector(move || id.into())
                    .when(active, |d| d.bg(rgb(0x30668f)))
                    .on_click(cx.listener(move |v, _, _, cx| {
                        if let Some(p) = v.batch_skin.as_mut().and_then(|b| b.plan.as_mut()) {
                            let regions = &mut p.difference.regions;
                            regions.rebuild(Options {
                                filter,
                                ..regions.options
                            });
                            cx.notify();
                        }
                    })),
            );
        }
        let mut sort = div()
            .flex()
            .flex_wrap()
            .gap_1()
            .items_center()
            .child("排序");
        for (order, label, id) in [
            (Order::Position, "位置", "region-scan"),
            (Order::Largest, "大到小", "region-desc"),
            (Order::Smallest, "小到大", "region-asc"),
        ] {
            sort = sort.child(
                button(label)
                    .debug_selector(move || id.into())
                    .when(self.options.order == order, |d| d.bg(rgb(0x30668f)))
                    .on_click(cx.listener(move |v, _, _, cx| {
                        if let Some(p) = v.batch_skin.as_mut().and_then(|b| b.plan.as_mut()) {
                            let regions = &mut p.difference.regions;
                            regions.rebuild(Options {
                                order,
                                ..regions.options
                            });
                            cx.notify();
                        }
                    })),
            );
        }
        let mut panel = div()
            .id("skin-region-list")
            .max_h(gpui::relative(0.54))
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .flex()
            .flex_col()
            .gap_1()
            .p_2()
            .bg(rgb(0x19222e))
            .text_xs()
            .child(header)
            .child(filters)
            .child(sort);
        if n == 0 {
            return panel.child(self.label());
        }
        panel = panel.child(
            div()
                .flex()
                .justify_between()
                .text_color(rgb(0xb6c8d7))
                .child("左上角 (X, Y)")
                .child("宽 × 高")
                .child("变化像素"),
        );
        for (i, &id) in self
            .visible
            .iter()
            .enumerate()
            .skip(self.page * PER_PAGE)
            .take(PER_PAGE)
        {
            let a = &self.items[id];
            panel = panel.child(
                div()
                    .id(("region-item", i))
                    .debug_selector(move || format!("region-item-{i}"))
                    .flex()
                    .items_center()
                    .gap_1()
                    .cursor_pointer()
                    .px_1()
                    .py_1()
                    .bg(rgb(if self.current == Some(i) {
                        0x335e84
                    } else {
                        0x252d36
                    }))
                    .hover(|d| d.bg(rgb(0x40618a)))
                    .on_hover(cx.listener(move |v, inside: &bool, _, cx| {
                        let Some(plan) = v.batch_skin.as_mut().and_then(|b| b.plan.as_mut()) else {
                            return;
                        };
                        let regions = &mut plan.difference.regions;
                        if *inside
                            && regions.visible.get(i) == Some(&id)
                            && regions.page == i / PER_PAGE
                        {
                            regions.hovered = Some(id);
                        } else if regions.hovered == Some(id) {
                            regions.hovered = None;
                        } else {
                            return;
                        }
                        cx.notify();
                    }))
                    .child(div().w(px(106.)).child(format!("({}, {})", a.left, a.top)))
                    .child(div().flex_1().child(format!(
                        "{} × {}",
                        a.right - a.left,
                        a.bottom - a.top
                    )))
                    .child(a.pixels.to_string())
                    .on_click(cx.listener(move |v, _, _, cx| {
                        if let Some(p) = v.batch_skin.as_mut().and_then(|b| b.plan.as_mut()) {
                            if let Some(at) = p.difference.regions.select(i) {
                                p.focus_region(at);
                                cx.notify();
                            }
                        }
                    })),
            );
        }
        panel
    }
}
#[cfg(test)]
impl Editor {
    pub(in crate::desktop) fn skin_link(&self) -> (Option<usize>, Option<[u32; 4]>) {
        let r = &self
            .batch_skin
            .as_ref()
            .unwrap()
            .plan
            .as_ref()
            .unwrap()
            .difference
            .regions;
        (r.current, r.outline())
    }
}
#[test]
fn skin_regions_count_fill_not_bounds_and_filter_navigation() {
    let mut mask = RgbaImage::new(120, 70);
    for y in 0..32 {
        for x in 0..32 {
            if x == 0 || y == 0 || x == 31 || y == 31 {
                mask.put_pixel(x, y, image::Rgba([0, 0, 0, 255]));
            }
            mask.put_pixel(x + 40, y, image::Rgba([0, 0, 0, 255]));
        }
    }
    for x in [0, 3, 6, 9, 12] {
        mask.put_pixel(x, 69, image::Rgba([0, 0, 0, 255]));
    }
    let mut r = Regions::from_mask(&mask);
    let hollow = &r.items[0];
    assert_eq!((hollow.right, hollow.bottom, hollow.pixels), (32, 32, 124));
    assert!(!r.pick([15, 15]), "hollow interior");
    assert!(!r.pick([120, 0]), "past right edge");
    assert!(r.pick([12, 69]));
    assert_eq!((r.current, r.page), (Some(6), 1));
    assert!(r.pick([31, 31]));
    assert_eq!(r.step(true), Some([12, 69]));
    assert_eq!(r.page, 1);
    r.rebuild(Options {
        filter: Filter::Small,
        order: Order::Smallest,
    });
    assert_eq!(r.visible.len(), 6);
    assert_eq!(r.step(false), Some([0, 0]));
    assert_eq!(r.step(false), Some([0, 69]));
    assert_eq!(r.page, 0);
    r.rebuild(Options {
        filter: Filter::Large,
        order: Order::Largest,
    });
    assert_eq!(r.current, None);
    assert_eq!(r.step(true), Some([40, 0]));
    assert_eq!(r.step(false), Some([40, 0]));
    assert!(r.pick([1, 0]));
    assert_eq!(r.current, Some(1));
    assert_eq!(r.visible.len(), 7);
    assert!(!r.pick([32, 0]));
    assert_eq!(r.current, Some(1));
    r.refresh(&RgbaImage::new(1, 1));
    assert_eq!(r.step(false), None);
}
#[test]
fn skin_regions_diagonals_holes_row_edges_and_wrap() {
    let mut mask = RgbaImage::new(8, 6);
    assert_eq!(Regions::from_mask(&mask).step(false), None);
    // A hollow outline, a pair linked diagonally and a separate pixel at the next row start.
    for (x, y) in [
        (1, 0),
        (2, 0),
        (3, 0),
        (1, 1),
        (3, 1),
        (1, 2),
        (2, 2),
        (3, 2),
        (6, 2),
        (7, 3),
        (0, 4),
    ] {
        mask.put_pixel(x, y, image::Rgba([1, 2, 3, 255]));
    }
    let mut r = Regions::from_mask(&mask);
    assert_eq!(r.step(true), Some([0, 4]));
    for expected in [[1, 0], [6, 2], [0, 4], [1, 0]] {
        assert_eq!(r.step(false), Some(expected));
    }
    assert_eq!(r.step(true), Some([0, 4]));
}
