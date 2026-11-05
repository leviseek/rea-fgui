//! PSD 第一层导入：合成图或可见图层导出为 PNG，再走通用资源登记。
//!
//! 这不是完整的 PSD→组件树（文本层、@Component/@State 语义、控制器页等仍需后续），
//! 但能把设计稿稳定转成可登记的图片资产。

use crate::psd_meta::{parse_layer_name, validate_nine_grid, GearColor};
use crate::psd_text::{extract_meta, extract_texts, text_element_at, PsdTextReport};
use crate::psd_tree::write_nested_component;
use crate::{import, register_entry, AssetKind, Error, ImportReport, ImportRequest};
use image::{ImageFormat, RgbaImage};
use psd::Psd;
use serde::Serialize;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct PsdRequest {
    pub project: PathBuf,
    pub package: String,
    pub source: PathBuf,
    pub path: String,
    pub prefix: String,
    /// 导出合成图（默认 true）
    pub flatten: bool,
    /// 导出图层
    pub layers: bool,
    pub include_hidden: bool,
    pub manifest: Option<PathBuf>,
    /// 生成 `<component>` 的文件名，例如 Home.xml；不填只导图片。
    pub component: Option<String>,
    /// 组件在包内的目录，默认 `/`
    pub component_path: String,
    /// 按 PSD 组生成嵌套子组件
    pub nested: bool,
    /// 文本 bbox 外扩比例（默认 0.25；0 关闭）。按对齐方向外扩，relation 仍用原始 bbox。
    pub text_padding: f32,
}

#[derive(Debug, Serialize)]
pub struct PsdLayerReport {
    /// 去掉 `@9grid` / `@gearColor` 注解后的图层名。
    pub layer: String,
    /// PSD 中的原始图层名（含注解）。
    pub raw_layer: String,
    pub index: usize,
    pub nine_grid: Option<String>,
    pub gear_color: Option<GearColor>,
    pub id: String,
    pub file: String,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub visible: bool,
}

#[derive(Debug, Serialize)]
pub struct PsdReport {
    pub canvas: [i32; 2],
    pub flatten: Option<ImportReport>,
    pub layers: Vec<ImportReport>,
    pub layer_details: Vec<PsdLayerReport>,
    pub texts: Vec<PsdTextReport>,
    pub skipped: usize,
}

fn safe_stem(raw: &str, index: usize) -> String {
    let mut s = String::new();
    for c in raw.chars() {
        if c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.') {
            s.push(c);
        } else if c.is_whitespace() {
            s.push('_');
        }
    }
    let s = s.trim_matches(['_', '-', '.']).to_string();
    if s.is_empty() {
        format!("layer_{index}")
    } else {
        s
    }
}

fn apply_layer_opacity(img: &mut RgbaImage, opacity: u8) {
    if opacity == 255 {
        return;
    }
    for px in img.pixels_mut() {
        px[3] = ((px[3] as u16 * opacity as u16 + 127) / 255) as u8;
    }
}

fn clipping_base_index(psd: &Psd, index: usize) -> Option<usize> {
    let layer = psd.layers().get(index)?;
    // psd crate 把 clipping 字节读反了：is_clipping_mask() == true 实际是基底
    // （源码 clipping_base = byte == 0，而 PSD 规范 0 = base、1 = clipping）。
    if layer.is_clipping_mask() {
        return None;
    }
    let parent = layer.parent_id();
    for j in (index + 1)..psd.layers().len() {
        let candidate = &psd.layers()[j];
        if candidate.parent_id() != parent {
            break;
        }
        if candidate.is_clipping_mask() {
            return Some(j);
        }
    }
    None
}

fn apply_clipping_mask(full: &mut RgbaImage, base: &[u8], base_opacity: u8) {
    if base.len() != full.len() {
        return;
    }
    for (px, base_px) in full
        .as_mut()
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .zip(base.as_chunks::<4>().0)
    {
        let mask = (base_px[3] as u16 * base_opacity as u16 + 127) / 255;
        px[3] = ((px[3] as u16 * mask + 127) / 255) as u8;
    }
}

fn psd_group_path(psd: &Psd, mut id: Option<u32>) -> Vec<String> {
    let mut out = Vec::new();
    while let Some(gid) = id {
        let Some(group) = psd.groups().get(&gid) else {
            break;
        };
        out.push(group.name().to_string());
        id = group.parent_id();
    }
    out.reverse();
    out
}

fn write_png(img: &RgbaImage, path: &Path) -> Result<(), Error> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    img.save_with_format(path, ImageFormat::Png)
        .map_err(|e| Error::Io(format!("写 PNG {} 失败：{e}", path.display())))
}

fn register(req: &PsdRequest, path: &str, name: &str, file: &Path) -> Result<ImportReport, Error> {
    import(&ImportRequest {
        project: req.project.clone(),
        package: req.package.clone(),
        kind: AssetKind::Image,
        source: file.to_path_buf(),
        path: path.to_string(),
        name: Some(name.to_string()),
        exported: false,
        attrs: vec![],
    })
}

/// 导入 PSD：合成图 + 可选图层。写出的文件直接落在包内，随后登记 `package.xml`。
/// 导入结束后跑 FGUI 校验；新增 error 级问题会自动回滚本次新增文件。
pub fn import_psd(req: &PsdRequest) -> Result<PsdReport, Error> {
    if !req.text_padding.is_finite() || !(0.0..=4.0).contains(&req.text_padding) {
        return Err(Error::Invalid(format!(
            "text_padding 需在 0..=4：{}",
            req.text_padding
        )));
    }
    let pkg_dir = req.project.join("assets").join(&req.package);
    if !pkg_dir.join("package.xml").is_file() {
        return Err(Error::Invalid(format!(
            "找不到包 {} 的 package.xml",
            req.package
        )));
    }
    crate::txn::import_guarded(&req.project, &pkg_dir, || import_psd_inner(req))
}

fn import_psd_inner(req: &PsdRequest) -> Result<PsdReport, Error> {
    let bytes = std::fs::read(&req.source)
        .map_err(|e| Error::Io(format!("读 PSD {} 失败：{e}", req.source.display())))?;
    let psd = Psd::from_bytes(&bytes)
        .map_err(|e| Error::Invalid(format!("解析 PSD {} 失败：{e}", req.source.display())))?;
    let width = psd.width() as i32;
    let height = psd.height() as i32;
    let pkg_dir = req.project.join("assets").join(&req.package);
    if !pkg_dir.join("package.xml").is_file() {
        return Err(Error::Invalid(format!(
            "找不到包 {} 的 package.xml",
            req.package
        )));
    }
    let path = crate::normalize_path(&req.path)?;
    let out_dir = pkg_dir.join(path.trim_start_matches('/'));
    std::fs::create_dir_all(&out_dir)?;
    let prefix = if req.prefix.is_empty() {
        safe_stem(
            req.source
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("psd"),
            0,
        )
    } else {
        req.prefix.clone()
    };
    let prefix = safe_stem(&prefix, 0);

    let mut report = PsdReport {
        canvas: [width, height],
        flatten: None,
        layers: Vec::new(),
        layer_details: Vec::new(),
        texts: Vec::new(),
        skipped: 0,
    };

    report.texts = extract_texts(&req.source, req.include_hidden).unwrap_or_else(|e| {
        eprintln!("PSD text sidecar skipped: {e}");
        Vec::new()
    });
    let mut layer_indices: std::collections::HashMap<String, Vec<(usize, i32, i32)>> =
        std::collections::HashMap::new();
    for (i, layer) in psd.layers().iter().enumerate() {
        layer_indices
            .entry(layer.name().to_string())
            .or_default()
            .push((i, layer.layer_left(), layer.layer_top()));
    }
    let mut text_raw_names: HashSet<String> = HashSet::new();
    for t in &mut report.texts {
        text_raw_names.insert(t.layer.clone());
        t.index = layer_indices.get_mut(&t.layer).and_then(|q| {
            // 同名图层优先按 xy 匹配，避免上下层 index 对调；匹配不到再取队列头。
            let pos = q
                .iter()
                .position(|(_, x, y)| (*x - t.x).abs() <= 1 && (*y - t.y).abs() <= 1);
            if let Some(pos) = pos {
                Some(q.remove(pos).0)
            } else if !q.is_empty() {
                Some(q.remove(0).0)
            } else {
                None
            }
        });
        let meta = parse_layer_name(&t.layer)?;
        if meta.nine_grid.is_some() {
            return Err(Error::Invalid(format!(
                "文本图层 {} 不支持 @9grid",
                t.layer
            )));
        }
        t.layer = meta.name;
        t.gear_color = meta.gear_color;
    }
    let sidecar = extract_meta(&req.source).unwrap_or_else(|e| {
        eprintln!("PSD meta sidecar skipped: {e}");
        crate::psd_text::PsdMeta::default()
    });
    // 文本层不一定带 txt_ 前缀（如 btn_register）；按 sidecar 的名字集合跳过，
    // 否则会导出空白 PNG 并误判成 Button。
    let text_layers: HashSet<String> = report.texts.iter().map(|t| t.layer.clone()).collect();

    if req.flatten {
        let name = format!("{prefix}_flatten.png");
        let file = out_dir.join(&name);
        let raw = psd.rgba();
        let img = RgbaImage::from_raw(width as u32, height as u32, raw)
            .ok_or_else(|| Error::Invalid("PSD 合成图尺寸不匹配".into()))?;
        write_png(&img, &file)?;
        report.flatten = Some(register(req, &path, &name, &file)?);
    }

    if req.layers {
        let mut used: HashSet<String> = HashSet::new();
        let mut clipping_bases: std::collections::HashMap<usize, Vec<u8>> =
            std::collections::HashMap::new();
        for (i, layer) in psd.layers().iter().enumerate() {
            let group_path = psd_group_path(&psd, layer.parent_id());
            let group = sidecar.groups.get(&group_path).copied().unwrap_or_default();
            let mut layer_key = group_path.clone();
            layer_key.push(layer.name().to_string());
            let layer_hidden = sidecar.layers.get(&layer_key).copied().unwrap_or(false);
            let visible = req.include_hidden || (!layer_hidden && !group.hidden);
            if !visible {
                report.skipped += 1;
                continue;
            }
            let opacity = ((layer.opacity() as f32 / 255.0) * group.opacity * 255.0)
                .round()
                .clamp(0.0, 255.0) as u8;
            let mut clip_base = if layer.is_clipping_mask() {
                None
            } else {
                clipping_base_index(&psd, i)
            };
            if let Some(base_idx) = clip_base {
                let base = &psd.layers()[base_idx];
                // 文本层没有可用的像素 alpha，不能作为 clipping 基底；保留原图。
                if text_raw_names.contains(base.name()) {
                    clip_base = None;
                } else {
                    let mut base_key = group_path;
                    base_key.push(base.name().to_string());
                    let base_hidden = sidecar.layers.get(&base_key).copied().unwrap_or(false);
                    if base_hidden && !req.include_hidden {
                        report.skipped += 1;
                        continue;
                    }
                }
            }
            let raw_name = layer.name();
            let meta = parse_layer_name(raw_name)?;
            if meta.name.starts_with("txt_") || text_layers.contains(&meta.name) || opacity == 0 {
                report.skipped += 1;
                continue;
            }
            let (l, t, r, b) = (
                layer.layer_left(),
                layer.layer_top(),
                layer.layer_right(),
                layer.layer_bottom(),
            );
            let w = r - l + 1;
            let h = b - t + 1;
            if w <= 0 || h <= 0 {
                report.skipped += 1;
                continue;
            }
            let raw = layer.rgba();
            let mut full = RgbaImage::from_raw(width as u32, height as u32, raw)
                .ok_or_else(|| Error::Invalid("PSD 图层尺寸不匹配".into()))?;
            if let Some(base_idx) = clip_base {
                let base_layer = &psd.layers()[base_idx];
                let base = clipping_bases
                    .entry(base_idx)
                    .or_insert_with(|| base_layer.rgba());
                apply_clipping_mask(&mut full, base, base_layer.opacity());
            }
            let mut img = image::imageops::crop_imm(
                &full,
                l.max(0) as u32,
                t.max(0) as u32,
                w as u32,
                h as u32,
            )
            .to_image();
            // psd crate 的 rgba() 不含图层/父组 opacity；单层导出需要自己乘 alpha。
            apply_layer_opacity(&mut img, opacity);
            let mut stem = safe_stem(&meta.name, i);
            if !stem.to_ascii_lowercase().ends_with(".png") {
                stem.push_str(".png");
            }
            let mut name = format!("{prefix}_{stem}");
            let mut n = 1;
            while used.contains(&name) {
                name = if let Some(base) = stem.strip_suffix(".png") {
                    format!("{prefix}_{base}_{n}.png")
                } else {
                    format!("{prefix}_{stem}_{n}")
                };
                n += 1;
            }
            used.insert(name.clone());
            if let Some(grid) = &meta.nine_grid {
                validate_nine_grid(grid, w, h, &meta.name)?;
            }
            let file = out_dir.join(&name);
            write_png(&img, &file)?;
            let r = import(&ImportRequest {
                project: req.project.clone(),
                package: req.package.clone(),
                kind: AssetKind::Image,
                source: file.clone(),
                path: path.clone(),
                name: Some(name.clone()),
                exported: false,
                attrs: meta.nine_grid_attrs(),
            })?;
            report.layer_details.push(PsdLayerReport {
                layer: meta.name.clone(),
                raw_layer: raw_name.to_string(),
                index: i,
                nine_grid: meta.nine_grid.clone(),
                gear_color: meta.gear_color.clone(),
                id: r.id.clone(),
                file: name,
                x: l,
                y: t,
                width: w,
                height: h,
                visible: layer.visible(),
            });
            report.layers.push(r);
        }
    }

    if let Some(component) = &req.component {
        if req.nested {
            write_nested_component(req, &psd, &report, width, height, component)?;
        } else {
            write_component(req, &report, width, height, component)?;
        }
    }

    if let Some(m) = &req.manifest {
        let json = serde_json::to_string_pretty(&report)
            .map_err(|e| Error::Invalid(format!("manifest JSON 失败：{e}")))?;
        if let Some(parent) = m.parent() {
            std::fs::create_dir_all(parent)?;
        }
        fgui_model::write_atomic(m, json.as_bytes())?;
    }
    Ok(report)
}

pub(crate) struct ButtonSpec {
    pub(crate) base: String,
    pub(crate) component: String,
    pub(crate) id: String,
    pub(crate) file: String,
    pub(crate) x: i32,
    pub(crate) y: i32,
    pub(crate) w: i32,
    pub(crate) h: i32,
    pub(crate) up: String,
    pub(crate) down: String,
    pub(crate) over: String,
    pub(crate) up_file: String,
    pub(crate) down_file: String,
    pub(crate) over_file: String,
}

pub(crate) fn button_spec(l: &PsdLayerReport, all: &[&PsdLayerReport]) -> Option<ButtonSpec> {
    if !l.layer.starts_with("btn_") {
        return None;
    }
    let (base_name, is_up) = if let Some(b) = l.layer.strip_suffix("_up") {
        (b.to_string(), true)
    } else if l.layer.ends_with("_down") || l.layer.ends_with("_over") {
        return None;
    } else {
        (l.layer.clone(), false)
    };
    if !is_up && all.iter().any(|x| x.layer == format!("{base_name}_up")) {
        // 让 _up 作为代表，避免基础层与状态层重复生成
    }
    let find = |suffix: &str| -> Option<&PsdLayerReport> {
        all.iter()
            .copied()
            .find(|x| x.layer == format!("{base_name}{suffix}"))
    };
    let base = find("");
    let up = find("_up");
    let down = find("_down");
    let over = find("_over");
    let origin = base.or(up)?;
    if !is_up && up.is_some() {
        // 有 up 时只从 up 进入一次；基础层仍使用其 bbox 作为尺寸
    } else if is_up && base.is_some() {
        return None;
    }
    let id = origin.id.clone();
    let component = format!("{}Com.xml", pascal(&base_name));
    Some(ButtonSpec {
        base: base_name.clone(),
        component: component.clone(),
        id,
        file: component,
        x: origin.x,
        y: origin.y,
        w: origin.width,
        h: origin.height,
        up: up.unwrap_or(origin).id.clone(),
        down: down.unwrap_or(origin).id.clone(),
        over: over.unwrap_or(origin).id.clone(),
        up_file: up.unwrap_or(origin).file.clone(),
        down_file: down.unwrap_or(origin).file.clone(),
        over_file: over.unwrap_or(origin).file.clone(),
    })
}

fn pascal(s: &str) -> String {
    s.split(['_', '-', ' '])
        .filter(|p| !p.is_empty())
        .map(|p| {
            let mut c = p.chars();
            c.next()
                .map(|f| f.to_ascii_uppercase().to_string() + c.as_str())
                .unwrap_or_default()
        })
        .collect()
}

pub(crate) fn write_button_component(
    req: &PsdRequest,
    pkg_dir: &Path,
    path: &str,
    cpath: &str,
    spec: &ButtonSpec,
    title: Option<&PsdTextReport>,
) -> Result<(), Error> {
    let target = pkg_dir.join(cpath.trim_start_matches('/')).join(&spec.file);
    if target.exists() {
        return Err(Error::Conflict(format!(
            "按钮组件已存在：{}",
            target.display()
        )));
    }
    let mut body = format!(
        "<component size=\"{},{}\" extention=\"Button\">\n  <controller name=\"button\" pages=\"0,up,1,down,2,over,3,selectedOver\" selected=\"0\"/>\n  <displayList>\n",
        spec.w, spec.h
    );
    for (name, id, file, pages) in [
        ("up", &spec.up, &spec.up_file, "0,2"),
        ("down", &spec.down, &spec.down_file, "1,3"),
        ("over", &spec.over, &spec.over_file, "2"),
    ] {
        let file_name = format!("{}{}{}", req.package, path, file);
        body.push_str(&format!(
            "    <image id=\"b_{name}\" name=\"{name}\" src=\"{id}\" fileName=\"{}\" xy=\"0,0\" size=\"{},{}\">\n      <gearDisplay controller=\"button\" pages=\"{pages}\"/>\n    </image>\n",
            fgui_xml::escape(&file_name),
            spec.w, spec.h
        ));
    }
    if let Some(t) = title {
        let rel = text_relation(t, spec.x, spec.y, spec.w, spec.h);
        let display = pad_text(t, req.text_padding);
        body.push_str(&text_element_at(
            &display,
            "title",
            spec.x,
            spec.y,
            &[],
            t.gear_color.as_ref(),
            &rel,
        ));
        body.push('\n');
    }
    body.push_str("  </displayList>\n  <Button/>\n</component>\n");
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent)?;
    }
    fgui_model::write_atomic(&target, body.as_bytes())?;
    register_entry(pkg_dir, "component", &spec.file, cpath, false, &[])?;
    Ok(())
}

pub(crate) fn infer_side_pair(x: i32, y: i32, w: i32, h: i32, cw: i32, ch: i32) -> String {
    let t = 2;
    let full_w = x <= t && (w - cw).abs() <= t;
    let full_h = y <= t && (h - ch).abs() <= t;
    if full_w && full_h {
        return "width-width,height-height".into();
    }
    let mut p = Vec::new();
    if full_w {
        p.push("width-width");
    } else if (x + w - cw).abs() <= t {
        p.push("right-right");
    } else if x <= t {
        p.push("left-left");
    } else if (x + w / 2 - cw / 2).abs() <= t {
        p.push("center-center");
    }
    if full_h {
        p.push("height-height");
    } else if (y + h - ch).abs() <= t {
        p.push("bottom-bottom");
    } else if y <= t {
        p.push("top-top");
    } else if (y + h / 2 - ch / 2).abs() <= t {
        p.push("middle-middle");
    }
    p.join(",")
}

/// 文本的 relation：按文本 bbox 相对目标组件画布推断。
/// 点文本的 bbox 常退化为 0×0，此时 xy 仍可表达锚点（对齐/居中），沿用
/// `compose.ts::inferRelations` 的口径，不因零尺寸跳过。
pub(crate) fn text_relation(t: &PsdTextReport, dx: i32, dy: i32, cw: i32, ch: i32) -> String {
    infer_side_pair(t.x - dx, t.y - dy, t.width, t.height, cw, ch)
}

/// 真实 PSD 的文本 bbox 通常紧贴墨迹；FGUI `autoSize="none"` 会横向裁剪。
/// 按对齐方向外扩，保持视觉锚点：左对齐只向右、居中两边、右对齐向左；
/// 垂直只向下扩，避免改变 top 定位。
pub(crate) fn pad_text(t: &PsdTextReport, ratio: f32) -> PsdTextReport {
    if ratio <= 0.0 || t.width <= 0 || t.height <= 0 {
        return t.clone();
    }
    // 宽文本按 25% 外扩；窄标签（如单个 "<"）按字号补足每边，避免 FGUI 横向裁剪。
    let pad_x = ((t.width as f32 * ratio / 2.0).round() as i32)
        .max((t.font_size as f32 * 0.25).round() as i32)
        .max(1);
    let pad_y = ((t.height as f32 * ratio / 2.0).round() as i32).max(1);
    let mut out = t.clone();
    match t.align.as_str() {
        "center" => {
            out.x -= pad_x;
            out.width += pad_x * 2;
        }
        "right" => {
            out.x -= pad_x * 2;
            out.width += pad_x * 2;
        }
        _ => {
            out.width += pad_x * 2;
        }
    }
    out.height += pad_y * 2;
    out
}

pub(crate) fn attach_relation(elem: String, rel: &str) -> String {
    attach_children(elem, rel, None)
}

/// 给元素加 `<gearColor>`（可选）与 `<relation>`，顺序与官方编辑器一致。
pub(crate) fn attach_children(elem: String, rel: &str, gear_color: Option<&GearColor>) -> String {
    if rel.is_empty() && gear_color.is_none() {
        return elem;
    }
    let Some(tag) = elem.trim_start().strip_prefix('<') else {
        return elem;
    };
    let tag = tag.split_whitespace().next().unwrap_or("");
    let body = elem.trim_end_matches("/>");
    let mut out = format!("{body}>\n");
    if let Some(color) = gear_color {
        out.push_str("      ");
        out.push_str(&color.element());
        out.push('\n');
    }
    if !rel.is_empty() {
        out.push_str(&format!(
            "      <relation target=\"\" sidePair=\"{}\"/>\n",
            fgui_xml::escape(rel)
        ));
    }
    out.push_str(&format!("    </{tag}>"));
    out
}

fn write_component(
    req: &PsdRequest,
    report: &PsdReport,
    width: i32,
    height: i32,
    component: &str,
) -> Result<(), Error> {
    let mut name = component.to_string();
    if !name.to_ascii_lowercase().ends_with(".xml") {
        name.push_str(".xml");
    }
    let cpath = crate::normalize_path(&req.component_path)?;
    let pkg_dir = req.project.join("assets").join(&req.package);
    let target = pkg_dir.join(cpath.trim_start_matches('/')).join(&name);
    if target.exists() {
        return Err(Error::Conflict(format!("组件已存在：{}", target.display())));
    }
    let path = crate::normalize_path(&req.path)?;
    let mut button_specs: Vec<ButtonSpec> = Vec::new();
    let mut title_texts: std::collections::HashSet<usize> = std::collections::HashSet::new();
    let all_layers: Vec<&PsdLayerReport> = report.layer_details.iter().collect();
    for l in &report.layer_details {
        let Some(spec) = button_spec(l, &all_layers) else {
            continue;
        };
        if button_specs.iter().any(|s| s.id == spec.id) {
            continue;
        }
        let title = report.texts.iter().enumerate().find(|(i, t)| {
            !title_texts.contains(i)
                && t.x >= spec.x
                && t.y >= spec.y
                && t.x <= spec.x + spec.w
                && t.y <= spec.y + spec.h
        });
        if let Some((i, _)) = title {
            title_texts.insert(i);
        }
        write_button_component(req, &pkg_dir, &path, &cpath, &spec, title.map(|(_, t)| t))?;
        button_specs.push(spec);
    }
    let mut items: Vec<(usize, String)> = Vec::new();
    let mut n = 0;
    if !report.layer_details.is_empty() {
        // psd.layers() 自顶向下；扁平组件也按底→顶写。
        for i in (0..report.layer_details.len()).rev() {
            let l = &report.layer_details[i];
            if button_specs.iter().any(|s| {
                l.layer == format!("{}_up", s.base)
                    || l.layer == format!("{}_down", s.base)
                    || l.layer == format!("{}_over", s.base)
            }) {
                continue;
            }
            if let Some(spec) = button_specs.iter().find(|s| s.id == l.id) {
                let file_name = format!("{}{}{}", req.package, cpath, spec.component);
                let rel = infer_side_pair(spec.x, spec.y, spec.w, spec.h, width, height);
                let elem = format!(
                    "    <component id=\"n{i}\" name=\"{}\" src=\"{}\" fileName=\"{}\" xy=\"{},{}\" size=\"{},{}\"/>",
                    fgui_xml::escape(&spec.base),
                    spec.id,
                    fgui_xml::escape(&file_name),
                    spec.x,
                    spec.y,
                    spec.w,
                    spec.h
                );
                items.push((i, attach_relation(elem, &rel)));
                n += 1;
                continue;
            }
            let elem_id = format!("n{i}");
            let elem_name = l.file.trim_end_matches(".png");
            let file_name = format!("{}{}{}", req.package, path, l.file);
            let rel = infer_side_pair(l.x, l.y, l.width, l.height, width, height);
            let elem = format!(
                "    <image id=\"{elem_id}\" name=\"{}\" src=\"{}\" fileName=\"{}\" xy=\"{},{}\" size=\"{},{}\"/>",
                fgui_xml::escape(elem_name),
                l.id,
                fgui_xml::escape(&file_name),
                l.x,
                l.y,
                l.width,
                l.height
            );
            items.push((i, attach_children(elem, &rel, l.gear_color.as_ref())));
            n += 1;
        }
    } else if let Some(f) = &report.flatten {
        let file_name = format!("{}{}{}", req.package, path, f.name);
        let rel = infer_side_pair(0, 0, width, height, width, height);
        let elem = format!(
            "    <image id=\"n0\" name=\"{}\" src=\"{}\" fileName=\"{}\" xy=\"0,0\" size=\"{width},{height}\"/>",
            fgui_xml::escape(f.name.trim_end_matches(".png")),
            f.id,
            fgui_xml::escape(&file_name)
        );
        items.push((usize::MAX, attach_relation(elem, &rel)));
        n = 1;
    }
    if n == 0 && report.texts.is_empty() {
        return Err(Error::Invalid("没有可写入组件的图片/文本".into()));
    }
    for (i, t) in report.texts.iter().enumerate() {
        if title_texts.contains(&i) {
            continue;
        }
        let rel = text_relation(t, 0, 0, width, height);
        let display = pad_text(t, req.text_padding);
        items.push((
            t.index.unwrap_or(0),
            text_element_at(
                &display,
                &format!("t{i}"),
                0,
                0,
                &[],
                t.gear_color.as_ref(),
                &rel,
            ),
        ));
    }
    items.sort_by_key(|x| std::cmp::Reverse(x.0));
    let mut body = String::new();
    body.push_str(&format!(
        "<component size=\"{width},{height}\">\n  <displayList>\n"
    ));
    for (_, e) in items {
        body.push_str(&e);
        body.push('\n');
    }
    body.push_str("  </displayList>\n</component>\n");
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent)?;
    }
    fgui_model::write_atomic(&target, body.as_bytes())?;
    register_entry(&pkg_dir, "component", &name, &cpath, false, &[])?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn project(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!(
            "fgui-psd-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let pkg = root.join("assets/Test");
        std::fs::create_dir_all(&pkg).unwrap();
        std::fs::write(
            pkg.join("package.xml"),
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<packageDescription id=\"testpkg1\">\n  <resources>\n  </resources>\n</packageDescription>\n",
        ).unwrap();
        root
    }

    fn text_at(x: i32, y: i32, w: i32, h: i32) -> PsdTextReport {
        PsdTextReport {
            layer: "txt_demo".into(),
            index: Some(0),
            content: "demo".into(),
            font_size: 20,
            color: "#ffffff".into(),
            x,
            y,
            width: w,
            height: h,
            align: "left".into(),
            bold: false,
            italic: false,
            underline: false,
            strikethrough: false,
            letter_spacing: 0,
            stroke_color: None,
            stroke_size: 1,
            leading: None,
            alpha: 1.0,
            group_path: Vec::new(),
            gear_color: None,
        }
    }

    #[test]
    fn text_padding_expands_by_alignment() {
        let base = text_at(10, 10, 100, 20);
        let left = pad_text(&base, 0.25);
        assert_eq!((left.x, left.y, left.width, left.height), (10, 10, 126, 26));

        let mut centered = base.clone();
        centered.align = "center".into();
        let centered = pad_text(&centered, 0.25);
        assert_eq!((centered.x, centered.width), (-3, 126));

        let mut right = base.clone();
        right.align = "right".into();
        let right = pad_text(&right, 0.25);
        assert_eq!((right.x, right.width), (-16, 126));

        let narrow = pad_text(&text_at(10, 10, 14, 16), 0.25);
        assert_eq!(
            (narrow.x, narrow.y, narrow.width, narrow.height),
            (10, 10, 24, 20)
        );

        assert_eq!(pad_text(&base, 0.0), base);
        let point = text_at(10, 10, 0, 0);
        assert_eq!(pad_text(&point, 0.25), point);
    }

    #[test]
    fn text_relation_uses_target_canvas_and_keeps_gear_order() {
        // 铺满、贴边、居中与点文本锚点都沿用 compose.ts 的口径。
        assert_eq!(
            text_relation(&text_at(0, 0, 100, 50), 0, 0, 100, 50),
            "width-width,height-height"
        );
        assert_eq!(
            text_relation(&text_at(82, 30, 18, 10), 0, 0, 100, 50),
            "right-right"
        );
        assert_eq!(
            text_relation(&text_at(0, 0, 0, 0), 0, 0, 100, 50),
            "left-left,top-top"
        );
        assert_eq!(
            text_relation(&text_at(50, 25, 0, 0), 0, 0, 100, 50),
            "center-center,middle-middle"
        );
        assert_eq!(text_relation(&text_at(50, 25, 0, 0), 10, 5, 100, 50), "");

        let color = GearColor {
            controller: "state".into(),
            pages: "0,1".into(),
            values: "#ffffff|#000000".into(),
            default: Some("#bdbdbd".into()),
        };
        let elem = text_element_at(
            &text_at(0, 0, 100, 50),
            "t0",
            0,
            0,
            &[("state".into(), 1)],
            Some(&color),
            "width-width,height-height",
        );
        let gear = elem.find("<gearDisplay").unwrap();
        let gear_color = elem.find("<gearColor").unwrap();
        let rel = elem.find("<relation").unwrap();
        assert!(
            gear < gear_color && gear_color < rel,
            "子元素顺序错：{elem}"
        );
        assert!(elem.contains("pages=\"1\""));
        assert!(elem.contains("values=\"#ffffff|#000000\""));
        assert!(elem.contains("sidePair=\"width-width,height-height\""));
        let doc = fgui_xml::parse(&format!(
            "<component size=\"100,50\">\n{elem}\n</component>"
        ))
        .unwrap();
        assert_eq!(doc.root.elems().count(), 1);
    }

    fn write_synthetic_psd(path: &Path, layer_name: &str) {
        use ag_psd::psd::{ColorMode, Layer, PixelData, Psd, WriteOptions};
        let mut data = vec![0u8; 32 * 32 * 4];
        for px in data.as_chunks_mut::<4>().0 {
            px.copy_from_slice(&[255, 0, 0, 255]);
        }
        let mut layer = Layer::default();
        layer.additional_info.name = Some(layer_name.to_string());
        layer.left = Some(0.0);
        layer.top = Some(0.0);
        layer.right = Some(32.0);
        layer.bottom = Some(32.0);
        layer.image_data = Some(PixelData {
            width: 32,
            height: 32,
            data,
        });
        let psd = Psd {
            width: 32.0,
            height: 32.0,
            color_mode: Some(ColorMode::Rgb),
            bits_per_channel: Some(8.0),
            children: Some(vec![layer]),
            ..Default::default()
        };
        let bytes = ag_psd::write_psd(&psd, &WriteOptions::default());
        std::fs::write(path, bytes).unwrap();
    }

    fn tree_image(name: &str, x: f64, y: f64, w: f64, h: f64) -> ag_psd::psd::Layer {
        use ag_psd::psd::{Layer, PixelData};
        let mut data = vec![0u8; (w as usize) * (h as usize) * 4];
        for px in data.as_chunks_mut::<4>().0 {
            px.copy_from_slice(&[80, 90, 120, 255]);
        }
        let mut layer = Layer::default();
        layer.additional_info.name = Some(name.into());
        layer.left = Some(x);
        layer.top = Some(y);
        layer.right = Some(x + w);
        layer.bottom = Some(y + h);
        layer.image_data = Some(PixelData {
            width: w as u32,
            height: h as u32,
            data,
        });
        layer
    }

    fn tree_group(name: &str, children: Vec<ag_psd::psd::Layer>) -> ag_psd::psd::Layer {
        let mut layer = ag_psd::psd::Layer::default();
        layer.additional_info.name = Some(name.into());
        layer.children = Some(children);
        layer.opened = Some(true);
        layer
    }

    fn tree_text(
        name: &str,
        content: &str,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        font_size: f64,
    ) -> ag_psd::psd::Layer {
        use ag_psd::psd::{Layer, LayerTextData, TextStyle};
        let mut layer = Layer::default();
        layer.additional_info.name = Some(name.into());
        layer.left = Some(x);
        layer.top = Some(y);
        layer.right = Some(x + w);
        layer.bottom = Some(y + h);
        layer.additional_info.text = Some(LayerTextData {
            text: content.into(),
            style: Some(TextStyle {
                font_size: Some(font_size),
                ..Default::default()
            }),
            ..Default::default()
        });
        layer
    }

    fn write_tree_psd(path: &Path, children: Vec<ag_psd::psd::Layer>, w: f64, h: f64) {
        use ag_psd::psd::{ColorMode, Psd, WriteOptions};
        let psd = Psd {
            width: w,
            height: h,
            color_mode: Some(ColorMode::Rgb),
            bits_per_channel: Some(8.0),
            children: Some(children),
            ..Default::default()
        };
        let bytes = ag_psd::write_psd(&psd, &WriteOptions::default());
        std::fs::write(path, bytes).unwrap();
    }

    #[test]
    fn psd_duplicate_text_names_match_by_position() {
        let root = project("dup-text");
        let psd = root.join("dup-text.psd");
        write_tree_psd(
            &psd,
            vec![
                tree_text("txt_dup", "LOW", 0.0, 0.0, 40.0, 20.0, 20.0),
                tree_image("img_mid", 0.0, 0.0, 100.0, 100.0),
                tree_text("txt_dup", "HIGH", 50.0, 0.0, 40.0, 20.0, 20.0),
            ],
            100.0,
            100.0,
        );
        import_psd(&PsdRequest {
            project: root.clone(),
            package: "Test".into(),
            source: psd,
            path: "/psd/".into(),
            prefix: "demo".into(),
            flatten: false,
            layers: true,
            include_hidden: true,
            manifest: None,
            component: Some("Home.xml".into()),
            component_path: "/".into(),
            nested: false,
            text_padding: 0.25,
        })
        .unwrap();
        let home = std::fs::read_to_string(root.join("assets/Test/Home.xml")).unwrap();
        let low = home.find("text=\"LOW\"").expect("LOW text");
        let mid = home.find("demo_img_mid").expect("mid image");
        let high = home.find("text=\"HIGH\"").expect("HIGH text");
        assert!(low < mid && mid < high, "同名文本 z-order 错：{home}");
    }

    #[test]
    fn psd_text_order_uses_layer_index() {
        let root = project("text-z");
        let psd = root.join("text-z.psd");
        write_tree_psd(
            &psd,
            vec![
                tree_image("img_bottom", 0.0, 0.0, 100.0, 100.0),
                tree_text("mid_label", "MID", 10.0, 10.0, 80.0, 20.0, 20.0),
                tree_image("img_top", 0.0, 0.0, 100.0, 100.0),
            ],
            100.0,
            100.0,
        );
        import_psd(&PsdRequest {
            project: root.clone(),
            package: "Test".into(),
            source: psd,
            path: "/psd/".into(),
            prefix: "demo".into(),
            flatten: false,
            layers: true,
            include_hidden: true,
            manifest: None,
            component: Some("Home.xml".into()),
            component_path: "/".into(),
            nested: false,
            text_padding: 0.25,
        })
        .unwrap();
        let home = std::fs::read_to_string(root.join("assets/Test/Home.xml")).unwrap();
        let bottom = home.find("demo_img_bottom").expect("bottom image");
        let text = home.find("mid_label").expect("text layer");
        let top = home.find("demo_img_top").expect("top image");
        assert!(
            bottom < text && text < top,
            "文本未按图层 index 混排：{home}"
        );
        assert!(home.contains("text=\"MID\""), "{home}");
    }

    #[test]
    fn psd_imported_project_can_publish() {
        let root = project("publish");
        let psd = root.join("publish.psd");
        let mut text = tree_text("txt_title", "TITLE", 5.0, 5.0, 80.0, 20.0, 16.0);
        let style = text
            .additional_info
            .text
            .as_mut()
            .unwrap()
            .style
            .as_mut()
            .unwrap();
        style.underline = Some(true);
        style.strikethrough = Some(true);
        style.tracking = Some(100.0);
        style.auto_leading = Some(false);
        style.leading = Some(24.0);
        style.stroke_flag = Some(true);
        style.stroke_color = Some(ag_psd::psd::Color::Rgb(ag_psd::psd::Rgb {
            r: 255.0,
            g: 0.0,
            b: 0.0,
        }));
        style.outline_width = Some(2.0);
        write_tree_psd(
            &psd,
            vec![tree_group(
                "@Page(Test)",
                vec![tree_group(
                    "@Component(Card)",
                    vec![tree_image("img_bg", 0.0, 0.0, 100.0, 60.0), text],
                )],
            )],
            100.0,
            60.0,
        );
        import_psd(&PsdRequest {
            project: root.clone(),
            package: "Test".into(),
            source: psd,
            path: "/psd/".into(),
            prefix: "demo".into(),
            flatten: false,
            layers: true,
            include_hidden: false,
            manifest: None,
            component: Some("Root.xml".into()),
            component_path: "/".into(),
            nested: true,
            text_padding: 0.25,
        })
        .unwrap();

        use fgui_publish::{encode, xmlpkg};
        let exclude = std::collections::HashSet::new();
        let opts = xmlpkg::Options {
            project: &root,
            package: "Test",
            layout: None,
            atlas_page: None,
            atlas_order: None,
            atlas_png: None,
            atlas_auto: true,
            generate_raw: true,
            constructs: None,
            exclude: &exclude,
            branches: None,
        };
        let built = xmlpkg::build(&opts).expect("PSD 工程发布构建");
        let bytes = encode::encode_preserving(&built).expect("PSD 工程编码");
        assert!(bytes.len() > 4);
        assert_eq!(&bytes[..4], b"FGUI");
    }

    #[test]
    fn psd_duplicate_component_names_keep_text_targets() {
        let root = project("dup-groups");
        let psd = root.join("dup-groups.psd");
        write_tree_psd(
            &psd,
            vec![tree_group(
                "@Page(Test)",
                vec![
                    tree_group(
                        "@Component(Same)",
                        vec![
                            tree_image("img_a", 0.0, 0.0, 40.0, 40.0),
                            tree_text("txt_a", "A", 5.0, 5.0, 20.0, 20.0, 16.0),
                        ],
                    ),
                    tree_group(
                        "@Component(Same)",
                        vec![
                            tree_image("img_b", 60.0, 0.0, 40.0, 40.0),
                            tree_text("txt_b", "B", 65.0, 5.0, 20.0, 20.0, 16.0),
                        ],
                    ),
                ],
            )],
            100.0,
            40.0,
        );
        import_psd(&PsdRequest {
            project: root.clone(),
            package: "Test".into(),
            source: psd,
            path: "/psd/".into(),
            prefix: "demo".into(),
            flatten: false,
            layers: true,
            include_hidden: true,
            manifest: None,
            component: Some("Root.xml".into()),
            component_path: "/".into(),
            nested: true,
            text_padding: 0.25,
        })
        .unwrap();
        let dir = root.join("assets/Test");
        let one = std::fs::read_to_string(dir.join("SameCom.xml")).unwrap();
        let two = std::fs::read_to_string(dir.join("SameCom_1.xml")).unwrap();
        let all = format!(
            "{one}
{two}"
        );
        assert_eq!(all.matches("text=\"A\"").count(), 1, "{all}");
        assert_eq!(all.matches("text=\"B\"").count(), 1, "{all}");
        assert!(
            (one.contains("text=\"A\"") && two.contains("text=\"B\""))
                || (one.contains("text=\"B\"") && two.contains("text=\"A\"")),
            "文本落错组件：{all}"
        );
        let root_xml = std::fs::read_to_string(dir.join("Root.xml")).unwrap();
        let view = std::fs::read_to_string(dir.join("TestView.xml")).unwrap();
        assert!(!root_xml.contains("text=\"A\"") && !root_xml.contains("text=\"B\""));
        assert!(!view.contains("text=\"A\"") && !view.contains("text=\"B\""));
    }

    #[test]
    fn psd_same_range_groups_nest_by_psd_order() {
        let root = project("same-range");
        let psd = root.join("same-range.psd");
        write_tree_psd(
            &psd,
            vec![tree_group(
                "@Page(Test)",
                vec![
                    tree_group(
                        "@State(view)",
                        vec![tree_group(
                            "@Case(only)",
                            vec![tree_image("img_bg", 0.0, 0.0, 200.0, 200.0)],
                        )],
                    ),
                    tree_group(
                        "@List(Items)",
                        vec![tree_group(
                            "@Item(Row)",
                            vec![tree_image("img_row", 0.0, 0.0, 100.0, 50.0)],
                        )],
                    ),
                ],
            )],
            200.0,
            200.0,
        );
        import_psd(&PsdRequest {
            project: root.clone(),
            package: "Test".into(),
            source: psd,
            path: "/psd/".into(),
            prefix: "demo".into(),
            flatten: false,
            layers: true,
            include_hidden: true,
            manifest: None,
            component: Some("Root.xml".into()),
            component_path: "/".into(),
            nested: true,
            text_padding: 0.25,
        })
        .unwrap();

        let dir = root.join("assets/Test");
        let view = std::fs::read_to_string(dir.join("TestView.xml")).unwrap();
        assert!(view.contains("viewState.xml"), "{view}");
        assert!(view.contains("ItemsCom.xml"), "{view}");
        assert!(
            !view.contains("RowCom.xml"),
            "@Item 不应越级到 @Page：{view}"
        );
        assert!(
            !dir.join("Caseonly.xml").exists(),
            "@Case 不应退化成普通组件"
        );

        let state = std::fs::read_to_string(dir.join("viewState.xml")).unwrap();
        assert!(
            state.contains("<controller name=\"view\" pages=\"0,only\""),
            "{state}"
        );
        assert!(
            state.contains("<gearDisplay controller=\"view\" pages=\"0\"/>"),
            "{state}"
        );

        let list = std::fs::read_to_string(dir.join("ItemsCom.xml")).unwrap();
        assert!(list.contains("<list "), "{list}");
        assert!(list.contains("defaultItem=\"ui://"), "{list}");
        assert!(list.contains("RowCom.xml"), "{list}");
        assert!(dir.join("RowCom.xml").is_file());
    }

    #[test]
    fn psd_empty_sibling_cases_stay_siblings() {
        let root = project("empty-cases");
        let psd = root.join("empty-cases.psd");
        write_tree_psd(
            &psd,
            vec![tree_group(
                "@Page(Test)",
                vec![tree_group(
                    "@State(view)",
                    vec![
                        tree_group(
                            "@Case(one)",
                            vec![tree_image("img_one", 0.0, 0.0, 100.0, 100.0)],
                        ),
                        tree_group("@Case(two)", Vec::new()),
                        tree_group("@Case(three)", Vec::new()),
                    ],
                )],
            )],
            100.0,
            100.0,
        );
        import_psd(&PsdRequest {
            project: root.clone(),
            package: "Test".into(),
            source: psd,
            path: "/psd/".into(),
            prefix: "demo".into(),
            flatten: false,
            layers: true,
            include_hidden: true,
            manifest: None,
            component: Some("Root.xml".into()),
            component_path: "/".into(),
            nested: true,
            text_padding: 0.25,
        })
        .unwrap();
        let dir = root.join("assets/Test");
        let state = std::fs::read_to_string(dir.join("viewState.xml")).unwrap();
        assert!(state.contains("one"), "{state}");
        assert!(state.contains("two"), "{state}");
        assert!(state.contains("three"), "{state}");
        assert!(
            !dir.join("Casetwo.xml").exists(),
            "空 @Case 不应变成普通组件"
        );
        assert!(
            !dir.join("Casethree.xml").exists(),
            "空 @Case 不应变成普通组件"
        );
    }

    #[test]
    fn psd_group_opacity_is_applied_to_exported_png() {
        let root = project("group-opacity");
        let psd = root.join("group-opacity.psd");
        let mut group = tree_group("Group", vec![tree_image("img_half", 0.0, 0.0, 8.0, 8.0)]);
        group.opacity = Some(0.5);
        write_tree_psd(&psd, vec![group], 8.0, 8.0);
        let report = import_psd(&PsdRequest {
            project: root.clone(),
            package: "Test".into(),
            source: psd,
            path: "/psd/".into(),
            prefix: "demo".into(),
            flatten: false,
            layers: true,
            include_hidden: true,
            manifest: None,
            component: None,
            component_path: "/".into(),
            nested: false,
            text_padding: 0.25,
        })
        .unwrap();
        let file = root
            .join("assets/Test/psd")
            .join(&report.layer_details[0].file);
        let img = image::open(&file).unwrap().to_rgba8();
        let alpha = img.get_pixel(0, 0)[3];
        assert!((120..=136).contains(&alpha), "alpha={alpha}");
    }

    #[test]
    fn psd_clipping_layer_uses_base_alpha() {
        let root = project("clipping");
        let psd = root.join("clipping.psd");
        let mut base = tree_image("img_base", 0.0, 0.0, 8.0, 8.0);
        base.opacity = Some(0.5);
        for (i, px) in base
            .image_data
            .as_mut()
            .unwrap()
            .data
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .enumerate()
        {
            // 左半不透明，右半透明。
            px[3] = if i % 8 < 4 { 255 } else { 0 };
        }
        let mut clip = tree_image("img_clip", 0.0, 0.0, 8.0, 8.0);
        clip.clipping = Some(true);
        write_tree_psd(&psd, vec![base, clip], 8.0, 8.0);

        let report = import_psd(&PsdRequest {
            project: root.clone(),
            package: "Test".into(),
            source: psd,
            path: "/psd/".into(),
            prefix: "demo".into(),
            flatten: false,
            layers: true,
            include_hidden: true,
            manifest: None,
            component: None,
            component_path: "/".into(),
            nested: false,
            text_padding: 0.25,
        })
        .unwrap();
        let file = report
            .layer_details
            .iter()
            .find(|l| l.layer == "img_clip")
            .map(|l| l.file.clone())
            .expect("clipped layer");
        let img = image::open(root.join("assets/Test/psd").join(file))
            .unwrap()
            .to_rgba8();
        let left = img.get_pixel(0, 0)[3];
        assert!((120..=136).contains(&left), "left alpha={left}");
        assert_eq!(img.get_pixel(7, 0)[3], 0);
    }

    #[test]
    fn psd_clipping_layer_hides_with_hidden_base() {
        let root = project("clipping-hidden-base");
        let psd = root.join("clipping-hidden-base.psd");
        let mut base = tree_image("img_base", 0.0, 0.0, 8.0, 8.0);
        base.hidden = Some(true);
        let mut clip = tree_image("img_clip", 0.0, 0.0, 8.0, 8.0);
        clip.clipping = Some(true);
        write_tree_psd(&psd, vec![base, clip], 8.0, 8.0);

        let hidden = import_psd(&PsdRequest {
            project: root.clone(),
            package: "Test".into(),
            source: psd.clone(),
            path: "/psd/".into(),
            prefix: "hidden".into(),
            flatten: false,
            layers: true,
            include_hidden: false,
            manifest: None,
            component: None,
            component_path: "/".into(),
            nested: false,
            text_padding: 0.25,
        })
        .unwrap();
        assert!(hidden.layers.is_empty(), "隐藏基底时被裁剪层也不应导出");

        let all = import_psd(&PsdRequest {
            project: root,
            package: "Test".into(),
            source: psd,
            path: "/psd/".into(),
            prefix: "all".into(),
            flatten: false,
            layers: true,
            include_hidden: true,
            manifest: None,
            component: None,
            component_path: "/".into(),
            nested: false,
            text_padding: 0.25,
        })
        .unwrap();
        assert_eq!(all.layers.len(), 2);
    }

    #[test]
    fn psd_text_underline_is_preserved() {
        let root = project("underline");
        let psd = root.join("underline.psd");
        let mut text = tree_text("txt_underline", "UNDER", 0.0, 0.0, 80.0, 24.0, 20.0);
        let style = text
            .additional_info
            .text
            .as_mut()
            .unwrap()
            .style
            .as_mut()
            .unwrap();
        style.underline = Some(true);
        style.strikethrough = Some(true);
        style.tracking = Some(100.0);
        style.auto_leading = Some(false);
        style.leading = Some(30.0);
        style.stroke_flag = Some(true);
        style.stroke_color = Some(ag_psd::psd::Color::Rgb(ag_psd::psd::Rgb {
            r: 255.0,
            g: 0.0,
            b: 0.0,
        }));
        style.outline_width = Some(2.0);
        write_tree_psd(&psd, vec![text], 80.0, 24.0);
        import_psd(&PsdRequest {
            project: root.clone(),
            package: "Test".into(),
            source: psd,
            path: "/psd/".into(),
            prefix: "demo".into(),
            flatten: false,
            layers: true,
            include_hidden: false,
            manifest: None,
            component: Some("Home.xml".into()),
            component_path: "/".into(),
            nested: false,
            text_padding: 0.25,
        })
        .unwrap();
        let home = std::fs::read_to_string(root.join("assets/Test/Home.xml")).unwrap();
        assert!(home.contains("underline=\"true\""), "{home}");
        assert!(home.contains("strikethrough=\"true\""), "{home}");
        // font 20 × tracking 100/1000 = 2px；leading 30 - 25 + 1 = 6
        assert!(home.contains("letterSpacing=\"2\""), "{home}");
        assert!(home.contains("leading=\"6\""), "{home}");
        assert!(home.contains("strokeColor=\"#ff0000\""), "{home}");
        assert!(home.contains("strokeSize=\"2\""), "{home}");
        assert!(home.contains("text=\"UNDER\""), "{home}");
    }

    #[test]
    fn psd_text_uses_group_opacity_and_hidden() {
        let root = project("text-group-opacity");
        let psd = root.join("text-group-opacity.psd");
        let mut group = tree_group(
            "Group",
            vec![tree_text("txt_half", "HALF", 0.0, 0.0, 40.0, 20.0, 20.0)],
        );
        group.opacity = Some(0.5);
        write_tree_psd(&psd, vec![group], 40.0, 20.0);
        import_psd(&PsdRequest {
            project: root.clone(),
            package: "Test".into(),
            source: psd.clone(),
            path: "/psd/".into(),
            prefix: "demo".into(),
            flatten: false,
            layers: true,
            include_hidden: false,
            manifest: None,
            component: Some("Home.xml".into()),
            component_path: "/".into(),
            nested: false,
            text_padding: 0.25,
        })
        .unwrap();
        let home = std::fs::read_to_string(root.join("assets/Test/Home.xml")).unwrap();
        assert!(home.contains("alpha=\"0.5"), "{home}");
        assert!(home.contains("text=\"HALF\""), "{home}");

        let hidden_root = project("text-hidden-group");
        let hidden_psd = hidden_root.join("text-hidden-group.psd");
        let mut group = tree_group(
            "HiddenGroup",
            vec![tree_text(
                "txt_hidden",
                "HIDDEN",
                0.0,
                0.0,
                40.0,
                20.0,
                20.0,
            )],
        );
        group.hidden = Some(true);
        write_tree_psd(&hidden_psd, vec![group], 40.0, 20.0);
        let hidden = import_psd(&PsdRequest {
            project: hidden_root.clone(),
            package: "Test".into(),
            source: hidden_psd.clone(),
            path: "/psd/".into(),
            prefix: "demo".into(),
            flatten: false,
            layers: true,
            include_hidden: false,
            manifest: None,
            component: None,
            component_path: "/".into(),
            nested: false,
            text_padding: 0.25,
        })
        .unwrap();
        assert!(hidden.texts.is_empty(), "隐藏组文本不应导入");
        let shown = import_psd(&PsdRequest {
            project: hidden_root,
            package: "Test".into(),
            source: hidden_psd,
            path: "/psd/".into(),
            prefix: "demo".into(),
            flatten: false,
            layers: true,
            include_hidden: true,
            manifest: None,
            component: None,
            component_path: "/".into(),
            nested: false,
            text_padding: 0.25,
        })
        .unwrap();
        assert_eq!(shown.texts.len(), 1);
    }

    #[test]
    fn psd_hidden_layer_is_skipped_unless_include_hidden() {
        let root = project("hidden-layer");
        let psd = root.join("hidden-layer.psd");
        let mut hidden = tree_image("img_hidden", 0.0, 0.0, 8.0, 8.0);
        hidden.hidden = Some(true);
        write_tree_psd(
            &psd,
            vec![tree_image("img_visible", 0.0, 0.0, 8.0, 8.0), hidden],
            8.0,
            8.0,
        );

        let visible = import_psd(&PsdRequest {
            project: root.clone(),
            package: "Test".into(),
            source: psd.clone(),
            path: "/psd/".into(),
            prefix: "vis".into(),
            flatten: false,
            layers: true,
            include_hidden: false,
            manifest: None,
            component: None,
            component_path: "/".into(),
            nested: false,
            text_padding: 0.25,
        })
        .unwrap();
        assert_eq!(visible.layers.len(), 1);
        assert_eq!(visible.layer_details[0].layer, "img_visible");

        let all = import_psd(&PsdRequest {
            project: root,
            package: "Test".into(),
            source: psd,
            path: "/psd/".into(),
            prefix: "all".into(),
            flatten: false,
            layers: true,
            include_hidden: true,
            manifest: None,
            component: None,
            component_path: "/".into(),
            nested: false,
            text_padding: 0.25,
        })
        .unwrap();
        assert_eq!(all.layers.len(), 2);
    }

    #[test]
    fn psd_hidden_group_is_skipped_unless_include_hidden() {
        let root = project("hidden-group");
        let psd = root.join("hidden-group.psd");
        let mut group = tree_group(
            "HiddenGroup",
            vec![tree_image("img_hidden", 0.0, 0.0, 8.0, 8.0)],
        );
        group.hidden = Some(true);
        write_tree_psd(&psd, vec![group], 8.0, 8.0);

        let hidden = import_psd(&PsdRequest {
            project: root.clone(),
            package: "Test".into(),
            source: psd.clone(),
            path: "/psd/".into(),
            prefix: "demo".into(),
            flatten: false,
            layers: true,
            include_hidden: false,
            manifest: None,
            component: None,
            component_path: "/".into(),
            nested: false,
            text_padding: 0.25,
        })
        .unwrap();
        assert!(hidden.layers.is_empty(), "隐藏组不应导出");
        assert!(!root.join("assets/Test/psd/demo_img_hidden.png").exists());

        let shown = import_psd(&PsdRequest {
            project: root,
            package: "Test".into(),
            source: psd,
            path: "/psd/".into(),
            prefix: "demo".into(),
            flatten: false,
            layers: true,
            include_hidden: true,
            manifest: None,
            component: None,
            component_path: "/".into(),
            nested: false,
            text_padding: 0.25,
        })
        .unwrap();
        assert_eq!(shown.layers.len(), 1);
    }

    #[test]
    fn psd_layer_annotations_register_nine_grid_and_gear_color() {
        let root = project("annotations");
        let psd = root.join("annotations.psd");
        write_synthetic_psd(
            &psd,
            "img_bg@9grid(2,2,4,4)@gearColor(controller=state; pages=0,1; values=#ffffff|#000000)",
        );
        let report = import_psd(&PsdRequest {
            project: root.clone(),
            package: "Test".into(),
            source: psd,
            path: "/psd/".into(),
            prefix: "demo".into(),
            flatten: false,
            layers: true,
            include_hidden: true,
            manifest: None,
            component: Some("Home.xml".into()),
            component_path: "/".into(),
            nested: false,
            text_padding: 0.25,
        })
        .unwrap();
        assert_eq!(report.layer_details[0].layer, "img_bg");
        assert_eq!(
            report.layer_details[0].nine_grid.as_deref(),
            Some("2,2,4,4")
        );

        let pkg = std::fs::read_to_string(root.join("assets/Test/package.xml")).unwrap();
        assert!(pkg.contains("name=\"demo_img_bg.png\""), "{pkg}");
        assert!(pkg.contains("scale=\"9grid\""), "{pkg}");
        assert!(pkg.contains("scale9grid=\"2,2,4,4\""), "{pkg}");
        assert!(!pkg.contains("@9grid"), "注解不应进资源名：{pkg}");

        let comp = std::fs::read_to_string(root.join("assets/Test/Home.xml")).unwrap();
        assert!(comp.contains("name=\"demo_img_bg\""), "{comp}");
        assert!(
            comp.contains(
                "<gearColor controller=\"state\" pages=\"0,1\" values=\"#ffffff|#000000\"/>"
            ),
            "{comp}"
        );
        let rel = comp.find("<relation").unwrap();
        let gear = comp.find("<gearColor").unwrap();
        assert!(gear < rel, "gearColor 应在 relation 之前：{comp}");
        fgui_xml::parse(&comp).unwrap();
    }

    #[test]
    fn psd_flatten_and_layers() {
        let psd =
            PathBuf::from("D:/ai-work/fgui-agent/tools/fgui/examples/input/design-example.psd");
        if !psd.is_file() {
            eprintln!("SKIP: 缺少 PSD 夹具");
            return;
        }
        let root = project("fixture");
        let r = import_psd(&PsdRequest {
            project: root.clone(),
            package: "Test".into(),
            source: psd,
            path: "/psd/".into(),
            prefix: "home".into(),
            flatten: true,
            layers: true,
            include_hidden: true,
            manifest: Some(root.join("manifest.json")),
            component: Some("Home.xml".into()),
            component_path: "/".into(),
            nested: true,
            text_padding: 0.25,
        })
        .unwrap();
        assert_eq!(r.canvas, [320, 480]);
        assert!(r.flatten.is_some());
        assert!(!r.layers.is_empty());
        let xml = std::fs::read_to_string(root.join("assets/Test/package.xml")).unwrap();
        assert!(xml.contains("<image "));
        assert!(root.join("manifest.json").is_file());
        assert!(root.join("assets/Test/Home.xml").is_file());
        let comp = std::fs::read_to_string(root.join("assets/Test/Home.xml")).unwrap();
        assert!(comp.contains("<component "));
        assert!(comp.contains("<displayList>"));
        fgui_xml::parse(&comp).unwrap();
    }
    #[test]
    fn psd_nested_groups_generate_child_components() {
        let psd = PathBuf::from("D:/ai-work/fgui-agent/example/art/psd/Home/Home.psd");
        if !psd.is_file() {
            eprintln!("SKIP: 缺少 PSD group 夹具");
            return;
        }
        let root = project("groups");
        import_psd(&PsdRequest {
            project: root.clone(),
            package: "Test".into(),
            source: psd,
            path: "/psd/".into(),
            prefix: "home".into(),
            flatten: true,
            layers: true,
            include_hidden: true,
            manifest: None,
            component: Some("Home.xml".into()),
            component_path: "/".into(),
            nested: true,
            text_padding: 0.25,
        })
        .unwrap();
        let comp = std::fs::read_to_string(root.join("assets/Test/Home.xml")).unwrap();
        assert!(comp.contains("<component "));
        let xml = std::fs::read_to_string(root.join("assets/Test/package.xml")).unwrap();
        assert!(xml.matches("<component ").count() >= 2);
        assert!(std::fs::read_dir(root.join("assets/Test"))
            .unwrap()
            .filter_map(|e| e.ok())
            .any(
                |e| e.path().extension().and_then(|s| s.to_str()) == Some("xml")
                    && e.file_name().to_string_lossy().ends_with("Com.xml")
            ));
    }

    #[test]
    fn psd_state_cases_generate_controller_and_gears() {
        let psd = PathBuf::from("D:/ai-work/fgui-agent/example/art/psd/Login/Login.psd");
        if !psd.is_file() {
            eprintln!("SKIP: 缺少 PSD @State 夹具");
            return;
        }
        let root = project("states");
        import_psd(&PsdRequest {
            project: root.clone(),
            package: "Test".into(),
            source: psd,
            path: "/psd/".into(),
            prefix: "login".into(),
            flatten: false,
            layers: true,
            include_hidden: true,
            manifest: None,
            component: Some("Login.xml".into()),
            component_path: "/".into(),
            nested: true,
            text_padding: 0.25,
        })
        .unwrap();
        let dir = root.join("assets/Test");
        let state = std::fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("xml"))
            .find_map(|p| {
                let t = std::fs::read_to_string(&p).ok()?;
                if t.contains("name=\"loginType\"") {
                    Some(t)
                } else {
                    None
                }
            })
            .expect("找不到 loginType 控制器组件");
        assert!(state.contains("<controller name=\"loginType\" pages=\"0,account,1,sms\""));
        assert!(state.contains("<gearDisplay controller=\"loginType\" pages=\"0\"/>"));
        assert!(state.contains("<gearDisplay controller=\"loginType\" pages=\"1\"/>"));
        assert!(state.contains("<displayList>"));
        fgui_xml::parse(&state).unwrap();
        let view = std::fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("xml"))
            .find_map(|p| {
                let t = std::fs::read_to_string(&p).ok()?;
                if t.contains("name=\"view\"") {
                    Some(t)
                } else {
                    None
                }
            })
            .expect("找不到 view 控制器组件");
        assert!(
            view.contains(
                "<controller name=\"view\" pages=\"0,loading,1,main,2,serverList,3,loggingIn\""
            ),
            "{view}"
        );
        // psd.layers() 自顶向下；输出必须底→顶：背景 → 顶栏 → 面板 → 状态层。
        let view_root = std::fs::read_to_string(dir.join("LoginView.xml")).unwrap();
        let bg = view_root.find("login_img_bg").unwrap();
        let topbar = view_root.find("@Component(TopBar)").unwrap();
        let panel = view_root.find("@Panel(LoginPanel)").unwrap();
        let state_layer = view_root.find("@State(view)").unwrap();
        assert!(
            bg < topbar && topbar < panel && panel < state_layer,
            "{view_root}"
        );
        let list = std::fs::read_to_string(dir.join("ServerListCom.xml")).unwrap();
        assert!(list.contains("<list "));
        assert!(list.contains("defaultItem=\"ui://"));
        assert!(list.contains("<component "));
        assert!(dir.join("ServerItemCom.xml").is_file());
        assert!(dir.join("ServerDialogPopup.xml").is_file());
        assert!(dir.join("BtnOkCom.xml").is_file());
        // FGUI 没有 Panel/Dialog 扩展；@Panel/@Dialog 只是子组件边界。
        for name in ["ServerDialogPopup.xml", "LoginPanelCom.xml"] {
            let text = std::fs::read_to_string(dir.join(name)).unwrap();
            assert!(
                !text.contains("extention="),
                "{name} 不应写不存在的扩展：{text}"
            );
        }
        let btn = std::fs::read_to_string(dir.join("BtnOkCom.xml")).unwrap();
        assert!(btn.contains("进入"));
        let topbar = std::fs::read_to_string(dir.join("TopBarCom.xml")).unwrap();
        assert!(topbar.contains("<text "));
        assert!(topbar.contains("text=\"登录\""));
        let bg = topbar.find("login_img_topbar_bg").unwrap();
        let title = topbar.find("txt_title").unwrap();
        let back = topbar.find("BtnBackCom.xml").unwrap();
        assert!(
            bg < title && title < back,
            "嵌套文本未按 index 混排：{topbar}"
        );
    }

    #[test]
    fn psd_non_txt_prefixed_text_layer_is_text_not_button() {
        let psd = PathBuf::from("D:/ai-work/psd2ccui/design/Login/Login.psd");
        if !psd.is_file() {
            eprintln!("SKIP: 缺少真实 PSD 文本夹具");
            return;
        }
        let root = project("real-text");
        import_psd(&PsdRequest {
            project: root.clone(),
            package: "Test".into(),
            source: psd,
            path: "/psd/".into(),
            prefix: "login".into(),
            flatten: false,
            layers: true,
            include_hidden: true,
            manifest: None,
            component: Some("Root.xml".into()),
            component_path: "/".into(),
            nested: true,
            text_padding: 0.25,
        })
        .unwrap();
        let dir = root.join("assets/Test");
        assert!(!dir.join("BtnRegisterCom.xml").exists());
        assert!(!dir.join("BtnForgetCom.xml").exists());
        let panel = std::fs::read_to_string(dir.join("LoginPanelCom.xml")).unwrap();
        assert!(panel.contains("name=\"btn_register\""), "{panel}");
        assert!(panel.contains("name=\"btn_forget\""), "{panel}");
        assert!(panel.contains("text=\"注册账号\""), "{panel}");
        let pkg = std::fs::read_to_string(dir.join("package.xml")).unwrap();
        assert!(!pkg.contains("login_btn_register.png"), "{pkg}");
        assert!(!pkg.contains("login_btn_forget.png"), "{pkg}");

        // 真实 PSD 的紧 bbox 会被外扩，避免 autoSize=none 横向裁剪。
        let back = std::fs::read_to_string(dir.join("BtnBackCom.xml")).unwrap();
        let doc = fgui_xml::parse(&back).unwrap();
        let title = doc
            .root
            .elems()
            .flat_map(|e| e.elems())
            .find(|e| e.attr("name") == Some("txt_back_icon"))
            .expect("button title");
        let width: i32 = title
            .attr("size")
            .unwrap()
            .split(',')
            .next()
            .unwrap()
            .parse()
            .unwrap();
        assert!(width > 14, "title 未外扩：{back}");
        assert_eq!(title.attr("singleLine"), Some("true"));
    }

    #[test]
    fn psd_layer_opacity_is_applied_to_exported_png() {
        use ag_psd::psd::{ColorMode, Layer, PixelData, Psd, WriteOptions};
        let root = project("opacity");
        let psd = root.join("opacity.psd");
        let mut data = vec![0u8; 8 * 8 * 4];
        for px in data.as_chunks_mut::<4>().0 {
            px.copy_from_slice(&[255, 255, 255, 255]);
        }
        let mut layer = Layer::default();
        layer.additional_info.name = Some("img_half".into());
        layer.left = Some(0.0);
        layer.top = Some(0.0);
        layer.right = Some(8.0);
        layer.bottom = Some(8.0);
        layer.opacity = Some(0.5);
        layer.image_data = Some(PixelData {
            width: 8,
            height: 8,
            data,
        });
        let doc = Psd {
            width: 8.0,
            height: 8.0,
            color_mode: Some(ColorMode::Rgb),
            bits_per_channel: Some(8.0),
            children: Some(vec![layer]),
            ..Default::default()
        };
        std::fs::write(&psd, ag_psd::write_psd(&doc, &WriteOptions::default())).unwrap();

        let report = import_psd(&PsdRequest {
            project: root.clone(),
            package: "Test".into(),
            source: psd,
            path: "/psd/".into(),
            prefix: "demo".into(),
            flatten: false,
            layers: true,
            include_hidden: true,
            manifest: None,
            component: None,
            component_path: "/".into(),
            nested: false,
            text_padding: 0.25,
        })
        .unwrap();
        let file = root
            .join("assets/Test/psd")
            .join(&report.layer_details[0].file);
        let img = image::open(&file).unwrap().to_rgba8();
        let alpha = img.get_pixel(0, 0)[3];
        assert!((120..=136).contains(&alpha), "alpha={alpha}");
    }

    #[test]
    fn psd_flat_promotes_buttons() {
        let psd = PathBuf::from("D:/ai-work/fgui-agent/example/art/psd/Login/Login.psd");
        if !psd.is_file() {
            eprintln!("SKIP: 缺少 PSD button 夹具");
            return;
        }
        let root = project("buttons");
        import_psd(&PsdRequest {
            project: root.clone(),
            package: "Test".into(),
            source: psd,
            path: "/psd/".into(),
            prefix: "login".into(),
            flatten: false,
            layers: true,
            include_hidden: true,
            manifest: None,
            component: Some("Login.xml".into()),
            component_path: "/".into(),
            nested: false,
            text_padding: 0.25,
        })
        .unwrap();
        let dir = root.join("assets/Test");
        assert!(dir.join("BtnOkCom.xml").is_file());
        let btn = std::fs::read_to_string(dir.join("BtnOkCom.xml")).unwrap();
        assert!(btn.contains("进入"));
        let button = std::fs::read_to_string(dir.join("BtnOkCom.xml")).unwrap();
        assert!(button.contains("extention="));
        assert!(button.contains("<Button/>"));
        assert!(button.contains("进入"));
        let login = std::fs::read_to_string(dir.join("Login.xml")).unwrap();
        assert!(login.contains("BtnOkCom.xml"));
        assert!(!login.contains("txt_ok"));
        let bg = login.find("login_img_bg").unwrap();
        let button = login.find("BtnLoginCom.xml").unwrap();
        assert!(bg < button, "扁平模式背景应在按钮之前：{login}");
    }
}
