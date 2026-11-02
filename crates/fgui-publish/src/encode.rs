//! 发布包编码器：把 [`crate::decode::Package`] 写回 `*_fui.bytes`。
//!
//! 与解码器严格对称，且**不复制**原文件的块布局：块偏移、`nextRel`、
//! 字符串索引表全部按写入过程重新计算。因此「解码 → 编码」得到 0 差异
//! 就同时证明了：
//!
//! 1. 每个字段的类型/宽度/顺序正确（否则块长度会对不上）；
//! 2. 字符串表的内容与**首次出现顺序**正确（官方写入器就是这么做的）；
//! 3. `nextRel` 的"相对谁"语义正确（它是"读完该字段后的位置"到"下一条起点"的差）。

use crate::decode::{Item, Mark, Package, Scale, Sprite};
use crate::Error;
use std::collections::HashMap;

struct W {
    buf: Vec<u8>,
}

impl W {
    fn new() -> Self {
        W { buf: Vec::new() }
    }

    fn u8(&mut self, v: u8) {
        self.buf.push(v);
    }

    fn bool(&mut self, v: bool) {
        self.u8(if v { 1 } else { 0 });
    }

    fn u16(&mut self, v: u16) {
        self.buf.extend_from_slice(&v.to_be_bytes());
    }

    fn i16(&mut self, v: i16) {
        self.buf.extend_from_slice(&v.to_be_bytes());
    }

    fn i32(&mut self, v: i32) {
        self.buf.extend_from_slice(&v.to_be_bytes());
    }

    fn u32(&mut self, v: u32) {
        self.buf.extend_from_slice(&v.to_be_bytes());
    }

    fn f32(&mut self, v: f32) {
        self.u32(v.to_bits());
    }

    /// 裸 UTF：u16 长度 + utf8
    fn utf(&mut self, v: &str) {
        self.u16(v.len() as u16);
        self.buf.extend_from_slice(v.as_bytes());
    }

    fn raw(&mut self, v: &[u8]) {
        self.buf.extend_from_slice(v);
    }

    fn len(&self) -> usize {
        self.buf.len()
    }
}

/// 字符串索引表：与官方 `ByteBuffer.writeS` 一致——按首次出现顺序分配下标。
#[derive(Default)]
struct StrTab<'a> {
    map: HashMap<String, u16>,
    list: Vec<String>,
    /// 逐字节回写模式：直接照抄原文件里 S 字段的 u16 下标序列。
    ///
    /// 官方写入器用 `writeSEx(s, noCache)` 会故意写重复表项（Basic 5 条、
    /// Builder 631 条），因此"按字符串反查下标"无法复现原字节；回写模式
    /// 直接复用解码时记录的下标序列。
    raw: Option<&'a [u16]>,
    cursor: usize,
}

impl<'a> StrTab<'a> {
    fn new() -> Self {
        StrTab::default()
    }

    fn preserving(raw: &'a [u16]) -> Self {
        StrTab {
            raw: Some(raw),
            ..Default::default()
        }
    }

    /// 返回要写入的 u16 索引：null→65534，空串→65533，其余→表内下标。
    fn intern(&mut self, v: &Option<String>) -> Result<u16, Error> {
        match v {
            None => Ok(65534),
            Some(s) if s.is_empty() => Ok(65533),
            Some(s) => {
                if let Some(i) = self.map.get(s) {
                    return Ok(*i);
                }
                let i = self.list.len();
                if i >= 65533 {
                    return Err(Error::Format(format!("字符串表超过 65533 条（{s}）")));
                }
                self.list.push(s.clone());
                self.map.insert(s.clone(), i as u16);
                Ok(i as u16)
            }
        }
    }

    fn s(&mut self, w: &mut W, v: &Option<String>) -> Result<(), Error> {
        if let Some(raw) = self.raw {
            let i = *raw
                .get(self.cursor)
                .ok_or_else(|| Error::Format("回写模式下字符串下标序列不够长".into()))?;
            self.cursor += 1;
            w.u16(i);
            return Ok(());
        }
        let i = self.intern(v)?;
        w.u16(i);
        Ok(())
    }
}

fn encode_item(it: &Item, ver2: bool, tab: &mut StrTab<'_>) -> Result<Vec<u8>, Error> {
    let mut w = W::new();
    w.u8(it.type_id);
    tab.s(&mut w, &it.id)?;
    tab.s(&mut w, &it.name)?;
    tab.s(&mut w, &it.path)?;
    tab.s(&mut w, &it.file)?;
    w.bool(it.exported);
    w.i32(it.width);
    w.i32(it.height);
    match it.type_id {
        0 => {
            match &it.scale {
                Scale::None => w.u8(0),
                Scale::Grid { rect, tile } => {
                    w.u8(1);
                    for v in rect {
                        w.i32(*v);
                    }
                    w.i32(*tile);
                }
                Scale::Tile => w.u8(2),
            }
            w.bool(it.smoothing);
        }
        1 => {
            w.bool(it.smoothing);
            w.i32(it.raw_data.len() as i32);
            w.raw(&it.raw_data);
        }
        5 => {
            w.i32(it.raw_data.len() as i32);
            w.raw(&it.raw_data);
        }
        3 => {
            w.u8(it.extension);
            w.i32(it.raw_data.len() as i32);
            w.raw(&it.raw_data);
        }
        9 | 10 => {
            let (x, y) = it.skeleton.unwrap_or((0.0, 0.0));
            w.f32(x);
            w.f32(y);
        }
        _ => {}
    }
    if ver2 {
        tab.s(&mut w, &it.branch)?;
        w.u8(it.branches.len() as u8);
        for b in &it.branches {
            tab.s(&mut w, b)?;
        }
        w.u8(it.high_res.len() as u8);
        for h in &it.high_res {
            tab.s(&mut w, h)?;
        }
    }
    Ok(w.buf)
}

fn encode_sprite(sp: &Sprite, ver2: bool, tab: &mut StrTab<'_>) -> Result<Vec<u8>, Error> {
    let mut w = W::new();
    tab.s(&mut w, &sp.sprite_id)?;
    tab.s(&mut w, &sp.atlas_id)?;
    for v in sp.rect {
        w.i32(v);
    }
    w.bool(sp.rotated);
    if ver2 {
        match sp.offset {
            Some(o) => {
                w.bool(true);
                for v in o {
                    w.i32(v);
                }
            }
            None => w.bool(false),
        }
    }
    Ok(w.buf)
}

/// 把内存模型编码成 `*_fui.bytes`。
///
/// 字符串表按写入顺序重新 intern（官方行为）。若原文件的表里有 `writeSEx`
/// 造成的重复项，`encode()` 会产出更短但语义等价的表；要逐字节还原请用
/// [`encode_preserving`]。
pub fn encode(pkg: &Package) -> Result<Vec<u8>, Error> {
    encode_with(pkg, false)
}

/// 逐字节回写：字符串下标照抄原文件（[`Package::s_indices`]），表也原样写回。
///
/// 这是「容器层正确性」的证明器：块偏移、`nextRel`、计数、类型专属字段
/// 全部重新计算；只有字符串下标与不透明 rawData 复用原值。
pub fn encode_preserving(pkg: &Package) -> Result<Vec<u8>, Error> {
    encode_with(pkg, true)
}

fn encode_with(pkg: &Package, preserve: bool) -> Result<Vec<u8>, Error> {
    let ver2 = pkg.version >= 2;
    let seg_count = pkg.seg_count.max(1);

    let mut tab = if preserve {
        StrTab::preserving(&pkg.s_indices)
    } else {
        StrTab::new()
    };
    let mut blocks: Vec<Option<Vec<u8>>> = vec![None; seg_count as usize];

    // block0：依赖 + 分支
    {
        let mut w = W::new();
        w.i16(pkg.dependencies.len() as i16);
        for dep in &pkg.dependencies {
            tab.s(&mut w, &dep.id)?;
            tab.s(&mut w, &dep.name)?;
        }
        if ver2 {
            w.i16(pkg.branches.len() as i16);
            for b in &pkg.branches {
                tab.s(&mut w, b)?;
            }
        }
        blocks[0] = Some(w.buf);
    }

    // block1：资源项（nextRel 相对"读完 nextRel 后的位置"）
    {
        let mut w = W::new();
        w.i16(pkg.items.len() as i16);
        for it in &pkg.items {
            let body = encode_item(it, ver2, &mut tab)?;
            if body.len() > i32::MAX as usize {
                return Err(Error::Format("单项过大".into()));
            }
            w.i32(body.len() as i32);
            w.raw(&body);
        }
        blocks[1] = Some(w.buf);
    }

    // block2：图集切片（nextRel 是 u16）
    {
        let mut w = W::new();
        w.i16(pkg.sprites.len() as i16);
        for sp in &pkg.sprites {
            let body = encode_sprite(sp, ver2, &mut tab)?;
            if body.len() > u16::MAX as usize {
                return Err(Error::Format("单个切片记录过大".into()));
            }
            w.u16(body.len() as u16);
            w.raw(&body);
        }
        blocks[2] = Some(w.buf);
    }

    // block3：像素命中（原样写回；其中若含新字符串不会被加入索引表，官方不产生此块）
    if let Some(raw) = &pkg.hit_test_raw {
        if seg_count > 3 {
            blocks[3] = Some(raw.clone());
        }
    }

    // 原文件里"块偏移非 0"就意味着该块存在（哪怕是 0 条），编码要保形。
    let had_block = |i: usize| pkg.block_offsets.get(i).copied().unwrap_or(0) != 0;

    // block4：字符串表（必须在 0/1/2 之后写，因为索引表就是它们首次出现的顺序）
    if preserve {
        if !pkg.strings.is_empty() || had_block(4) {
            let mut w = W::new();
            w.i32(pkg.strings.len() as i32);
            for s in &pkg.strings {
                w.utf(s);
            }
            blocks[4] = Some(w.buf);
        }
    } else if !tab.list.is_empty() || had_block(4) {
        let mut w = W::new();
        w.i32(tab.list.len() as i32);
        for s in &tab.list {
            w.utf(s);
        }
        blocks[4] = Some(w.buf);
    }

    // block5：自定义字符串
    if seg_count > 5 && (!pkg.custom_strings.is_empty() || had_block(5)) {
        let mut w = W::new();
        w.i32(pkg.custom_strings.len() as i32);
        for (idx, s) in &pkg.custom_strings {
            w.u16(*idx);
            w.i32(s.len() as i32);
            w.raw(s.as_bytes());
        }
        blocks[5] = Some(w.buf);
    }

    // 头部
    let mut head = W::new();
    head.u32(crate::MAGIC);
    head.i32(pkg.version);
    head.bool(false); // compressed：下面按需压缩 body
    head.utf(&pkg.id);
    head.utf(&pkg.name);
    let reserved = &pkg.reserved;
    let mut rz = [0u8; 20];
    for (i, b) in reserved.iter().take(20).enumerate() {
        rz[i] = *b;
    }
    head.raw(&rz);
    let index_pos = head.len();

    // 索引表 + 块（块按 index 升序紧排，偏移相对 index_pos）
    let table_len = 2 + seg_count as usize * if pkg.use_short_offsets { 2 } else { 4 };
    let mut offsets = vec![0u32; seg_count as usize];
    let mut cursor = index_pos + table_len;
    for (i, b) in blocks.iter().enumerate() {
        if let Some(b) = b {
            offsets[i] = (cursor - index_pos) as u32;
            cursor += b.len();
        }
    }

    let mut out = head.buf;
    let mut idx = W::new();
    idx.u8(seg_count);
    idx.bool(pkg.use_short_offsets);
    for o in &offsets {
        if pkg.use_short_offsets {
            if *o > u16::MAX as u32 {
                return Err(Error::Format("块偏移超出 u16".into()));
            }
            idx.u16(*o as u16);
        } else {
            idx.u32(*o);
        }
    }
    out.extend_from_slice(&idx.buf);
    for b in blocks.into_iter().flatten() {
        out.extend_from_slice(&b);
    }

    if pkg.compressed {
        use flate2::write::DeflateEncoder;
        use std::io::Write;
        // 官方 compressed=1 的 body 是 raw DEFLATE（deflateRaw_1），不带 zlib 头。
        let mut e = DeflateEncoder::new(Vec::new(), flate2::Compression::default());
        e.write_all(&out[index_pos..])
            .map_err(|e| Error::Io(e.to_string()))?;
        let body = e.finish().map_err(|e| Error::Io(e.to_string()))?;
        out.truncate(index_pos);
        out.extend_from_slice(&body);
        out[8] = 1; // compressed 标志位：magic(4) + version(4) 之后
    }

    Ok(out)
}

/// 把结构归因表排好序，便于做「差异落在哪个字段」。
pub fn sorted_marks(marks: &[Mark]) -> Vec<&Mark> {
    let mut v: Vec<&Mark> = marks.iter().collect();
    v.sort_by_key(|m| (m.start, m.end));
    v
}
