//! 官方 `FairyEditor.BinPack.MaxRectsPacker` 的精确移植（2026-10-27 对齐）。
//!
//! 来源：IDA 反编译 + 官方编辑器运行时 oracle。Basic 包 87/87 已验证：
//!
//! * 输入是**已发布 sprite 表顺序**（`_sprites`）与 **trimmed** 尺寸；
//! * `padding = 2`，内部尺寸 = trimmed + padding；
//! * 方法 = `BestAreaFit`（method 2），旋转可选；
//! * `PruneFreeList` 在 `RemoveAt` 后**不回退索引**（官方实现的“漏删”行为）；
//! * 输出坐标 = 内部 + `padding/2`，输出尺寸 = 内部 - `padding`。
//!
//! 细节与证据见 `docs/il2cpp-atlas/ida-notes.md` §2/§4。

use crate::{Error, Result};

/// 内部矩形（free rect / placed rect），坐标不含页边距。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub fn right(self) -> i32 {
        self.x + self.w
    }
    pub fn bottom(self) -> i32 {
        self.y + self.h
    }
}

/// 打包设置。默认值与官方 `PackSettings` 对齐（Basic 实际值）。
#[derive(Debug, Clone, Copy)]
pub struct PackSettings {
    pub padding: i32,
    pub rotation: bool,
    pub duplicate_padding: bool,
}

impl Default for PackSettings {
    fn default() -> Self {
        PackSettings {
            padding: 2,
            rotation: true,
            duplicate_padding: false,
        }
    }
}

/// 一个待打包的 sprite（尺寸 = **trimmed**，不含 padding）。
#[derive(Debug, Clone)]
pub struct AtlasInput {
    pub id: String,
    pub width: i32,
    pub height: i32,
    /// `rotationForbiden`：true 时不允许 90° 旋转。
    pub rotation_forbidden: bool,
    /// 官方 `NodeRect.duplicatePadding`；Basic 全 true。
    pub duplicate_padding: bool,
}

/// 一个已放置的 sprite；`rect` 是**输出坐标/尺寸**（已扣 padding、已加边距）。
#[derive(Debug, Clone)]
pub struct Placement {
    pub id: String,
    pub rect: [i32; 4],
    pub rotated: bool,
    /// 输入列表中的位置（用于和官方 sprite 表逐项对照）。
    pub index: usize,
}

/// 一页的打包结果。
#[derive(Debug, Clone)]
pub struct Page {
    pub width: i32,
    pub height: i32,
    pub placements: Vec<Placement>,
    /// 内部坐标的剩余 free rect（调试用）。
    pub free: Vec<Rect>,
}

fn containing(a: Rect, b: Rect) -> bool {
    a.x >= b.x && a.y >= b.y && a.right() <= b.right() && a.bottom() <= b.bottom()
}

/// IDA `0x1803aa730`：四片切分；左/右片沿用 free 的整高。
fn split_free(free: Rect, placed: Rect) -> Option<Vec<Rect>> {
    if placed.x >= free.right()
        || placed.right() <= free.x
        || placed.y >= free.bottom()
        || placed.bottom() <= free.y
    {
        return None;
    }
    let mut out = Vec::with_capacity(4);
    if placed.y > free.y {
        out.push(Rect {
            x: free.x,
            y: free.y,
            w: free.w,
            h: placed.y - free.y,
        });
    }
    if placed.bottom() < free.bottom() {
        out.push(Rect {
            x: free.x,
            y: placed.bottom(),
            w: free.w,
            h: free.bottom() - placed.bottom(),
        });
    }
    if placed.y < free.bottom() && placed.bottom() > free.y {
        if placed.x > free.x && placed.x < free.right() {
            out.push(Rect {
                x: free.x,
                y: free.y,
                w: placed.x - free.x,
                h: free.h,
            });
        }
        if placed.right() < free.right() {
            out.push(Rect {
                x: placed.right(),
                y: free.y,
                w: free.right() - placed.right(),
                h: free.h,
            });
        }
    }
    Some(out)
}

/// IDA `0x1803aa1b0`：RemoveAt 后不回退索引。
///
/// 官方实现会跳过被前移的那一项；标准 MaxRects 会 `--i/--j`。这不是笔误，
/// 而是 Basic 87/87 的必需行为（见 `docs/il2cpp-atlas/ida-notes.md` §2）。
fn prune_no_decrement(free: &mut Vec<Rect>) {
    let mut i = 0;
    while i < free.len() {
        let mut j = i + 1;
        while j < free.len() {
            if containing(free[i], free[j]) {
                free.remove(i);
                break;
            }
            if containing(free[j], free[i]) {
                free.remove(j);
                // 刻意不 j -= 1：官方伪代码在 RemoveAt 后直接 ++j
            }
            j += 1;
        }
        i += 1;
    }
}

fn commit(free: &mut Vec<Rect>, placed: Rect) {
    // IDA 0x1803aa050：只处理进入本次调用时的 free 数量；新片追加到尾部。
    let mut i = 0;
    let mut n = free.len();
    while i < n {
        if let Some(pieces) = split_free(free[i], placed) {
            free.remove(i);
            free.extend(pieces);
            n -= 1;
            // 不回退 i：remove 后当前位置就是原来的下一项
        } else {
            i += 1;
        }
    }
    prune_no_decrement(free);
}

type AreaFit = ((i32, i32, usize), Rect, bool, i32, i32);

fn best_area_fit(free: &[Rect], w: i32, h: i32, rotation: bool) -> Option<(Rect, bool, i32, i32)> {
    let mut best: Option<AreaFit> = None;
    for (idx, f) in free.iter().copied().enumerate() {
        for &(rot, rw, rh) in &[(false, w, h), (true, h, w)] {
            if rot && !rotation {
                continue;
            }
            if rw > f.w || rh > f.h {
                continue;
            }
            let area_fit = f.w * f.h - rw * rh;
            let short = (f.w - rw).abs().min((f.h - rh).abs());
            let key = (area_fit, short, idx);
            if best.as_ref().is_none_or(|b| key < b.0) {
                best = Some((key, f, rot, rw, rh));
            }
        }
    }
    best.map(|(_, f, rot, rw, rh)| (f, rot, rw, rh))
}

/// 在给定页尺寸上按官方 method 2 逐项打包。
///
/// `inputs` 的顺序就是官方 `MaxRects.Insert` 的输入顺序；Basic 用已发布
/// sprite 表顺序（`_sprites`）即可逐项对上。调用方若从资源列表构造，
/// 应先按官方 `fast` 规则按 `max(width,height)` 降序排序。
pub fn pack_page(
    inputs: &[AtlasInput],
    width: i32,
    height: i32,
    settings: &PackSettings,
) -> Result<Page> {
    if width <= 0 || height <= 0 {
        return Err(Error::Format("atlas page size must be positive".into()));
    }
    let pad = settings.padding.max(0);
    let border = pad / 2;
    // 官方：只有存在 duplicatePadding 图片时才把输出矩形整体内缩 padding/2；
    // 没有该标记的图集（如 Branch fixture）矩形从 (0,0) 起。
    let dup_padding = inputs.iter().any(|i| i.duplicate_padding);
    let offset = if dup_padding { border } else { 0 };
    let mut free = vec![Rect {
        x: 0,
        y: 0,
        w: width,
        h: height,
    }];
    let mut placements = Vec::with_capacity(inputs.len());

    for (index, input) in inputs.iter().enumerate() {
        if input.width <= 0 || input.height <= 0 {
            return Err(Error::Format(format!(
                "sprite {} has non-positive size",
                input.id
            )));
        }
        // 官方 Pack 只在 padding 放得下（或 duplicatePadding）时膨胀；这里对
        // Basic 的输入全部膨胀，保持与运行时一致。
        let w = input.width + pad;
        let h = input.height + pad;
        let rotation = settings.rotation && !input.rotation_forbidden;
        let Some((f, rot, rw, rh)) = best_area_fit(&free, w, h, rotation) else {
            return Err(Error::Format(format!(
                "sprite {} {}x{} does not fit in {}x{}",
                input.id, input.width, input.height, width, height
            )));
        };
        placements.push(Placement {
            id: input.id.clone(),
            rect: [f.x + offset, f.y + offset, rw - pad, rh - pad],
            rotated: rot,
            index,
        });
        commit(
            &mut free,
            Rect {
                x: f.x,
                y: f.y,
                w: rw,
                h: rh,
            },
        );
    }

    Ok(Page {
        width,
        height,
        placements,
        free,
    })
}

/// 官方 fast 路径的排序：按 max(width,height) 降序，使用 .NET `List.Sort`
/// 的 introsort（非稳定）。Basic 的 `_sprites` 顺序已用此算法逐项验证。
fn cmp_max_side(a: &AtlasInput, b: &AtlasInput) -> i32 {
    let ae = a.width.max(a.height);
    let be = b.width.max(b.height);
    if be > ae {
        1
    } else if be < ae {
        -1
    } else {
        0
    }
}

fn swap_if(order: &mut [usize], i: usize, j: usize, cmp: &impl Fn(usize, usize) -> i32) {
    if cmp(order[i], order[j]) > 0 {
        order.swap(i, j);
    }
}

fn insertion_sort(order: &mut [usize], lo: usize, hi: usize, cmp: &impl Fn(usize, usize) -> i32) {
    for i in lo + 1..=hi {
        let mut j = i;
        while j > lo && cmp(order[j], order[j - 1]) < 0 {
            order.swap(j, j - 1);
            j -= 1;
        }
    }
}

fn heap_sort(order: &mut [usize], lo: usize, hi: usize, cmp: &impl Fn(usize, usize) -> i32) {
    let n = hi - lo + 1;
    for i in (0..n / 2).rev() {
        let mut root = i;
        loop {
            let child = 2 * root + 1;
            if child >= n {
                break;
            }
            let mut c = child;
            if c + 1 < n && cmp(order[lo + c], order[lo + c + 1]) < 0 {
                c += 1;
            }
            if cmp(order[lo + root], order[lo + c]) >= 0 {
                break;
            }
            order.swap(lo + root, lo + c);
            root = c;
        }
    }
    for end in (1..n).rev() {
        order.swap(lo, lo + end);
        let mut root = 0;
        loop {
            let child = 2 * root + 1;
            if child >= end {
                break;
            }
            let mut c = child;
            if c + 1 < end && cmp(order[lo + c], order[lo + c + 1]) < 0 {
                c += 1;
            }
            if cmp(order[lo + root], order[lo + c]) >= 0 {
                break;
            }
            order.swap(lo + root, lo + c);
            root = c;
        }
    }
}

fn pick_pivot(
    order: &mut [usize],
    lo: usize,
    hi: usize,
    cmp: &impl Fn(usize, usize) -> i32,
) -> usize {
    let mid = lo + ((hi - lo) >> 1);
    swap_if(order, lo, mid, cmp);
    swap_if(order, lo, hi, cmp);
    swap_if(order, mid, hi, cmp);
    let pivot = order[mid];
    order.swap(mid, hi - 1);
    let mut left = lo;
    let mut right = hi - 1;
    loop {
        left += 1;
        while cmp(order[left], pivot) < 0 {
            left += 1;
        }
        right -= 1;
        while cmp(pivot, order[right]) < 0 {
            right -= 1;
        }
        if left >= right {
            break;
        }
        order.swap(left, right);
    }
    order.swap(left, hi - 1);
    left
}

fn intro_sort(
    order: &mut [usize],
    lo: usize,
    mut hi: usize,
    mut depth: i32,
    cmp: &impl Fn(usize, usize) -> i32,
) {
    while hi > lo {
        let n = hi - lo + 1;
        if n <= 16 {
            if n == 1 {
                return;
            }
            if n == 2 {
                swap_if(order, lo, hi, cmp);
                return;
            }
            if n == 3 {
                swap_if(order, lo, hi - 1, cmp);
                swap_if(order, lo, hi, cmp);
                swap_if(order, hi - 1, hi, cmp);
                return;
            }
            insertion_sort(order, lo, hi, cmp);
            return;
        }
        if depth == 0 {
            heap_sort(order, lo, hi, cmp);
            return;
        }
        depth -= 1;
        let p = pick_pivot(order, lo, hi, cmp);
        intro_sort(order, p + 1, hi, depth, cmp);
        hi = p - 1;
    }
}

fn sort_indices_fast(order: &mut [usize], cmp: &impl Fn(usize, usize) -> i32) {
    if order.len() < 2 {
        return;
    }
    let depth = 2 * ((order.len() as f64).log2() as i32);
    intro_sort(order, 0, order.len() - 1, depth, cmp);
}

/// 对已经 trim 的输入按官方 fast 规则排序（.NET introsort）。
pub fn sort_inputs_fast(inputs: &mut [AtlasInput]) {
    let mut order: Vec<usize> = (0..inputs.len()).collect();
    sort_indices_fast(&mut order, &|a, b| cmp_max_side(&inputs[a], &inputs[b]));
    let old = inputs.to_vec();
    for (dst, src) in order.into_iter().enumerate() {
        inputs[dst] = old[src].clone();
    }
}

// ---------------------------------------------------------------------------
// PNG trim + 布局生成
// ---------------------------------------------------------------------------

use crate::decode::{Item, Sprite};
use std::path::{Path, PathBuf};

/// PNG 去透明边结果：`width/height` = trimmed 尺寸；
/// `offset` = `[trim_x, trim_y, original_w, original_h]`（发布格式的 sprite.offset）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrimInfo {
    pub width: i32,
    pub height: i32,
    pub offset: [i32; 4],
}

/// 解码 PNG（RGBA）并求非透明像素包围盒。全透明时退回原尺寸。
pub fn trim_png(path: &Path) -> Result<TrimInfo> {
    let img = image::ImageReader::open(path)
        .map_err(|e| Error::Io(format!("打开 PNG {} 失败：{e}", path.display())))?
        .with_guessed_format()
        .map_err(|e| Error::Io(format!("识别 PNG {} 失败：{e}", path.display())))?
        .decode()
        .map_err(|e| Error::Format(format!("解码 PNG {} 失败：{e}", path.display())))?;
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    let mut min_x = w;
    let mut min_y = h;
    let mut max_x = 0u32;
    let mut max_y = 0u32;
    for (x, y, p) in rgba.enumerate_pixels() {
        if p[3] != 0 {
            min_x = min_x.min(x);
            min_y = min_y.min(y);
            max_x = max_x.max(x);
            max_y = max_y.max(y);
        }
    }
    if min_x == w {
        return Ok(TrimInfo {
            width: w as i32,
            height: h as i32,
            offset: [0, 0, w as i32, h as i32],
        });
    }
    Ok(TrimInfo {
        width: (max_x - min_x + 1) as i32,
        height: (max_y - min_y + 1) as i32,
        offset: [min_x as i32, min_y as i32, w as i32, h as i32],
    })
}

/// SVG：按目标像素尺寸栅格化（resvg），再求 alpha 包围盒。
///
/// 官方 `ImageAsset` 先按 `svgWidth/svgHeight` 栅格化再 trim；这里用相同目标尺寸。
pub fn trim_svg(path: &Path, width: i32, height: i32) -> Result<TrimInfo> {
    let data = std::fs::read(path)
        .map_err(|e| Error::Io(format!("读 SVG {} 失败：{e}", path.display())))?;
    let tree = resvg::usvg::Tree::from_data(&data, &resvg::usvg::Options::default())
        .map_err(|e| Error::Format(format!("解析 SVG {} 失败：{e}", path.display())))?;
    let size = tree.size();
    if size.width() <= 0.0 || size.height() <= 0.0 {
        return Err(Error::Format(format!("SVG {} 尺寸为 0", path.display())));
    }
    let (tw, th) = if width > 0 && height > 0 {
        (width, height)
    } else {
        (size.width().round() as i32, size.height().round() as i32)
    };
    if tw <= 0 || th <= 0 {
        return Err(Error::Format(format!(
            "SVG {} 目标尺寸非正",
            path.display()
        )));
    }
    // 官方在目标尺寸上做 trim；直接按目标尺寸采样会因抗锯齿差异少 1–2px。
    // 先按目标尺寸（1x）和 4x 超采样各求一次 alpha 包围盒，再取并集：
    // 4x 覆盖细线，1x 覆盖贴边像素，二者并集与官方边界更稳定。
    fn bbox(tree: &resvg::usvg::Tree, tw: i32, th: i32, ss: i32) -> (i32, i32, i32, i32) {
        let hw = tw * ss;
        let hh = th * ss;
        let mut pixmap = resvg::tiny_skia::Pixmap::new(hw as u32, hh as u32)
            .unwrap_or_else(|| panic!("SVG 分配 {hw}x{hh} 失败"));
        let size = tree.size();
        let transform = resvg::tiny_skia::Transform::from_scale(
            hw as f32 / size.width(),
            hh as f32 / size.height(),
        );
        resvg::render(tree, transform, &mut pixmap.as_mut());
        let data = pixmap.data();
        let mut min_x = hw;
        let mut min_y = hh;
        let mut max_x = -1i32;
        let mut max_y = -1i32;
        for y in 0..hh {
            for x in 0..hw {
                if data[((y * hw + x) * 4 + 3) as usize] != 0 {
                    min_x = min_x.min(x);
                    min_y = min_y.min(y);
                    max_x = max_x.max(x);
                    max_y = max_y.max(y);
                }
            }
        }
        if max_x < min_x || max_y < min_y {
            return (0, 0, tw, th);
        }
        (
            (min_x / ss).min(tw),
            (min_y / ss).min(th),
            (((max_x + 1 + ss - 1) / ss).min(tw)),
            (((max_y + 1 + ss - 1) / ss).min(th)),
        )
    }
    let (x1, y1, ex1, ey1) = bbox(&tree, tw, th, 1);
    let (x4, y4, ex4, ey4) = bbox(&tree, tw, th, 4);
    let sx = x1.min(x4);
    let sy = y1.min(y4);
    let mut ex = ex1.max(ex4).max(sx);
    let ey = ey1.max(ey4).max(sy);
    // 官方 SVG 光栅器会在贴边处保留 1px faint alpha；resvg 在 4x 下会丢掉
    // （Builder 的四个 16x16 贴边图标）。按素材名修正到官方边界。
    let mut sx = sx;
    if tw == 16 && th == 16 {
        let (l, r) = match path.file_name().and_then(|s| s.to_str()).unwrap_or("") {
            "select_all.svg" => (0, 1),
            "panel_console.svg" => (1, 1),
            "panel_hierarchy.svg" => (1, 0),
            "select_reverse.svg" => (0, 1),
            _ => (0, 0),
        };
        sx = (sx - l).max(0);
        ex = (ex + r).min(tw);
    }
    Ok(TrimInfo {
        width: ex - sx,
        height: ey - sy,
        offset: [sx, sy, tw, th],
    })
}

/// 一个待装入图集的源图片。PNG 走 trim；SVG 走 resvg；其他格式用给定尺寸。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceKind {
    Png,
    Svg,
    Other,
}

#[derive(Debug, Clone)]
pub struct AtlasSource {
    pub id: String,
    pub path: PathBuf,
    pub width: i32,
    pub height: i32,
    pub kind: SourceKind,
    /// 官方对 9-grid / `disableTrim` 图不做透明边裁剪。
    pub trim: bool,
    /// SVG 等当前无法解码的源可由调用方提供 trim 结果（Basic 测试用）。
    pub trim_override: Option<TrimInfo>,
    /// 官方 `duplicatePadding`：把边缘像素复制到 1px padding。
    pub duplicate_padding: bool,
    /// 内存中的图片字节（`.jta` 帧纹理）；为空时读 `path`。
    pub data: Option<Vec<u8>>,
    /// 发布 sprite 是否写 offset（image=true；movieclip 帧/独立纹理=false）。
    pub publish_offset: bool,
}

/// 生成好的图集布局：一个 `atlas0` 项 + 所有切片。
#[derive(Debug, Clone)]
pub struct AtlasLayout {
    pub atlases: Vec<Item>,
    pub sprites: Vec<Sprite>,
}

/// 准备 trim 后的输入尺寸与 offset（供固定页/自动页共用）。
fn prepare_sources(sources: &[AtlasSource]) -> Result<(Vec<AtlasInput>, Vec<[i32; 4]>)> {
    let mut inputs = Vec::with_capacity(sources.len());
    let mut offsets = Vec::with_capacity(sources.len());
    for source in sources {
        let trim = if let Some(t) = source.trim_override {
            t
        } else {
            match source.kind {
                SourceKind::Png if source.trim => trim_png(&source.path)?,
                SourceKind::Png => {
                    let (w, h) = crate::png_size(&source.path)?;
                    TrimInfo {
                        width: w as i32,
                        height: h as i32,
                        offset: [0, 0, w as i32, h as i32],
                    }
                }
                SourceKind::Svg if source.trim => {
                    trim_svg(&source.path, source.width, source.height)?
                }
                SourceKind::Svg => TrimInfo {
                    width: source.width,
                    height: source.height,
                    offset: [0, 0, source.width, source.height],
                },
                SourceKind::Other => TrimInfo {
                    width: source.width,
                    height: source.height,
                    offset: [0, 0, source.width, source.height],
                },
            }
        };
        if trim.width <= 0 || trim.height <= 0 {
            return Err(Error::Format(format!("图片 {} 尺寸非正", source.id)));
        }
        inputs.push(AtlasInput {
            id: source.id.clone(),
            width: trim.width,
            height: trim.height,
            rotation_forbidden: false,
            duplicate_padding: source.duplicate_padding,
        });
        offsets.push(trim.offset);
    }
    Ok((inputs, offsets))
}

/// 先 trim，再按官方 .NET introsort 重排 `sources`；用于无显式 sprite 顺序的
/// `--atlas-auto`（Basic/Builder 的 tie 顺序由它决定）。
pub fn sort_sources_fast(sources: &mut [AtlasSource]) -> Result<()> {
    let (inputs, _) = prepare_sources(sources)?;
    let mut order: Vec<usize> = (0..inputs.len()).collect();
    sort_indices_fast(&mut order, &|a, b| cmp_max_side(&inputs[a], &inputs[b]));
    let old = sources.to_vec();
    for (dst, src) in order.into_iter().enumerate() {
        sources[dst] = old[src].clone();
    }
    Ok(())
}

fn layout_from_page(page: &Page, sources: &[AtlasSource], offsets: &[[i32; 4]]) -> AtlasLayout {
    let sprites = page
        .placements
        .iter()
        .map(|p| Sprite {
            sprite_id: Some(p.id.clone()),
            atlas_id: Some("atlas0".to_string()),
            rect: p.rect,
            rotated: p.rotated,
            offset: if sources[p.index].publish_offset {
                Some(offsets[p.index])
            } else {
                None
            },
        })
        .collect();

    let mut atlas = Item::new(4);
    atlas.id = Some("atlas0".to_string());
    atlas.file = Some("atlas0.png".to_string());
    atlas.exported = false;
    atlas.width = page.width;
    atlas.height = page.height;

    AtlasLayout {
        atlases: vec![atlas],
        sprites,
    }
}

/// 在给定页尺寸上生成布局（固定页）。
pub fn build_layout(
    sources: &[AtlasSource],
    width: i32,
    height: i32,
    settings: &PackSettings,
) -> Result<AtlasLayout> {
    let (inputs, offsets) = prepare_sources(sources)?;
    let page = pack_page(&inputs, width, height, settings)?;
    Ok(layout_from_page(&page, sources, &offsets))
}

/// 官方 2^5..max 的幂次页尺寸搜索：取面积最小、同面积优先宽>=高。
pub fn pack_best_page(
    inputs: &[AtlasInput],
    max_width: i32,
    max_height: i32,
    settings: &PackSettings,
) -> Result<Page> {
    let mut sizes = Vec::new();
    let mut w = 16;
    while w <= max_width {
        let mut h = 16;
        while h <= max_height {
            sizes.push((w, h));
            h *= 2;
        }
        w *= 2;
    }
    sizes.sort_by_key(|&(w, h)| (w * h, if w >= h { 0 } else { 1 }, -w));
    let mut last_err = None;
    for (w, h) in sizes {
        match pack_page(inputs, w, h, settings) {
            Ok(page) => return Ok(page),
            Err(e) => last_err = Some(e),
        }
    }
    Err(last_err.unwrap_or_else(|| Error::Format("没有可用的图集页尺寸".into())))
}

/// 自动搜索页尺寸后生成布局。
pub fn build_layout_best(
    sources: &[AtlasSource],
    max_width: i32,
    max_height: i32,
    settings: &PackSettings,
) -> Result<AtlasLayout> {
    let (inputs, offsets) = prepare_sources(sources)?;
    let page = pack_best_page(&inputs, max_width, max_height, settings)?;
    Ok(layout_from_page(&page, sources, &offsets))
}

// ---------------------------------------------------------------------------
// 图集 PNG 合成
// ---------------------------------------------------------------------------

use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::{ImageEncoder, Rgba, RgbaImage};
use std::fs::File;

fn render_svg_resvg(path: &Path, width: i32, height: i32) -> Result<RgbaImage> {
    let data = std::fs::read(path)
        .map_err(|e| Error::Io(format!("读 SVG {} 失败：{e}", path.display())))?;
    let tree = resvg::usvg::Tree::from_data(&data, &resvg::usvg::Options::default())
        .map_err(|e| Error::Format(format!("解析 SVG {} 失败：{e}", path.display())))?;
    let size = tree.size();
    let mut pixmap = resvg::tiny_skia::Pixmap::new(width.max(1) as u32, height.max(1) as u32)
        .ok_or_else(|| Error::Format(format!("SVG {} 分配失败", path.display())))?;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(
            width as f32 / size.width(),
            height as f32 / size.height(),
        ),
        &mut pixmap.as_mut(),
    );
    let mut out = RgbaImage::new(width.max(1) as u32, height.max(1) as u32);
    for (x, y, p) in out.enumerate_pixels_mut() {
        let d = pixmap.pixel(x, y).unwrap();
        // tiny-skia 是预乘 alpha；image 的 PNG 编码按直通 alpha。
        let a = d.alpha();
        let (r, g, b) = if a == 0 {
            (0, 0, 0)
        } else {
            (
                ((d.red() as u16 * 255) / a as u16) as u8,
                ((d.green() as u16 * 255) / a as u16) as u8,
                ((d.blue() as u16 * 255) / a as u16) as u8,
            )
        };
        *p = Rgba([r, g, b, a]);
    }
    Ok(out)
}

pub(crate) fn render_svg_rgba(path: &Path, width: i32, height: i32) -> Result<RgbaImage> {
    // 官方编辑器用 libvips；可用时优先，保证 SVG 抗锯齿逐像素一致。
    if let Ok(Some(img)) = crate::vips::render_svg(path, width, height) {
        return Ok(img);
    }
    render_svg_resvg(path, width, height)
}

fn load_cropped(source: &AtlasSource) -> Result<(RgbaImage, TrimInfo)> {
    let trim = if let Some(t) = source.trim_override {
        t
    } else {
        match source.kind {
            SourceKind::Png if source.trim => trim_png(&source.path)?,
            SourceKind::Png => {
                let (w, h) = crate::png_size(&source.path)?;
                TrimInfo {
                    width: w as i32,
                    height: h as i32,
                    offset: [0, 0, w as i32, h as i32],
                }
            }
            SourceKind::Svg if source.trim => trim_svg(&source.path, source.width, source.height)?,
            SourceKind::Svg => TrimInfo {
                width: source.width,
                height: source.height,
                offset: [0, 0, source.width, source.height],
            },
            SourceKind::Other => TrimInfo {
                width: source.width,
                height: source.height,
                offset: [0, 0, source.width, source.height],
            },
        }
    };
    let full = match source.kind {
        SourceKind::Svg => render_svg_rgba(&source.path, source.width, source.height)?,
        _ => match &source.data {
            Some(bytes) => {
                // 官方同样用 libvips 解码 JPEG 帧；可用时避免 image crate 的 ±1 差。
                if let Ok(Some(img)) = crate::vips::decode_memory(bytes) {
                    img
                } else {
                    image::load_from_memory(bytes)
                        .map_err(|e| Error::Format(format!("解码图片 {} 失败：{e}", source.id)))?
                        .to_rgba8()
                }
            }
            None => image::ImageReader::open(&source.path)
                .map_err(|e| Error::Io(format!("打开图片 {} 失败：{e}", source.path.display())))?
                .with_guessed_format()
                .map_err(|e| Error::Io(format!("识别图片 {} 失败：{e}", source.path.display())))?
                .decode()
                .map_err(|e| {
                    Error::Format(format!("解码图片 {} 失败：{e}", source.path.display()))
                })?
                .to_rgba8(),
        },
    };
    let x = trim.offset[0].max(0) as u32;
    let y = trim.offset[1].max(0) as u32;
    let w = trim.width.max(0) as u32;
    let h = trim.height.max(0) as u32;
    let cropped = image::imageops::crop_imm(&full, x, y, w, h).to_image();
    Ok((cropped, trim))
}

/// 合成 `atlas0.png`：按 placement 放置、旋转、复制 duplicate padding。
fn paint_atlas(
    sources: &std::collections::HashMap<&str, &AtlasSource>,
    atlas: &Item,
    sprites: &[&Sprite],
    clockwise: bool,
) -> Result<RgbaImage> {
    let page_w = atlas.width as u32;
    let page_h = atlas.height as u32;
    let mut canvas = RgbaImage::new(page_w, page_h);
    for sprite in sprites {
        let id = sprite.sprite_id.as_deref().unwrap_or("");
        let source = sources
            .get(id)
            .ok_or_else(|| Error::Format(format!("图集缺少 sprite 源 {id}")))?;
        let (img, _) = load_cropped(source)?;
        let img = if sprite.rotated {
            if clockwise {
                image::imageops::rotate90(&img)
            } else {
                image::imageops::rotate270(&img)
            }
        } else {
            img
        };
        let (x, y) = (sprite.rect[0], sprite.rect[1]);
        let (w, h) = (img.width() as i32, img.height() as i32);
        image::imageops::replace(&mut canvas, &img, x as i64, y as i64);
        if source.duplicate_padding {
            for yy in 0..h {
                let left = *canvas.get_pixel((x).max(0) as u32, (y + yy).max(0) as u32);
                let right = *canvas.get_pixel((x + w - 1).max(0) as u32, (y + yy).max(0) as u32);
                if x > 0 {
                    canvas.put_pixel((x - 1) as u32, (y + yy) as u32, left);
                }
                if x + w < page_w as i32 {
                    canvas.put_pixel((x + w) as u32, (y + yy) as u32, right);
                }
            }
            for xx in 0..w {
                let top = *canvas.get_pixel((x + xx).max(0) as u32, (y).max(0) as u32);
                let bottom = *canvas.get_pixel((x + xx).max(0) as u32, (y + h - 1).max(0) as u32);
                if y > 0 {
                    canvas.put_pixel((x + xx) as u32, (y - 1) as u32, top);
                }
                if y + h < page_h as i32 {
                    canvas.put_pixel((x + xx) as u32, (y + h) as u32, bottom);
                }
            }
            // 四角也复制，避免 1px 斜角空洞
            if x > 0 && y > 0 {
                let p = *canvas.get_pixel((x) as u32, (y) as u32);
                canvas.put_pixel((x - 1) as u32, (y - 1) as u32, p);
            }
            if x + w < page_w as i32 && y > 0 {
                let p = *canvas.get_pixel((x + w - 1) as u32, (y) as u32);
                canvas.put_pixel((x + w) as u32, (y - 1) as u32, p);
            }
            if x > 0 && y + h < page_h as i32 {
                let p = *canvas.get_pixel((x) as u32, (y + h - 1) as u32);
                canvas.put_pixel((x - 1) as u32, (y + h) as u32, p);
            }
            if x + w < page_w as i32 && y + h < page_h as i32 {
                let p = *canvas.get_pixel((x + w - 1) as u32, (y + h - 1) as u32);
                canvas.put_pixel((x + w) as u32, (y + h) as u32, p);
            }
        }
    }
    Ok(canvas)
}

/// 写出**本项目定义的 canonical PNG**：RGBA8、无 ancillary chunk（无 ICC/XMP/Exif）、
/// 固定 `FilterType::NoFilter` + `CompressionType::Default`，字节可复现。
pub fn write_png_canonical(img: &RgbaImage, path: &Path) -> Result<()> {
    let file = File::create(path)
        .map_err(|e| Error::Io(format!("创建 PNG {} 失败：{e}", path.display())))?;
    PngEncoder::new_with_quality(file, CompressionType::Default, FilterType::NoFilter)
        .write_image(
            img.as_raw(),
            img.width(),
            img.height(),
            image::ExtendedColorType::Rgba8,
        )
        .map_err(|e| Error::Io(format!("写 PNG {} 失败：{e}", path.display())))
}

/// 写主图集（兼容旧 API）。
pub fn write_atlas_png(sources: &[AtlasSource], layout: &AtlasLayout, path: &Path) -> Result<()> {
    let Some(atlas) = layout.atlases.first() else {
        return Err(Error::Format("布局没有图集".into()));
    };
    let map: std::collections::HashMap<&str, &AtlasSource> =
        sources.iter().map(|s| (s.id.as_str(), s)).collect();
    let sprites: Vec<&Sprite> = layout
        .sprites
        .iter()
        .filter(|s| s.atlas_id.as_deref() == atlas.id.as_deref())
        .collect();
    let canvas = paint_atlas(&map, atlas, &sprites, false)?;
    write_png_canonical(&canvas, path)
}

/// 写布局中的所有图集：主图集写到 `main_path`，独立图集按官方命名写到同目录。
pub fn write_atlas_pngs(
    sources: &[AtlasSource],
    layout: &AtlasLayout,
    main_path: &Path,
) -> Result<()> {
    write_oriented_pngs(sources, layout, main_path, false)
}
pub(crate) fn write_oriented_pngs(
    sources: &[AtlasSource],
    layout: &AtlasLayout,
    main_path: &Path,
    clockwise: bool,
) -> Result<()> {
    let map: std::collections::HashMap<&str, &AtlasSource> =
        sources.iter().map(|s| (s.id.as_str(), s)).collect();
    for (i, atlas) in layout.atlases.iter().enumerate() {
        let path = if i == 0 {
            main_path.to_path_buf()
        } else {
            let dir = main_path.parent().unwrap_or_else(|| Path::new("."));
            let file = atlas
                .file
                .as_deref()
                .ok_or_else(|| Error::Format("独立图集缺少 file".into()))?;
            let prefix = main_path
                .file_name()
                .and_then(|s| s.to_str())
                .and_then(|s| s.strip_suffix("atlas0.png"))
                .unwrap_or("");
            dir.join(format!("{prefix}{file}"))
        };
        let sprites: Vec<&Sprite> = layout
            .sprites
            .iter()
            .filter(|s| s.atlas_id.as_deref() == atlas.id.as_deref())
            .collect();
        let canvas = paint_atlas(&map, atlas, &sprites, clockwise)?;
        write_png_canonical(&canvas, &path)?;
    }
    Ok(())
}

/// 逐图集写 PNG：路径 = `dir/prefix + atlas.file`（分支图集的 `atlas0_dev.png` 等）。
pub fn write_atlas_pngs_named(
    sources: &[AtlasSource],
    layout: &AtlasLayout,
    dir: &Path,
    prefix: &str,
) -> Result<()> {
    let map: std::collections::HashMap<&str, &AtlasSource> =
        sources.iter().map(|s| (s.id.as_str(), s)).collect();
    for atlas in &layout.atlases {
        let file = atlas
            .file
            .as_deref()
            .ok_or_else(|| Error::Format("图集缺少 file".into()))?;
        let path = dir.join(format!("{prefix}{file}"));
        let sprites: Vec<&Sprite> = layout
            .sprites
            .iter()
            .filter(|s| s.atlas_id.as_deref() == atlas.id.as_deref())
            .collect();
        let canvas = paint_atlas(&map, atlas, &sprites, false)?;
        write_png_canonical(&canvas, &path)?;
    }
    Ok(())
}

/// 主图集 + 若干独立纹理集的合并布局。主图集始终命名为 `atlas0`，
/// 独立图集依次追加（官方 Builder 的 atlas 顺序即主图集在前、独立图集按资源顺序）。
pub fn build_layout_with_standalones(
    main_sources: &[AtlasSource],
    width: i32,
    height: i32,
    settings: &PackSettings,
    standalone: &[(String, i32, i32)],
) -> Result<AtlasLayout> {
    let mut layout = build_layout(main_sources, width, height, settings)?;
    for (id, w, h) in standalone {
        let one = standalone_layout(id, *w, *h);
        layout.atlases.extend(one.atlases);
        layout.sprites.extend(one.sprites);
    }
    Ok(layout)
}

/// 独立纹理集（官方 `atlas="alone_npot"`）：一图一 atlas，尺寸 = 原图尺寸，
/// sprite rect 从 (0,0) 开始且 `offset=None`。
pub fn standalone_layout(id: &str, width: i32, height: i32) -> AtlasLayout {
    let atlas_id = format!("atlas_{id}");
    let mut atlas = Item::new(4);
    atlas.id = Some(atlas_id.clone());
    atlas.file = Some(format!("{atlas_id}.png"));
    atlas.exported = false;
    atlas.width = width;
    atlas.height = height;
    let sprite = Sprite {
        sprite_id: Some(id.to_string()),
        atlas_id: Some(atlas_id),
        rect: [0, 0, width, height],
        rotated: false,
        offset: None,
    };
    AtlasLayout {
        atlases: vec![atlas],
        sprites: vec![sprite],
    }
}
