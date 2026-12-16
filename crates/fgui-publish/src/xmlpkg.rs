//! 工程 XML → 发布包模型（容器层）。
//!
//! 只负责"容器"：头部 id/name、依赖、资源项的 id/名称/路径/尺寸/缩放方式/
//! 导出位/扩展类型/高清变体、图集项、图集切片，以及官方那套排序规则。
//!
//! **不负责**构造二进制（component 的 `rawData`）与图集装箱——这两块是发布
//! 写入剩余的两大缺口，见 `docs/publish-write.md`。为了让"容器是否来自 XML"
//! 可独立验证，本模块支持从一份已发布文件里借用图集布局（[`Layout`]）和构造
//! 数据（[`Constructs`]）。
//!
//! 规则来源（逐条对着官方发布器核对过）：
//!
//! * 排序：`exported` 升序（未导出在前）→ 类型名字符串升序
//!   （`component` < `font` < `image` < `misc` < `movieclip` < `sound`）→ id 升序。
//! * 名称：去掉扩展名（`ComboBoxItem.xml` → `ComboBoxItem`，
//!   `button_light.png` → `button_light`）。
//! * 图集项永远追加在资源项之后：`id=atlas0`、name/path 为空、`file=atlas0.png`、
//!   `exported=false`、尺寸=图集尺寸。
//! * 依赖来自 `ui://<8 位包 id><资源 id>` 形式的跨包引用，按发现顺序去重。
//! * 未被任何组件引用、也没标 `exported`、又不是某个已发布图片高清变体的图片
//!   不进入发布（Basic 的 `a9.png` / `cursor_default.png` 就是这样被剔除的）。

use crate::branch::{BranchContext, BranchItem, BranchMode};
use crate::decode::{Dependency, Item, Package, Scale, Sprite};
use crate::{type_name, Error};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

/// 从一份已发布文件借用的图集布局：图集项（尺寸）与切片矩形都由官方装箱
/// 算法决定，本模块暂不实现装箱，做对照实验时直接借。
pub struct Layout {
    pub atlases: Vec<Item>,
    pub sprites: Vec<Sprite>,
}

impl Layout {
    pub fn from_package(pkg: &Package) -> Self {
        Layout {
            atlases: pkg.atlases().cloned().collect(),
            sprites: pkg.sprites.clone(),
        }
    }
}

/// 构造数据（`component`/`movieclip`/`font` 的 rawData）+ 字符串表。
/// 只用于对照实验：证明"除了构造块，容器完全来自 XML"。
pub struct Constructs {
    by_id: std::collections::HashMap<String, Vec<u8>>,
    pub s_indices: Vec<u16>,
    pub strings: Vec<String>,
    pub block_offsets: Vec<u32>,
}

impl Constructs {
    pub fn from_package(pkg: &Package) -> Self {
        let by_id = pkg
            .items
            .iter()
            .filter_map(|i| i.id.clone().map(|id| (id, i.raw_data.clone())))
            .collect();
        Constructs {
            by_id,
            s_indices: pkg.s_indices.clone(),
            strings: pkg.strings.clone(),
            block_offsets: pkg.block_offsets.clone(),
        }
    }
}

/// 构建选项。
pub struct Options<'a> {
    /// 工程根目录（含 `assets/` `settings/`）
    pub project: &'a Path,
    /// 包目录名，如 `Basic`（对应 `assets/Basic`）
    pub package: &'a str,
    /// 借用图集布局
    pub layout: Option<&'a Layout>,
    /// 自动生成图集的固定页尺寸（`None` 表示不生成）
    pub atlas_page: Option<(i32, i32)>,
    /// 自动生成图集时的 sprite 输入顺序（官方 `_sprites` 顺序；`None` 用资源顺序）
    pub atlas_order: Option<&'a [String]>,
    /// 自动生成图集时写出 `atlas0.png` 的路径
    pub atlas_png: Option<&'a Path>,
    /// 自动生成图集（页尺寸自动搜索；order 可由调用方提供）
    pub atlas_auto: bool,
    /// 从 XML 生成 component rawData / 字符串表（不再借基线）
    pub generate_raw: bool,
    /// 借用构造数据
    pub constructs: Option<&'a Constructs>,
    /// 强制排除的资源 id（对齐历史发布快照用）
    pub exclude: &'a HashSet<String>,
    /// 包级分支列表；XML 里没有分支定义，调用方显式给出时才写入
    pub branches: Option<&'a [String]>,
}

/// 官方 `EDITOR_TYPE_STRING`：排序用的类型名字符串。
fn sort_key_of(t: u8) -> &'static str {
    match t {
        0 => "image",
        1 => "movieclip",
        2 => "sound",
        3 => "component",
        5 => "font",
        7 => "misc",
        9 => "spine",
        10 => "dragonbones",
        _ => "unknown",
    }
}

fn type_id_of(kind: &str) -> Option<u8> {
    Some(match kind {
        "image" => 0,
        "movieclip" => 1,
        "sound" => 2,
        "component" => 3,
        "atlas" => 4,
        "font" => 5,
        "swf" => 6,
        "misc" => 7,
        "spine" => 9,
        "dragonbones" => 10,
        _ => return None,
    })
}

/// 去掉扩展名（官方发布的名字不带扩展名）。
fn stem(name: &str) -> &str {
    match name.rfind('.') {
        Some(i) if i > 0 => &name[..i],
        _ => name,
    }
}

fn ext_of(name: &str) -> &str {
    match name.rfind('.') {
        Some(i) if i > 0 => &name[i + 1..],
        _ => "",
    }
}

fn read_text(path: &Path) -> Result<String, Error> {
    std::fs::read_to_string(path).map_err(|e| Error::Io(format!("读 {} 失败：{e}", path.display())))
}

/// 资源实体文件绝对路径：`<project>/assets/<pkg>/<path>/<name>`。
fn res_path(pkg_dir: &Path, r: &fgui_model::ResourceInfo) -> PathBuf {
    pkg_dir.join(r.path.trim_start_matches('/')).join(&r.name)
}

/// 收集一个包里所有 XML 的文本（含 package.xml）。
fn walk_xml(dir: &Path) -> Result<Vec<String>, Error> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let rd = std::fs::read_dir(&d)
            .map_err(|e| Error::Io(format!("读目录 {} 失败：{e}", d.display())))?;
        for ent in rd.flatten() {
            let p = ent.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().and_then(|s| s.to_str()) == Some("xml") {
                if let Ok(t) = read_text(&p) {
                    out.push(t);
                }
            }
        }
    }
    Ok(out)
}

/// 用分支资源的内容/尺寸覆盖一个已建好的资源项（id/name/path/exported 保持主干）。
fn apply_branch_content(it: &mut Item, b: &BranchItem) -> Result<(), Error> {
    let file = &b.file;
    if !file.is_file() {
        return Err(Error::Io(format!("分支资源文件不存在：{}", file.display())));
    }
    match it.type_id {
        0 => {
            let (w, h) = image_size(file, &b.name, b.width, b.height)?;
            it.width = w;
            it.height = h;
            it.scale = match b.scale.as_deref() {
                Some("9grid") => Scale::Grid {
                    rect: b.scale9.unwrap_or([0; 4]),
                    tile: b.grid_tile.unwrap_or(0),
                },
                Some("tile") => Scale::Tile,
                _ => Scale::None,
            };
            it.smoothing = true;
        }
        1 => {
            let (w, h) = movieclip_size(file)?;
            it.width = w;
            it.height = h;
            it.smoothing = b.smoothing;
        }
        3 => {
            let (w, h, ext) = component_meta(file)?;
            it.width = w;
            it.height = h;
            it.extension = ext;
        }
        5 => {
            it.raw_data = crate::font::encode_file(file)?;
            it.width = b.width.unwrap_or(0);
            it.height = b.height.unwrap_or(0);
        }
        _ => {
            it.width = b.width.unwrap_or(0);
            it.height = b.height.unwrap_or(0);
        }
    }
    Ok(())
}

/// 独立分支资源项（separate 模式）。`branch_field` 决定是否写 `branch`。
fn branch_item(b: &BranchItem, branch_field: bool) -> Result<Item, Error> {
    let tid = type_id_of(&b.kind)
        .ok_or_else(|| Error::Unsupported(format!("分支资源类型 {}", b.kind)))?;
    let mut it = Item::new(tid);
    it.id = Some(b.id.clone());
    it.name = Some(stem(&b.name).to_string());
    it.path = Some(b.path.clone());
    it.exported = b.exported;
    if matches!(tid, 2 | 7) {
        let ext = ext_of(&b.name);
        it.file = Some(if ext.is_empty() {
            b.id.clone()
        } else {
            format!("{}.{}", b.id, ext)
        });
    } else if matches!(tid, 9 | 10) {
        it.file = Some(b.name.clone());
    }
    if branch_field {
        it.branch = Some(b.branch.clone());
    }
    apply_branch_content(&mut it, b)?;
    Ok(it)
}

/// 单段 XML 文本里的本包资源引用（`ui://<pkg><id>` 的 id，以及 `src`/`fileName`
/// 的值与文件名）。只用于分支发布集合判断，不追求与主扫描完全同构。
fn collect_ref_ids(text: &str, pkg_id: &str, out: &mut HashSet<String>) {
    let mut rest = text;
    while let Some(i) = rest.find("ui://") {
        let after = &rest[i + 5..];
        if after.len() >= 8 {
            let (pid, tail) = after.split_at(8);
            let id: String = tail
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric())
                .collect();
            if pid == pkg_id && !id.is_empty() {
                out.insert(id);
            }
        }
        rest = after;
    }
    for cap in ["src=\"", "fileName=\""] {
        let mut rest = text;
        while let Some(i) = rest.find(cap) {
            let after = &rest[i + cap.len()..];
            if let Some(j) = after.find('"') {
                let v = &after[..j];
                out.insert(v.to_string());
                if let Some(base) = v.rsplit('/').next() {
                    out.insert(base.to_string());
                    out.insert(stem(base).to_string());
                }
            }
            rest = after;
        }
    }
}

/// 图片尺寸：PNG 读 IHDR；SVG/JPG 用 package.xml 记录的 width/height。
fn image_size(
    path: &Path,
    name: &str,
    w: Option<i32>,
    h: Option<i32>,
) -> Result<(i32, i32), Error> {
    match ext_of(name).to_ascii_lowercase().as_str() {
        "png" => {
            let (pw, ph) = crate::png_size(path)?;
            Ok((pw as i32, ph as i32))
        }
        "svg" | "jpg" | "jpeg" => match (w, h) {
            (Some(w), Some(h)) => Ok((w, h)),
            _ => Err(Error::Unsupported(format!(
                "{} 没有固有像素尺寸，package.xml 也没记录 width/height",
                path.display()
            ))),
        },
        other => Err(Error::Unsupported(format!(
            "图片格式 .{other}（{}）",
            path.display()
        ))),
    }
}

#[derive(Default)]
struct PackageAttrs {
    grid_tiles: HashMap<String, i32>,
    unsmoothed: HashSet<String>,
    movie_atlas: HashMap<String, String>,
}

fn package_attrs(pkg_dir: &Path) -> Result<PackageAttrs, Error> {
    let text = read_text(&pkg_dir.join("package.xml"))?;
    let doc = fgui_xml::parse(&text).map_err(|e| Error::Format(format!("package.xml：{e}")))?;
    let mut out = PackageAttrs::default();
    for res in doc.root.elems().flat_map(|e| e.elems()) {
        let Some(id) = res.attr("id") else { continue };
        if let Some(v) = res.attr("gridTile").and_then(|v| v.trim().parse().ok()) {
            out.grid_tiles.insert(id.into(), v);
        }
        if res.name == "movieclip" {
            if res.attr("smoothing") == Some("false") {
                out.unsmoothed.insert(id.into());
            }
            if let Some(name) = res.attr("atlas") {
                out.movie_atlas.insert(id.into(), name.into());
            }
        }
    }
    Ok(out)
}

/// 大端最小读取器（解析 .jta 用）。
struct Be<'a> {
    d: &'a [u8],
    p: usize,
}

impl<'a> Be<'a> {
    fn new(d: &'a [u8]) -> Self {
        Be { d, p: 0 }
    }
    fn take(&mut self, n: usize) -> Result<&'a [u8], Error> {
        let end = self.p + n;
        let s = self
            .d
            .get(self.p..end)
            .ok_or_else(|| Error::Format(".jta 截断".into()))?;
        self.p = end;
        Ok(s)
    }
    fn u8(&mut self) -> Result<u8, Error> {
        Ok(self.take(1)?[0])
    }
    fn i8(&mut self) -> Result<i8, Error> {
        Ok(self.u8()? as i8)
    }
    fn u16(&mut self) -> Result<u16, Error> {
        let b = self.take(2)?;
        Ok(u16::from_be_bytes([b[0], b[1]]))
    }
    fn i16(&mut self) -> Result<i16, Error> {
        Ok(self.u16()? as i16)
    }
    fn i32(&mut self) -> Result<i32, Error> {
        let b = self.take(4)?;
        Ok(i32::from_be_bytes([b[0], b[1], b[2], b[3]]))
    }
}

/// movieclip 的 `.jta`：边界尺寸（官方 item 的 width/height 就是它）。
///
/// 布局见 OpenFairyGUI `parseJta`：`u16 markLen + "yytou" + i32 version + i8 fps
/// + skip3 + (v>=102: skip4 + u16 w + u16 h) + u8 speed + u8 repeatDelay
/// + i8 swing + i16 frameCount + frames[i16 delay, x, y, w, h, texIdx]
/// + i16 texCount + tex[i32 len + bytes] + (v101: skip4 + u16 w + u16 h)`。
fn movieclip_size(path: &Path) -> Result<(i32, i32), Error> {
    let data =
        std::fs::read(path).map_err(|e| Error::Io(format!("读 {} 失败：{e}", path.display())))?;
    let mut c = Be::new(&data);
    let mark_len = c.u16()? as usize;
    let mark = c.take(mark_len)?;
    if mark != b"yytou" {
        return Err(Error::Format(format!(
            "{} 不是 .jta（mark 不符）",
            path.display()
        )));
    }
    let version = c.i32()?;
    if !(100..=102).contains(&version) {
        return Err(Error::Unsupported(format!(".jta version {version}")));
    }
    let _fps = c.i8()?;
    c.take(3)?;
    let mut w = 0i32;
    let mut h = 0i32;
    if version >= 102 {
        c.take(4)?;
        w = c.u16()? as i32;
        h = c.u16()? as i32;
    }
    let _speed = c.u8()?;
    let _repeat_delay = c.u8()?;
    let _swing = c.i8()?;
    let frame_count = c.i16()?.max(0);
    let mut min_x = i32::MAX;
    let mut min_y = i32::MAX;
    let mut max_x = 0i32;
    let mut max_y = 0i32;
    for _ in 0..frame_count {
        let _delay = c.i16()?;
        let x = c.i16()? as i32;
        let y = c.i16()? as i32;
        let fw = c.i16()? as i32;
        let fh = c.i16()? as i32;
        let _tex = c.i16()?;
        if fw > 0 && fh > 0 {
            min_x = min_x.min(x);
            min_y = min_y.min(y);
            max_x = max_x.max(x + fw);
            max_y = max_y.max(y + fh);
        }
    }
    let tex_count = c.i16()?.max(0);
    for _ in 0..tex_count {
        let n = c.i32()?.max(0) as usize;
        c.take(n)?;
    }
    match version {
        101 => {
            c.take(4)?;
            w = c.u16()? as i32;
            h = c.u16()? as i32;
        }
        100 if min_x != i32::MAX => {
            w = max_x - min_x.min(0);
            h = max_y - min_y.min(0);
        }
        _ => {}
    }
    Ok((w, h))
}

/// 组件尺寸与扩展类型：读组件 XML 根元素的 `size` / `extention`。
pub(crate) fn component_meta(path: &Path) -> Result<(i32, i32, u8), Error> {
    let text = read_text(path)?;
    let doc =
        fgui_xml::parse(&text).map_err(|e| Error::Format(format!("{}：{e}", path.display())))?;
    let (w, h) = match doc.root.attr("size") {
        Some(s) => {
            let mut it = s.split(',');
            let w = it
                .next()
                .and_then(|v| v.trim().parse::<i32>().ok())
                .unwrap_or(0);
            let h = it
                .next()
                .and_then(|v| v.trim().parse::<i32>().ok())
                .unwrap_or(0);
            (w, h)
        }
        None => (0, 0),
    };
    let ext = match doc.root.attr("extention") {
        Some("Label") => 11,
        Some("Button") => 12,
        Some("ComboBox") => 13,
        Some("ProgressBar") => 14,
        Some("Slider") => 15,
        Some("ScrollBar") => 16,
        _ => 0,
    };
    Ok((w, h, ext))
}

/// 从工程 XML 构建发布包模型。
/// package.xml 的逐图片 `duplicatePadding`（字段在发布格式里没有）。
fn package_duplicate_padding(pkg_dir: &Path) -> Result<HashMap<String, bool>, Error> {
    let text = read_text(&pkg_dir.join("package.xml"))?;
    let doc = fgui_xml::parse(&text).map_err(|e| Error::Format(format!("package.xml：{e}")))?;
    let mut out = HashMap::new();
    for res in doc.root.elems().flat_map(|e| e.elems()) {
        if let Some(id) = res.attr("id") {
            out.insert(id.to_string(), res.attr("duplicatePadding") == Some("true"));
        }
    }
    Ok(out)
}

/// 解析 `.jta` 内嵌纹理，返回 `spriteId -> (JPEG/PNG 字节, w, h)`。
///
/// spriteId 与 `movieclip_data` 一致：`<mcId>_<texture 首次出现的帧下标>`。
type JtaTexture = (Vec<u8>, i32, i32);

fn jta_textures(path: &Path, mc_id: &str) -> Result<HashMap<String, JtaTexture>, Error> {
    let data =
        std::fs::read(path).map_err(|e| Error::Io(format!("读 {} 失败：{e}", path.display())))?;
    let mut c = Be::new(&data);
    let mark_len = c.u16()? as usize;
    if c.take(mark_len)? != b"yytou" {
        return Err(Error::Format(format!("{} 不是 .jta", path.display())));
    }
    let version = c.i32()?;
    if !(100..=102).contains(&version) {
        return Err(Error::Format(format!(".jta version {version}")));
    }
    c.i8()?; // fps
    c.take(3)?;
    if version >= 102 {
        c.take(4)?;
        c.u16()?;
        c.u16()?;
    }
    c.u8()?; // speed
    c.u8()?; // repeat
    c.i8()?; // swing
    let frame_count = c.i16()?;
    if frame_count < 0 {
        return Err(Error::Format("负 frameCount".into()));
    }
    let mut tex_of_frame = Vec::with_capacity(frame_count as usize);
    for _ in 0..frame_count {
        c.i16()?; // delay
        c.i16()?; // x
        c.i16()?; // y
        c.i16()?; // w
        c.i16()?; // h
        tex_of_frame.push(c.i16()?);
    }
    let tex_count = c.i16()?;
    if tex_count < 0 {
        return Err(Error::Format("负 textureCount".into()));
    }
    let mut textures = Vec::with_capacity(tex_count as usize);
    for _ in 0..tex_count {
        let len = c.i32()?;
        if len < 0 {
            return Err(Error::Format("负 texture len".into()));
        }
        textures.push(c.take(len as usize)?.to_vec());
    }
    let mut first_by_tex: HashMap<i16, usize> = HashMap::new();
    for (i, tex) in tex_of_frame.iter().enumerate() {
        if *tex >= 0 && !first_by_tex.contains_key(tex) {
            first_by_tex.insert(*tex, i);
        }
    }
    let mut out = HashMap::new();
    for (tex, first) in first_by_tex {
        let bytes = textures
            .get(tex as usize)
            .ok_or_else(|| Error::Format(format!("texture {tex} 越界")))?
            .clone();
        let img = image::load_from_memory(&bytes).map_err(|e| {
            Error::Format(format!("解码 {} texture {tex} 失败：{e}", path.display()))
        })?;
        let (w, h) = (img.width(), img.height());
        out.insert(format!("{mc_id}_{first}"), (bytes, w as i32, h as i32));
    }
    Ok(out)
}

/// package.xml 中 image 的原始顺序（Builder 的 exported standalone 按此排）。
fn package_xml_order(pkg_dir: &Path) -> Result<HashMap<String, usize>, Error> {
    let xml = std::fs::read_to_string(pkg_dir.join("package.xml"))
        .map_err(|e| Error::Io(format!("读 package.xml 失败：{e}")))?;
    let doc =
        fgui_xml::parse(&xml).map_err(|e| Error::Format(format!("解析 package.xml 失败：{e}")))?;
    let mut out = HashMap::new();
    for (i, e) in doc.root.elems().flat_map(|e| e.elems()).enumerate() {
        if e.name == "image" {
            if let Some(id) = e.attr("id") {
                out.insert(id.to_string(), i);
            }
        }
    }
    Ok(out)
}

/// 读取 `atlas="alone_npot"` 的独立纹理集图片 id。
fn package_standalone(pkg_dir: &Path) -> Result<HashSet<String>, Error> {
    let xml = std::fs::read_to_string(pkg_dir.join("package.xml"))
        .map_err(|e| Error::Io(format!("读 package.xml 失败：{e}")))?;
    let doc =
        fgui_xml::parse(&xml).map_err(|e| Error::Format(format!("解析 package.xml 失败：{e}")))?;
    let mut out = HashSet::new();
    for e in doc.root.elems().flat_map(|e| e.elems()) {
        if e.name == "image" && e.attr("atlas") == Some("alone_npot") {
            if let Some(id) = e.attr("id") {
                out.insert(id.to_string());
            }
        }
    }
    Ok(out)
}

/// separate 模式：分支图集 id/文件改成 `atlas{分支序号+1}{页:02}` / `atlas{页}_{分支}.png`。
fn rename_branch_atlas(layout: &mut Layout, branch: &str, ordinal: usize) {
    let mut id_map: HashMap<String, String> = HashMap::new();
    for (page, atlas) in layout.atlases.iter_mut().enumerate() {
        // 官方命名：atlas{页+1}{分支序号:02}。单分支 dev → atlas100；
        // 两分支 dev/prod → atlas100/atlas101（不是 atlas200）。
        let new_id = format!("atlas{}{:02}", page + 1, ordinal);
        if let Some(old) = atlas.id.clone() {
            id_map.insert(old, new_id.clone());
        }
        atlas.id = Some(new_id);
        atlas.file = Some(format!("atlas{}_{}.png", page, branch));
    }
    for sp in &mut layout.sprites {
        if let Some(old) = sp.atlas_id.clone() {
            if let Some(new) = id_map.get(&old) {
                sp.atlas_id = Some(new.clone());
            }
        }
    }
}

/// separate 模式：分支图集 PNG 与主干同目录，文件名取 `atlas{N}_{分支}.png`。
fn write_branch_atlas_pngs(
    sources: &[crate::atlas::AtlasSource],
    layout: &Layout,
    main_png: &Path,
) -> Result<(), Error> {
    let dir = main_png.parent().unwrap_or_else(|| Path::new("."));
    let prefix = main_png
        .file_name()
        .and_then(|s| s.to_str())
        .and_then(|s| s.strip_suffix("atlas0.png"))
        .unwrap_or("");
    crate::atlas::write_atlas_pngs_named(sources, &atlas_layout(layout), dir, prefix)
}

fn atlas_layout(layout: &Layout) -> crate::atlas::AtlasLayout {
    crate::atlas::AtlasLayout {
        atlases: layout.atlases.clone(),
        sprites: layout.sprites.clone(),
    }
}

/// 从 `items`（已按官方资源顺序排序）生成一页图集的布局。
/// 返回布局与图集源（供调用方写出 PNG；`file_overrides` 让分支资源用分支实体文件）。
#[allow(clippy::too_many_arguments)]
fn generated_layout(
    pkg_dir: &Path,
    pkg: &fgui_model::Package,
    items: &[Item],
    page: Option<(i32, i32)>,
    order: Option<&[String]>,
    file_overrides: &HashMap<String, PathBuf>,
    duplicate_overrides: Option<&HashMap<String, bool>>,
    movie_atlas: &HashMap<String, String>,
) -> Result<(Layout, Vec<crate::atlas::AtlasSource>), Error> {
    let by_id: HashMap<&str, &fgui_model::ResourceInfo> = pkg
        .info
        .resources
        .iter()
        .map(|r| (r.id.as_str(), r))
        .collect();
    let duplicate = package_duplicate_padding(pkg_dir)?;
    let standalone = package_standalone(pkg_dir)?;
    // 先把 movieclip 帧纹理抽出来；顺序由 `order` 决定，未给 order 时按帧下标。
    let mut movie_frames: HashMap<String, JtaTexture> = HashMap::new();
    let mut movie_order: HashMap<String, Vec<String>> = HashMap::new();
    let mut frame_groups = HashMap::new();
    for it in items.iter().filter(|it| it.type_id == 1) {
        let Some(id) = it.id.as_deref() else { continue };
        let jta = match file_overrides.get(id) {
            Some(p) => p.clone(),
            None => {
                let r = by_id
                    .get(id)
                    .ok_or_else(|| Error::Format(format!("找不到 movieclip 资源 {id}")))?;
                res_path(pkg_dir, r)
            }
        };
        let mut frames: Vec<(String, JtaTexture)> = jta_textures(&jta, id)?.into_iter().collect();
        frames.sort_by_key(|(sid, _)| {
            sid.rsplit('_')
                .next()
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(usize::MAX)
        });
        let mut names = Vec::with_capacity(frames.len());
        for (sid, tex) in frames {
            if let Some(group) = movie_atlas.get(id).filter(|g| !g.is_empty()) {
                frame_groups.insert(sid.clone(), group.as_str());
            }
            movie_frames.insert(sid.clone(), tex);
            names.push(sid);
        }
        movie_order.insert(id.to_string(), names);
    }
    let ids: Vec<String> = match order {
        Some(ids) => ids.to_vec(),
        None => {
            let mut out = Vec::new();
            for it in items {
                let Some(id) = it.id.as_deref() else { continue };
                match it.type_id {
                    0 if !standalone.contains(id) => out.push(id.to_string()),
                    1 => out.extend(movie_order.get(id).cloned().unwrap_or_default()),
                    _ => {}
                }
            }
            out
        }
    };
    let mut sources = Vec::with_capacity(ids.len());
    let mut standalone_specs = Vec::new();
    let mut independent = Vec::new();
    let mut named = BTreeMap::<&str, Vec<crate::atlas::AtlasSource>>::new();
    for id in &ids {
        if standalone.contains(id) {
            let it = items
                .iter()
                .find(|it| it.id.as_deref() == Some(id.as_str()))
                .ok_or_else(|| Error::Format(format!("独立纹理集 {id} 不在发布集合")))?;
            standalone_specs.push((id.clone(), it.width, it.height));
            continue;
        }
        if let Some((bytes, w, h)) = movie_frames.remove(id) {
            let source = crate::atlas::AtlasSource {
                id: id.clone(),
                path: PathBuf::new(),
                width: w,
                height: h,
                kind: crate::atlas::SourceKind::Other,
                trim: false,
                trim_override: None,
                duplicate_padding: false,
                data: Some(bytes),
                publish_offset: false,
            };
            match frame_groups.get(id).copied() {
                Some("alone_npot") => independent.push(source),
                Some(group) => named.entry(group).or_default().push(source),
                None => sources.push(source),
            }
            continue;
        }
        let it = items
            .iter()
            .find(|it| it.id.as_deref() == Some(id.as_str()))
            .ok_or_else(|| Error::Format(format!("图集顺序里的资源 {id} 不在发布集合")))?;
        if it.type_id != 0 {
            return Err(Error::Format(format!("图集顺序里的 {id} 不是 image")));
        }
        let (path, name) = match file_overrides.get(id) {
            Some(p) => (
                p.clone(),
                p.file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_string(),
            ),
            None => {
                let r = by_id
                    .get(id.as_str())
                    .ok_or_else(|| Error::Format(format!("找不到图片资源 {id}")))?;
                (res_path(pkg_dir, r), r.name.clone())
            }
        };
        let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
        let kind = match ext.as_str() {
            "png" => crate::atlas::SourceKind::Png,
            "svg" => crate::atlas::SourceKind::Svg,
            _ => crate::atlas::SourceKind::Other,
        };
        let trim = !matches!(it.scale, Scale::Grid { .. }) && !matches!(it.scale, Scale::Tile);
        sources.push(crate::atlas::AtlasSource {
            id: id.clone(),
            path,
            width: it.width,
            height: it.height,
            kind,
            trim,
            trim_override: None,
            duplicate_padding: duplicate_overrides
                .and_then(|m| m.get(id).copied())
                .unwrap_or_else(|| duplicate.get(id).copied().unwrap_or(false)),
            data: None,
            publish_offset: true,
        });
    }
    if order.is_none() {
        // 官方 fast 路径：按 trimmed 尺寸做 .NET introsort；standalone 图集
        // 不进入主排序，按 (path, name) 顺序追加（Builder 实测）。
        crate::atlas::sort_sources_fast(&mut sources)?;
        let xml_order = package_xml_order(pkg_dir)?;
        // 按 (path, 去 @2x 的基名) 分组，exported 组在前；exported 按 XML 顺序，
        // 其余按 base id；每组 base 后接高分辨率变体（Builder 实测）。
        let mut groups: Vec<(String, String, Vec<&Item>)> = Vec::new();
        for it in items {
            let Some(id) = it.id.as_deref() else { continue };
            if it.type_id != 0 || !standalone.contains(id) {
                continue;
            }
            let name = it.name.as_deref().unwrap_or("");
            let base = name.split('@').next().unwrap_or(name);
            let key = (it.path.clone().unwrap_or_default(), base.to_string());
            if let Some(g) = groups.iter_mut().find(|g| g.0 == key.0 && g.1 == key.1) {
                g.2.push(it);
            } else {
                groups.push((key.0, key.1, vec![it]));
            }
        }
        groups.sort_by(|a, b| {
            let ab =
                a.2.iter()
                    .find(|it| !it.name.as_deref().unwrap_or("").contains('@'));
            let bb =
                b.2.iter()
                    .find(|it| !it.name.as_deref().unwrap_or("").contains('@'));
            let (ae, ai) = ab
                .map(|it| (it.exported, it.id.clone().unwrap_or_default()))
                .unwrap_or((false, String::new()));
            let (be, bi) = bb
                .map(|it| (it.exported, it.id.clone().unwrap_or_default()))
                .unwrap_or((false, String::new()));
            match (ae, be) {
                (true, false) => std::cmp::Ordering::Less,
                (false, true) => std::cmp::Ordering::Greater,
                (true, true) => xml_order
                    .get(&ai)
                    .copied()
                    .unwrap_or(usize::MAX)
                    .cmp(&xml_order.get(&bi).copied().unwrap_or(usize::MAX)),
                (false, false) => ai.cmp(&bi),
            }
        });
        for (_, _, mut group) in groups {
            group.sort_by(|a, b| {
                let an = a.name.as_deref().unwrap_or("");
                let bn = b.name.as_deref().unwrap_or("");
                let abase = !an.contains('@');
                let bbase = !bn.contains('@');
                if abase != bbase {
                    bbase.cmp(&abase)
                } else {
                    an.cmp(bn)
                }
            });
            for it in group {
                if let Some(id) = it.id.as_deref() {
                    standalone_specs.push((id.to_string(), it.width, it.height));
                }
            }
        }
    }
    // `order` 缺省时用官方 fast 排序；显式 order 视为已排好。
    let mut layout = match page {
        Some((w, h)) => crate::atlas::build_layout_with_standalones(
            &sources,
            w,
            h,
            &crate::atlas::PackSettings::default(),
            &standalone_specs,
        )?,
        None => {
            let mut layout = crate::atlas::build_layout_best(
                &sources,
                2048,
                2048,
                &crate::atlas::PackSettings::default(),
            )?;
            for (id, w, h) in &standalone_specs {
                let one = crate::atlas::standalone_layout(id, *w, *h);
                layout.atlases.extend(one.atlases);
                layout.sprites.extend(one.sprites);
            }
            layout
        }
    };
    // `layout` 里 standalone 图集不参与主 pack；补上它们的源用于逐图集写 PNG。
    let mut png_sources = sources;
    for source in independent {
        if !source
            .id
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '_' | '-'))
        {
            return Err(Error::Format("动画纹理 id 不可用作文件名".into()));
        }
        let one = crate::atlas::standalone_layout(&source.id, source.width, source.height);
        layout.atlases.extend(one.atlases);
        layout.sprites.extend(one.sprites);
        png_sources.push(source);
    }
    // 组名仅用于分组；文件名用稳定序号，避免将工程输入直接拼进输出路径。
    for (index, mut group) in named.into_values().enumerate() {
        if order.is_none() {
            crate::atlas::sort_sources_fast(&mut group)?;
        }
        let settings = crate::atlas::PackSettings::default();
        let mut packed = match page {
            Some((w, h)) => crate::atlas::build_layout(&group, w, h, &settings)?,
            None => crate::atlas::build_layout_best(&group, 2048, 2048, &settings)?,
        };
        let id = format!("atlasGroup{index}");
        for atlas in &mut packed.atlases {
            atlas.id = Some(id.clone());
            atlas.file = Some(format!("{id}.png"));
        }
        for sprite in &mut packed.sprites {
            sprite.atlas_id = Some(id.clone());
        }
        layout.atlases.extend(packed.atlases);
        layout.sprites.extend(packed.sprites);
        png_sources.extend(group);
    }
    for (id, _, _) in &standalone_specs {
        let it = items
            .iter()
            .find(|it| it.id.as_deref() == Some(id.as_str()))
            .ok_or_else(|| Error::Format(format!("独立纹理集 {id} 不在发布集合")))?;
        let r = by_id
            .get(id.as_str())
            .ok_or_else(|| Error::Format(format!("找不到图片资源 {id}")))?;
        let (path, name) = match file_overrides.get(id) {
            Some(p) => (
                p.clone(),
                p.file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_string(),
            ),
            None => (res_path(pkg_dir, r), r.name.clone()),
        };
        let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
        let kind = match ext.as_str() {
            "png" => crate::atlas::SourceKind::Png,
            "svg" => crate::atlas::SourceKind::Svg,
            _ => crate::atlas::SourceKind::Other,
        };
        png_sources.push(crate::atlas::AtlasSource {
            id: id.clone(),
            path,
            width: it.width,
            height: it.height,
            kind,
            trim: false,
            trim_override: None,
            duplicate_padding: false,
            data: None,
            publish_offset: false,
        });
    }
    Ok((
        Layout {
            atlases: layout.atlases,
            sprites: layout.sprites,
        },
        png_sources,
    ))
}

/// `.jta` → MovieClip rawData 数据（interval/repeat/帧，字符串 spriteId）。
fn movieclip_data(path: &Path, mc_id: &str) -> Result<crate::rawdata::MovieClipFrameData, Error> {
    let data =
        std::fs::read(path).map_err(|e| Error::Io(format!("读 {} 失败：{e}", path.display())))?;
    let mut c = Be::new(&data);
    let mark_len = c.u16()? as usize;
    if c.take(mark_len)? != b"yytou" {
        return Err(Error::Format(format!("{} 不是 .jta", path.display())));
    }
    let version = c.i32()?;
    if !(100..=102).contains(&version) {
        return Err(Error::Format(format!(".jta version {version}")));
    }
    let mut fps = c.i8()? as i32;
    if fps < 0 {
        return Err(Error::Format("负 fps".into()));
    }
    if fps == 0 {
        fps = 24;
    }
    c.take(3)?;
    if version >= 102 {
        c.take(4)?;
        c.u16()?;
        c.u16()?;
    }
    let speed = c.u8()?;
    let repeat = c.u8()?;
    let swing = c.i8()? == 1;
    let frame_count = c.i16()?;
    if frame_count < 0 {
        return Err(Error::Format("负 frameCount".into()));
    }
    let mut raw = Vec::new();
    for _ in 0..frame_count {
        let delay = c.i16()?;
        let x = c.i16()? as i32;
        let y = c.i16()? as i32;
        let w = c.i16()? as i32;
        let h = c.i16()? as i32;
        let tex = c.i16()?;
        if delay < 0 || w < 0 || h < 0 {
            return Err(Error::Format("帧字段为负".into()));
        }
        raw.push((delay, x, y, w, h, tex));
    }
    let tex_count = c.i16()?;
    if tex_count < 0 {
        return Err(Error::Format("负 textureCount".into()));
    }
    for _ in 0..tex_count {
        let len = c.i32()?;
        if len < 0 {
            return Err(Error::Format("负 texture len".into()));
        }
        c.take(len as usize)?;
    }
    let mut first_by_tex: HashMap<i16, usize> = HashMap::new();
    for (i, frame) in raw.iter().enumerate() {
        if frame.5 >= 0 && !first_by_tex.contains_key(&frame.5) {
            first_by_tex.insert(frame.5, i);
        }
    }
    let ms = 1000.0 / fps as f64;
    let interval = (ms * speed.max(1) as f64).trunc() as i32;
    let repeat_delay = (ms * repeat as f64).trunc() as i32;
    let mut frames = Vec::with_capacity(raw.len());
    for (delay, x, y, w, h, tex) in raw {
        let sprite_id = if tex < 0 {
            String::new()
        } else {
            let first = first_by_tex
                .get(&tex)
                .ok_or_else(|| Error::Format(format!("texture {tex} 未被引用")))?;
            format!("{mc_id}_{first}")
        };
        frames.push(crate::rawdata::MovieClipFrame {
            x,
            y,
            width: w,
            height: h,
            add_delay: (ms * delay as f64).trunc() as i32,
            sprite_id,
        });
    }
    Ok(crate::rawdata::MovieClipFrameData {
        interval,
        swing,
        repeat_delay,
        frames,
    })
}

/// 取 movieclip 的逐帧 PNG + 帧间隔（毫秒）；无纹理的帧用空 PNG 跳过。
pub fn movieclip_frames_png(path: &Path, mc_id: &str) -> Result<Vec<(u32, Vec<u8>)>, Error> {
    let data = movieclip_data(path, mc_id)?;
    let textures = jta_textures(path, mc_id)?;
    let mut decoded: HashMap<String, Vec<u8>> = HashMap::new();
    let mut frames = Vec::new();
    for frame in data.frames {
        if frame.sprite_id.is_empty() {
            continue;
        }
        let png = if let Some(png) = decoded.get(&frame.sprite_id) {
            png.clone()
        } else {
            let Some((bytes, _, _)) = textures.get(&frame.sprite_id) else {
                continue;
            };
            let image = image::load_from_memory(bytes)
                .map_err(|e| Error::Format(format!("movieclip 纹理解码失败：{e}")))?;
            let mut out = std::io::Cursor::new(Vec::new());
            image
                .write_to(&mut out, image::ImageFormat::Png)
                .map_err(|e| Error::Format(format!("movieclip PNG 编码失败：{e}")))?;
            let png = out.into_inner();
            decoded.insert(frame.sprite_id.clone(), png.clone());
            png
        };
        frames.push((frame.add_delay.max(0) as u32, png));
    }
    Ok(frames)
}

/// 取 movieclip 第一帧的 PNG（设计态预览用；找不到纹理时返回 None）。
pub fn movieclip_first_frame_png(path: &Path, mc_id: &str) -> Result<Option<Vec<u8>>, Error> {
    Ok(movieclip_frames_png(path, mc_id)?
        .into_iter()
        .next()
        .map(|(_, png)| png))
}

/// 从 XML 生成 component rawData 与包字符串表 / s_indices。
///
/// 顺序与官方写入器一致：包 id/name → deps/branches → items（含 rawData）→
/// sprites（排序后的 sprite_id）→ atlas items。rawData 内部用同一张 WriteBuffer。
fn generate_raw_data(
    pkg_dir: &Path,
    pkg: &fgui_model::Package,
    items: &mut [Item],
    sprites: &[Sprite],
    deps: &[Dependency],
    branches: &[Option<String>],
    file_overrides: &HashMap<String, PathBuf>,
) -> Result<(Vec<String>, Vec<u16>), Error> {
    let mut buf = crate::rawdata::WriteBuffer::new();
    buf.strict_order = true;
    let mut s_indices = Vec::new();
    for dep in deps {
        s_indices.push(buf.write_s_idx(dep.id.as_deref()));
        s_indices.push(buf.write_s_idx(dep.name.as_deref()));
    }
    for branch in branches {
        s_indices.push(buf.write_s_idx(branch.as_deref()));
    }
    let image_ids = items
        .iter()
        .filter(|it| it.type_id == 0)
        .filter_map(|it| it.id.clone())
        .collect::<std::collections::HashSet<_>>();
    for it in items.iter_mut().filter(|it| it.type_id != 4) {
        let id = it.id.clone().unwrap_or_default();
        let name = it.name.clone().unwrap_or_default();
        let path = it.path.clone().unwrap_or_default();
        let idx_id = buf.write_s_idx(Some(&id));
        let idx_name = buf.write_s_idx(Some(&name));
        let idx_path = buf.write_s_idx(Some(&path));
        let idx_file = buf.write_s_idx(it.file.as_deref());
        // 编码器实际写入顺序：id/name/path/file → rawData 内部字符串 → branch → branches → high_res。
        // s_indices 必须同序，否则带分支字段时字符串下标会错位。
        s_indices.extend([idx_id, idx_name, idx_path, idx_file]);
        match it.type_id {
            3 => {
                let xml_path = match file_overrides.get(&id) {
                    Some(p) => p.clone(),
                    None => pkg_dir
                        .join(path.trim_start_matches('/'))
                        .join(format!("{name}.xml")),
                };
                let xml = read_text(&xml_path)?;
                let def = crate::xmlcomponent::parse_component(&xml, 7)
                    .map_err(|e| Error::Format(format!("{name}: {e}")))?;
                it.raw_data = crate::rawdata::encode_component(&def, &mut buf);
            }
            5 => {
                let file = match file_overrides.get(&id) {
                    Some(file) => file.clone(),
                    None => {
                        let res = pkg
                            .resource_by_id(&id)
                            .ok_or_else(|| Error::Format(format!("找不到字体 {id}")))?;
                        res_path(pkg_dir, res)
                    }
                };
                let text = read_text(&file)?;
                crate::font::bind_images(&mut it.raw_data, &text, &image_ids, &mut buf)?;
            }
            1 => {
                let jta =
                    match file_overrides.get(&id) {
                        Some(p) => p.clone(),
                        None => {
                            let r = pkg.info.resources.iter().find(|r| r.id == id).ok_or_else(
                                || Error::Format(format!("找不到 movieclip 资源 {id}")),
                            )?;
                            res_path(pkg_dir, r)
                        }
                    };
                let data = movieclip_data(&jta, &id)?;
                it.raw_data = crate::rawdata::encode_movieclip_frames(&data, &mut buf);
            }
            _ => {}
        }
        let idx_branch = buf.write_s_idx(it.branch.as_deref());
        let mut idx_branches = Vec::new();
        for b in &it.branches {
            idx_branches.push(buf.write_s_idx(b.as_deref()));
        }
        let mut idx_high = Vec::new();
        for h in &it.high_res {
            idx_high.push(buf.write_s_idx(h.as_deref()));
        }
        s_indices.push(idx_branch);
        s_indices.extend(idx_branches);
        s_indices.extend(idx_high);
    }
    // 表顺序：resources（含 movieclip rawData 的 frame id）→ atlas items
    // （每个 atlas 的 id/file 连写）→ sprites（sprite_id / atlas_id）。
    // s_indices 顺序：items（非 atlas + atlas）→ sprites。
    let mut atlas_map: std::collections::HashMap<String, u16> = std::collections::HashMap::new();
    let mut atlas_indices = Vec::new();
    for it in items.iter().filter(|it| it.type_id == 4) {
        let idx_id = buf.write_s_idx(it.id.as_deref());
        if let Some(id) = &it.id {
            atlas_map.insert(id.clone(), idx_id);
        }
        let idx_name = buf.write_s_idx(it.name.as_deref());
        let idx_path = buf.write_s_idx(it.path.as_deref());
        let idx_file = buf.write_s_idx(it.file.as_deref());
        let idx_branch = buf.write_s_idx(it.branch.as_deref());
        let mut idx_branches = Vec::new();
        for b in &it.branches {
            idx_branches.push(buf.write_s_idx(b.as_deref()));
        }
        let mut idx_high = Vec::new();
        for h in &it.high_res {
            idx_high.push(buf.write_s_idx(h.as_deref()));
        }
        atlas_indices.extend([idx_id, idx_name, idx_path, idx_file, idx_branch]);
        atlas_indices.extend(idx_branches);
        atlas_indices.extend(idx_high);
    }

    let mut sprite_ids: Vec<Option<String>> = sprites.iter().map(|s| s.sprite_id.clone()).collect();
    sprite_ids.sort();
    let mut sprite_map: std::collections::HashMap<String, u16> = std::collections::HashMap::new();
    for id in &sprite_ids {
        let idx = buf.write_s_idx(id.as_deref());
        if let Some(s) = id {
            sprite_map.insert(s.clone(), idx);
        }
        if let Some(sp) = sprites.iter().find(|sp| sp.sprite_id == *id) {
            buf.write_s_idx(sp.atlas_id.as_deref());
        }
    }
    let mut sprite_indices = Vec::new();
    for sp in sprites {
        let sp_idx = match &sp.sprite_id {
            Some(s) => *sprite_map.get(s).unwrap_or(&65534),
            None => 65534,
        };
        let at_idx = match &sp.atlas_id {
            Some(a) => *atlas_map.get(a).unwrap_or(&65534),
            None => 65534,
        };
        sprite_indices.push(sp_idx);
        sprite_indices.push(at_idx);
    }
    s_indices.extend(atlas_indices);
    s_indices.extend(sprite_indices);
    Ok((buf.strings().to_vec(), s_indices))
}

pub fn build(opts: &Options<'_>) -> Result<Package, Error> {
    build_impl(opts, None, false)
}

/// 带分支上下文的构建入口（见 [`crate::branch::BranchMode`]）。
pub fn build_branch(opts: &Options<'_>, ctx: &BranchContext<'_>) -> Result<Package, Error> {
    build_impl(opts, Some(ctx), false)
}

pub(crate) fn build_impl(
    opts: &Options<'_>,
    branch_ctx: Option<&BranchContext<'_>>,
    clockwise: bool,
) -> Result<Package, Error> {
    let proj = fgui_model::Project::open(opts.project)
        .map_err(|e| Error::Format(format!("打开工程 {} 失败：{e}", opts.project.display())))?;

    let idx = proj
        .packages
        .iter()
        .position(|p| {
            let dir = PathBuf::from(&p.info.dir);
            let base = dir.file_name().and_then(|s| s.to_str()).unwrap_or("");
            base == opts.package
                || p.info.dir == opts.package
                || p.info.dir.ends_with(&format!("/{}", opts.package))
        })
        .ok_or_else(|| Error::Format(format!("工程里找不到包 {}", opts.package)))?;
    let pkg_id = proj.packages[idx].info.id.clone();
    let pkg_name = proj.packages[idx].info.dir.clone();
    // `PackageInfo::dir` 只是目录名，实体文件在 `<project>/assets/<dir>/...`
    let pkg_dir = opts.project.join("assets").join(&pkg_name);
    let pkg_id_to_name: std::collections::HashMap<String, String> = proj
        .packages
        .iter()
        .map(|p| (p.info.id.clone(), p.info.dir.clone()))
        .collect();
    let pkg = proj.packages.into_iter().nth(idx).expect("index checked");

    // 分支上下文：merged 必须给活跃分支；两种模式都需要从 XML 生成。
    let branch_ctx = match branch_ctx {
        None => None,
        Some(ctx) => {
            if !opts.generate_raw {
                return Err(Error::Unsupported(
                    "branch 发布需要 from-scratch（借基线字符串表无法引入分支）".into(),
                ));
            }
            if ctx.mode == BranchMode::Merged {
                let active = ctx.active.ok_or_else(|| {
                    Error::Format("merged 分支发布需要指定活跃分支（--branch）".into())
                })?;
                if !ctx.plan.branches.iter().any(|b| b == active) {
                    return Err(Error::Format(format!(
                        "工程里没有分支 {active}（已发现：{:?}）",
                        ctx.plan.branches
                    )));
                }
            }
            Some(ctx)
        }
    };

    // 1. 扫描所有 XML：src / fileName / ui:// 引用，以及跨包依赖。
    let texts = walk_xml(&pkg_dir)?;
    // 分支 XML 里的引用：merged 用来保证被分支覆盖/引用的主干资源进入发布集合，
    // separate 用来决定分支资源是否被引用。
    let mut branch_referenced: HashSet<String> = HashSet::new();
    if let Some(ctx) = branch_ctx {
        for branch in &ctx.plan.branches {
            let dir = opts
                .project
                .join(format!("assets_{branch}"))
                .join(&pkg_name);
            if !dir.is_dir() {
                continue;
            }
            for text in &walk_xml(&dir)? {
                collect_ref_ids(text, &pkg_id, &mut branch_referenced);
            }
        }
    }
    let mut referenced: HashSet<String> = HashSet::new();
    let mut dep_ids: Vec<String> = Vec::new();
    for text in &texts {
        for cap in ["src=\"", "fileName=\""] {
            let mut rest = text.as_str();
            while let Some(i) = rest.find(cap) {
                let after = &rest[i + cap.len()..];
                if let Some(j) = after.find('"') {
                    let v = &after[..j];
                    referenced.insert(v.to_string());
                    if let Some(base) = v.rsplit('/').next() {
                        referenced.insert(base.to_string());
                    }
                }
                rest = after;
            }
        }
        let mut rest = text.as_str();
        while let Some(i) = rest.find("ui://") {
            let after = &rest[i + 5..];
            if after.len() >= 8 {
                let (pid, tail) = after.split_at(8);
                // 资源 id 只含字母数字，URL 后面可能紧跟引号/空白
                let item: String = tail
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric())
                    .collect();
                if pid == pkg_id {
                    if !item.is_empty() {
                        referenced.insert(item);
                    }
                } else {
                    dep_ids.push(pid.to_string());
                }
            }
            rest = after;
        }
    }

    // 2. 依赖（顺序 = 首次出现）
    let mut deps: Vec<Dependency> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for id in dep_ids {
        if !seen.insert(id.clone()) {
            continue;
        }
        let name = pkg_id_to_name.get(&id).cloned().unwrap_or_default();
        deps.push(Dependency {
            id: Some(id),
            name: Some(name),
        });
    }

    // 3. 发布集合。
    //    实测（Basic 76/89 → 76/87；Builder 211/361 → 206/361）：
    //    **所有类型统一按"被引用 / exported"筛选**，再加已发布图片的高清变体。
    //    Basic 被剔除的只有 a9.png、cursor_default.png；Builder 被剔除的是 5 个
    //    没人引用的组件（EditingVerticesBar、LangSetting_item、MultiObjectSelectPanel、
    //    ControllerPanel_test、PopupMenuButton）。
    let mut keep: HashSet<String> = HashSet::new();
    for r in &pkg.info.resources {
        if opts.exclude.contains(&r.id) {
            continue;
        }
        if r.exported
            || referenced.contains(&r.name)
            || referenced.contains(stem(&r.name))
            || referenced.contains(&r.id)
        {
            keep.insert(r.id.clone());
        }
    }
    // Glyph images are dependencies even when not exported by name.
    for font in pkg
        .info
        .resources
        .iter()
        .filter(|r| r.kind == "font" && r.name.to_ascii_lowercase().ends_with(".fnt"))
    {
        if !keep.contains(&font.id) {
            continue;
        }
        for id in crate::font::image_ids(&read_text(&res_path(&pkg_dir, font))?)? {
            if !opts.exclude.contains(&id)
                && pkg.resource_by_id(&id).is_some_and(|r| r.kind == "image")
            {
                keep.insert(id);
            }
        }
    }
    // 3.1 高清变体：`@2x/@3x/@4x/@5x` 是独立资源（可能是同 path 下的 png，而基数是 svg），
    //     基资源进入发布集合时，其变体一并进入。
    let mut changed = true;
    while changed {
        changed = false;
        for r in &pkg.info.resources {
            if keep.contains(&r.id) {
                continue;
            }
            let s = stem(&r.name);
            let Some(at) = s.rfind('@') else { continue };
            if !matches!(&s[at + 1..], "2x" | "3x" | "4x" | "5x") {
                continue;
            }
            let base_stem = &s[..at];
            if pkg
                .info
                .resources
                .iter()
                .any(|x| x.path == r.path && stem(&x.name) == base_stem && keep.contains(&x.id))
            {
                keep.insert(r.id.clone());
                changed = true;
            }
        }
    }

    // 3.2 分支发布集合。merged：主干资源被分支覆盖或分支资源自身被引用/导出时纳入；
    //     separate：分支资源按其 exported/引用独立判定。
    let mut branch_publish: Vec<&BranchItem> = Vec::new();
    let mut merged_overrides: HashMap<String, &BranchItem> = HashMap::new();
    if let Some(ctx) = branch_ctx {
        let is_ref = |b: &BranchItem| {
            b.exported
                || branch_referenced.contains(&b.id)
                || branch_referenced.contains(&b.name)
                || branch_referenced.contains(stem(&b.name))
        };
        match ctx.mode {
            BranchMode::Merged => {
                let active = ctx.active.expect("validated");
                for b in ctx.plan.items.iter().filter(|b| b.branch == active) {
                    let included = is_ref(b);
                    if let Some(main) = &b.main_id {
                        if keep.contains(main) || included {
                            keep.insert(main.clone());
                            merged_overrides.insert(main.clone(), b);
                        }
                    } else if included {
                        branch_publish.push(b);
                    }
                }
            }
            BranchMode::Separate => {
                for b in &ctx.plan.items {
                    if is_ref(b) {
                        branch_publish.push(b);
                    }
                }
            }
        }
    }
    let mut branch_by_main: HashMap<String, Vec<String>> = HashMap::new();
    for b in &branch_publish {
        if let Some(main) = &b.main_id {
            branch_by_main
                .entry(main.clone())
                .or_default()
                .push(b.id.clone());
        }
    }

    // 4. 资源项
    let PackageAttrs {
        grid_tiles,
        unsmoothed,
        mut movie_atlas,
    } = package_attrs(&pkg_dir)?;
    for (id, b) in merged_overrides
        .iter()
        .map(|(id, b)| (id, *b))
        .chain(branch_publish.iter().map(|b| (&b.id, *b)))
    {
        if b.kind == "movieclip" {
            movie_atlas.insert(id.clone(), b.atlas.clone());
        }
    }
    let mut items: Vec<Item> = Vec::new();
    // 分支实体文件覆盖：merged 用主干 id 指向分支文件；separate 用分支 id。
    let mut file_overrides: HashMap<String, PathBuf> = HashMap::new();
    for r in &pkg.info.resources {
        if !keep.contains(&r.id) {
            continue;
        }
        let Some(tid) = type_id_of(&r.kind) else {
            return Err(Error::Unsupported(format!("资源类型 {}", r.kind)));
        };
        let mut it = Item::new(tid);
        it.id = Some(r.id.clone());
        it.name = Some(stem(&r.name).to_string());
        it.path = Some(r.path.clone());
        it.exported = r.exported;
        // sound/misc 的发布文件名是 `{id}.{ext}`（源名可重名）；spine/dragonbones 用源文件名；
        // image/component/movieclip/font 不写 file（font 把字形数据内嵌在 rawData）。
        if matches!(tid, 2 | 7) {
            let ext = ext_of(&r.name);
            it.file = Some(if ext.is_empty() {
                r.id.clone()
            } else {
                format!("{}.{}", r.id, ext)
            });
        } else if matches!(tid, 9 | 10) {
            it.file = Some(r.name.clone());
        }
        if let Some(b) = merged_overrides.get(&r.id) {
            apply_branch_content(&mut it, b)?;
            it.branches = vec![Some(b.id.clone())];
            file_overrides.insert(r.id.clone(), b.file.clone());
        } else {
            match tid {
                0 => {
                    let (w, h) = image_size(&res_path(&pkg_dir, r), &r.name, r.width, r.height)?;
                    it.width = w;
                    it.height = h;
                    it.scale = match r.scale.as_deref() {
                        Some("9grid") => Scale::Grid {
                            rect: r.scale9.unwrap_or([0; 4]),
                            tile: grid_tiles.get(&r.id).copied().unwrap_or(0),
                        },
                        Some("tile") => Scale::Tile,
                        _ => Scale::None,
                    };
                    it.smoothing = true;
                }
                1 => {
                    let (w, h) = movieclip_size(&res_path(&pkg_dir, r))?;
                    it.width = w;
                    it.height = h;
                    it.smoothing = !unsmoothed.contains(&r.id);
                }
                3 => {
                    let (w, h, ext) = component_meta(&res_path(&pkg_dir, r))?;
                    it.width = w;
                    it.height = h;
                    it.extension = ext;
                }
                5 => {
                    // 位图字体：官方把 .fnt 解析后内嵌成 rawData，不写 file。
                    it.raw_data = crate::font::encode_file(&res_path(&pkg_dir, r))?;
                    it.width = r.width.unwrap_or(0);
                    it.height = r.height.unwrap_or(0);
                }
                _ => {
                    it.width = r.width.unwrap_or(0);
                    it.height = r.height.unwrap_or(0);
                }
            }
            if let Some(branch_ids) = branch_by_main.get(&r.id) {
                it.branches = branch_ids.iter().cloned().map(Some).collect();
            }
        }
        items.push(it);
    }
    // merged 中主干不存在的分支资源：按分支 id 独立输出。
    for b in &branch_publish {
        if b.main_id.is_some() {
            continue;
        }
        let Some(tid) = type_id_of(&b.kind) else {
            return Err(Error::Unsupported(format!("分支资源类型 {}", b.kind)));
        };
        let mut it = Item::new(tid);
        it.id = Some(b.id.clone());
        it.name = Some(stem(&b.name).to_string());
        it.path = Some(b.path.clone());
        it.exported = b.exported;
        if matches!(tid, 2 | 7) {
            let ext = ext_of(&b.name);
            it.file = Some(if ext.is_empty() {
                b.id.clone()
            } else {
                format!("{}.{}", b.id, ext)
            });
        } else if matches!(tid, 9 | 10) {
            it.file = Some(b.name.clone());
        }
        apply_branch_content(&mut it, b)?;
        file_overrides.insert(b.id.clone(), b.file.clone());
        items.push(it);
    }

    // 5. 官方排序：exported 升序 → 类型名升序 → id 升序
    items.sort_by(|a, b| {
        a.exported
            .cmp(&b.exported)
            .then_with(|| sort_key_of(a.type_id).cmp(sort_key_of(b.type_id)))
            .then_with(|| {
                a.id.as_deref()
                    .unwrap_or("")
                    .cmp(b.id.as_deref().unwrap_or(""))
            })
    });

    // 6. 高清变体交叉引用（按 (path, 去扩展名) 匹配；官方只列实际存在的变体，空档跳过）
    let mut by_key: std::collections::HashMap<(String, String), String> =
        std::collections::HashMap::new();
    for r in &pkg.info.resources {
        by_key.insert((r.path.clone(), stem(&r.name).to_string()), r.id.clone());
    }
    for it in items.iter_mut() {
        let path = it.path.clone().unwrap_or_default();
        let name = it.name.clone().unwrap_or_default();
        if name.contains('@') {
            continue;
        }
        // 官方是**位置化**数组：[@2x, @3x, @4x, @5x] 缺档写 null，尾部空档截断
        let mut highs: Vec<Option<String>> = ["@2x", "@3x", "@4x", "@5x"]
            .iter()
            .map(|sfx| by_key.get(&(path.clone(), format!("{name}{sfx}"))).cloned())
            .collect();
        while highs.last().map(|x| x.is_none()).unwrap_or(false) {
            highs.pop();
        }
        it.high_res = highs;
    }

    // 6.1 separate：分支资源紧随对应主干项（无主干的追加在末尾），带 branch 字段。
    if let Some(ctx) = branch_ctx.filter(|c| c.mode == BranchMode::Separate) {
        let mut by_main: HashMap<String, Vec<Item>> = HashMap::new();
        let mut orphan: Vec<Item> = Vec::new();
        for b in &branch_publish {
            let it = branch_item(b, true)?;
            file_overrides.insert(b.id.clone(), b.file.clone());
            match &b.main_id {
                Some(main) => by_main.entry(main.clone()).or_default().push(it),
                None => orphan.push(it),
            }
        }
        let mut ordered: Vec<Item> = Vec::with_capacity(items.len() + branch_publish.len());
        for it in items.drain(..) {
            let id = it.id.clone().unwrap_or_default();
            ordered.push(it);
            if let Some(extra) = by_main.remove(&id) {
                ordered.extend(extra);
            }
        }
        for extra in by_main.into_values().flatten() {
            ordered.push(extra);
        }
        ordered.extend(orphan);
        items = ordered;
        let _ = ctx;
    }

    // 7. 图集项（追加在最后）
    let generated = if opts.layout.is_none()
        && (opts.atlas_auto || opts.atlas_page.is_some() || opts.atlas_order.is_some())
    {
        let separate = branch_ctx.map(|c| c.mode) == Some(BranchMode::Separate);
        if separate {
            let branch_ids: HashSet<String> = branch_publish.iter().map(|b| b.id.clone()).collect();
            let branch_of: HashMap<String, String> = branch_publish
                .iter()
                .map(|b| (b.id.clone(), b.branch.clone()))
                .collect();
            let main_items: Vec<Item> = items
                .iter()
                .filter(|it| {
                    !it.id
                        .as_deref()
                        .map(|id| branch_ids.contains(id))
                        .unwrap_or(false)
                })
                .cloned()
                .collect();
            let (main_layout, main_sources) = generated_layout(
                &pkg_dir,
                &pkg,
                &main_items,
                opts.atlas_page,
                opts.atlas_order,
                &file_overrides,
                None,
                &movie_atlas,
            )?;
            if let Some(png) = opts.atlas_png {
                crate::atlas::write_oriented_pngs(
                    &main_sources,
                    &atlas_layout(&main_layout),
                    png,
                    clockwise,
                )?;
            }
            let mut combined = Layout {
                atlases: Vec::new(),
                sprites: Vec::new(),
            };
            if let Some(ctx) = branch_ctx {
                for (ordinal, branch) in ctx.plan.branches.iter().enumerate() {
                    let group: Vec<Item> = items
                        .iter()
                        .filter(|it| {
                            matches!(it.type_id, 0 | 1)
                                && branch_of.get(it.id.as_deref().unwrap_or("")) == Some(branch)
                        })
                        .cloned()
                        .collect();
                    if group.is_empty() {
                        continue;
                    }
                    let dup: HashMap<String, bool> = ctx
                        .plan
                        .items
                        .iter()
                        .filter(|b| b.branch == *branch)
                        .map(|b| (b.id.clone(), b.duplicate_padding))
                        .collect();
                    let (mut bl, bsources) = generated_layout(
                        &pkg_dir,
                        &pkg,
                        &group,
                        None,
                        None,
                        &file_overrides,
                        Some(&dup),
                        &movie_atlas,
                    )?;
                    rename_branch_atlas(&mut bl, branch, ordinal);
                    if let Some(png) = opts.atlas_png {
                        write_branch_atlas_pngs(&bsources, &bl, png)?;
                    }
                    combined.atlases.extend(bl.atlases);
                    combined.sprites.extend(bl.sprites);
                }
            }
            combined.atlases.extend(main_layout.atlases);
            combined.sprites.extend(main_layout.sprites);
            Some(combined)
        } else {
            let dup: HashMap<String, bool> = if let Some(ctx) = branch_ctx {
                if ctx.mode == BranchMode::Merged {
                    ctx.plan
                        .items
                        .iter()
                        .map(|b| {
                            (
                                b.main_id.clone().unwrap_or_else(|| b.id.clone()),
                                b.duplicate_padding,
                            )
                        })
                        .collect()
                } else {
                    HashMap::new()
                }
            } else {
                HashMap::new()
            };
            let (layout, sources) = generated_layout(
                &pkg_dir,
                &pkg,
                &items,
                opts.atlas_page,
                opts.atlas_order,
                &file_overrides,
                if dup.is_empty() { None } else { Some(&dup) },
                &movie_atlas,
            )?;
            if let Some(png) = opts.atlas_png {
                crate::atlas::write_oriented_pngs(
                    &sources,
                    &atlas_layout(&layout),
                    png,
                    clockwise,
                )?;
            }
            Some(layout)
        }
    } else {
        None
    };
    let layout = opts.layout.or(generated.as_ref());
    if let Some(layout) = layout {
        items.extend(layout.atlases.iter().cloned());
    } else if items.iter().any(|i| i.type_id == 0) {
        return Err(Error::Unsupported(
            "有图片资源但没有图集布局：用 --layout <已发布文件> 或 --atlas-page WxH".into(),
        ));
    }

    // 8. 构造数据：优先从 XML 生成；否则借基线。
    //    块偏移/nextRel/计数一律由编码器重算。
    let sprites = layout.map(|l| l.sprites.clone()).unwrap_or_default();
    let package_branches: Vec<Option<String>> = if let Some(ctx) = branch_ctx {
        match ctx.mode {
            BranchMode::Separate => ctx.plan.branches.iter().cloned().map(Some).collect(),
            BranchMode::Merged => Vec::new(),
        }
    } else {
        opts.branches
            .map(|b| b.iter().cloned().map(Some).collect())
            .unwrap_or_default()
    };
    if !opts.generate_raw && !package_branches.is_empty() {
        return Err(Error::Unsupported(
            "branches 需要 from-scratch（借用基线的字符串表无法引入新分支）".into(),
        ));
    }
    let (strings, s_indices) = if opts.generate_raw {
        generate_raw_data(
            &pkg_dir,
            &pkg,
            &mut items,
            &sprites,
            &deps,
            &package_branches,
            &file_overrides,
        )?
    } else {
        let mut s_indices = Vec::new();
        let mut strings = Vec::new();
        if let Some(c) = opts.constructs {
            for it in items.iter_mut() {
                let id = it.id.clone().unwrap_or_default();
                if let Some(raw) = c.by_id.get(&id) {
                    if !raw.is_empty() {
                        it.raw_data = raw.clone();
                    }
                }
            }
            s_indices = c.s_indices.clone();
            strings = c.strings.clone();
        }
        (strings, s_indices)
    };

    let hit_test_raw =
        crate::hittest::build_block(&pkg_dir, &pkg.info.resources, &keep, &strings, &pkg_id)?;

    Ok(Package {
        version: 7,
        compressed: false,
        id: pkg_id,
        name: pkg_name,
        reserved: vec![0u8; 20],
        use_short_offsets: false,
        seg_count: 6,
        block_offsets: vec![0u32; 6],
        dependencies: deps,
        branches: package_branches,
        items,
        sprites,
        strings,
        custom_strings: Vec::new(),
        hit_test_raw,
        s_indices,
        marks: Vec::new(),
    })
}

/// 字段级对照：把"XML 构建的模型"和"官方发布产物"逐字段比较。
#[derive(Default)]
pub struct FieldDiff {
    pub rows: Vec<String>,
    pub mismatches: usize,
}

impl FieldDiff {
    fn check<T: PartialEq + std::fmt::Debug>(&mut self, what: &str, a: &T, b: &T) {
        if a != b {
            self.mismatches += 1;
            if self.rows.len() < 40 {
                self.rows.push(format!("{what}: 构建={a:?} 官方={b:?}"));
            }
        }
    }
}

pub fn compare(ours: &Package, official: &Package) -> FieldDiff {
    let mut d = FieldDiff::default();
    d.check("header.version", &ours.version, &official.version);
    d.check("header.id", &ours.id, &official.id);
    d.check("header.name", &ours.name, &official.name);
    d.check("header.segCount", &ours.seg_count, &official.seg_count);
    d.check(
        "dependencies",
        &ours
            .dependencies
            .iter()
            .map(|x| (x.id.clone(), x.name.clone()))
            .collect::<Vec<_>>(),
        &official
            .dependencies
            .iter()
            .map(|x| (x.id.clone(), x.name.clone()))
            .collect::<Vec<_>>(),
    );
    d.check("items.len", &ours.items.len(), &official.items.len());
    d.check("sprites.len", &ours.sprites.len(), &official.sprites.len());
    for (i, (a, b)) in ours.items.iter().zip(official.items.iter()).enumerate() {
        let tag = format!("items[{i}] {}", type_name(b.type_id));
        d.check(&tag, &(a.type_id, a.id.clone()), &(b.type_id, b.id.clone()));
        d.check(&format!("{tag}.name"), &a.name, &b.name);
        d.check(&format!("{tag}.path"), &a.path, &b.path);
        d.check(&format!("{tag}.file"), &a.file, &b.file);
        d.check(&format!("{tag}.exported"), &a.exported, &b.exported);
        d.check(&format!("{tag}.width"), &a.width, &b.width);
        d.check(&format!("{tag}.height"), &a.height, &b.height);
        if b.type_id == 0 {
            d.check(&format!("{tag}.scale"), &a.scale, &b.scale);
            d.check(&format!("{tag}.smoothing"), &a.smoothing, &b.smoothing);
        }
        if b.type_id == 1 {
            d.check(&format!("{tag}.smoothing"), &a.smoothing, &b.smoothing);
        }
        if b.type_id == 3 {
            d.check(&format!("{tag}.extension"), &a.extension, &b.extension);
            d.check(
                &format!("{tag}.rawData.len"),
                &a.raw_data.len(),
                &b.raw_data.len(),
            );
        }
        d.check(&format!("{tag}.branch"), &a.branch, &b.branch);
        d.check(&format!("{tag}.highRes"), &a.high_res, &b.high_res);
    }
    for (i, (a, b)) in ours.sprites.iter().zip(official.sprites.iter()).enumerate() {
        let tag = format!("sprites[{i}]");
        d.check(
            &tag,
            &(a.sprite_id.clone(), a.atlas_id.clone()),
            &(b.sprite_id.clone(), b.atlas_id.clone()),
        );
        d.check(&format!("{tag}.rect"), &a.rect, &b.rect);
        d.check(&format!("{tag}.rotated"), &a.rotated, &b.rotated);
        d.check(&format!("{tag}.offset"), &a.offset, &b.offset);
    }
    d
}

/// 按类型计数。
pub fn type_counts(pkg: &Package) -> BTreeMap<&'static str, usize> {
    let mut m = BTreeMap::new();
    for i in &pkg.items {
        *m.entry(type_name(i.type_id)).or_insert(0) += 1;
    }
    m
}
