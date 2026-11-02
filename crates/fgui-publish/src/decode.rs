//! `*_fui.bytes` 的**无损**解码器。
//!
//! 与 `crate::parse`（只投影出"对照校验"需要的字段）不同，这里的模型保留
//! 每一个字节的语义，因而可以被 [`crate::encode`] 原样写回（往返 0 差异）。
//!
//! 字节布局权威来自官方运行时 `UIPackage.loadPackage`（cocos 版
//! `fairygui.mjs` 与 web 版 `UIPackage.js` 一致）以及 `ByteBuffer`
//! 的 `readS/readString/readBuffer/seek` 语义（大端、字符串走索引表）。
//!
//! ```text
//! u32 magic "FGUI" | i32 version | u8 compressed
//! utf id | utf name | 20 字节保留区
//! indexTablePos:
//!     u8 segCount | u8 useShort | segCount × (u16|u32) 块偏移（相对 indexTablePos）
//!     block0 依赖      i16 cnt + cnt×(S id, S name) [+ ver2: i16 branchCnt + branchCnt×S]
//!     block1 资源项    i16 cnt + cnt×[ i32 nextRel | u8 type | S id | S name | S path
//!                                    | S file | u8 exported | i32 w | i32 h | 按类型字段
//!                                    | ver2: S branch, u8 n + n×S, u8 m + m×S ]
//!     block2 图集切片  i16 cnt + cnt×[ u16 nextRel | S spriteId | S atlasId
//!                                    | i32 x,y,w,h | u8 rotated
//!                                    | ver2: u8 hasOffset [+ i32 x,y,w,h] ]
//!     block3 像素命中  （本编辑器不产生）
//!     block4 字符串表  i32 cnt + cnt×utf
//!     block5 自定义串  i32 cnt + cnt×(u16 index, i32 len, 裸 utf8)
//! ```

use crate::Error;

/// 字符串索引：65534 = null，65533 = 空串，其余是字符串表下标。
const S_NULL: u16 = 65534;
const S_EMPTY: u16 = 65533;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Scale {
    /// scaleOption = 0
    #[default]
    None,
    /// scaleOption = 1：九宫格（rect + tileGridIndice）
    Grid { rect: [i32; 4], tile: i32 },
    /// scaleOption = 2
    Tile,
}

#[derive(Debug, Clone, Default)]
pub struct Item {
    pub type_id: u8,
    pub id: Option<String>,
    pub name: Option<String>,
    pub path: Option<String>,
    pub file: Option<String>,
    pub exported: bool,
    pub width: i32,
    pub height: i32,
    /// 仅 image：缩放方式
    pub scale: Scale,
    /// image / movieclip：平滑
    pub smoothing: bool,
    /// 仅 component：ObjectType 扩展（0 = 普通组件）
    pub extension: u8,
    /// component / movieclip / font 的子缓冲（原样字节，不含 u32 长度前缀）
    pub raw_data: Vec<u8>,
    /// spine / dragonbones 的锚点
    pub skeleton: Option<(f32, f32)>,
    pub branch: Option<String>,
    pub branches: Vec<Option<String>>,
    pub high_res: Vec<Option<String>>,
}

impl Item {
    pub fn new(type_id: u8) -> Self {
        Item {
            type_id,
            width: 0,
            height: 0,
            ..Default::default()
        }
    }

    pub fn is_atlas(&self) -> bool {
        self.type_id == 4
    }

    /// 便于报告的短标签：`component ah2b83 "XButton"`。
    pub fn label(&self) -> String {
        format!(
            "{} {} \"{}\"",
            crate::type_name(self.type_id),
            self.id.as_deref().unwrap_or("-"),
            self.name.as_deref().unwrap_or("-")
        )
    }
}

#[derive(Debug, Clone, Default)]
pub struct Sprite {
    /// 图集里的切片名。图像项用图像 id；movieclip 帧用帧名。
    pub sprite_id: Option<String>,
    /// 图集项的 id（`atlas0` 等）
    pub atlas_id: Option<String>,
    pub rect: [i32; 4],
    pub rotated: bool,
    /// ver2 起：裁剪前的原始尺寸/偏移（trim）
    pub offset: Option<[i32; 4]>,
}

#[derive(Debug, Clone, Default)]
pub struct Dependency {
    pub id: Option<String>,
    pub name: Option<String>,
}

/// 一个连续字节区间，用于「差异落在哪个字段」的归因。
#[derive(Debug, Clone)]
pub struct Mark {
    pub start: usize,
    pub end: usize,
    pub label: String,
}

#[derive(Debug, Clone, Default)]
pub struct Package {
    pub version: i32,
    pub compressed: bool,
    pub id: String,
    pub name: String,
    /// 索引表前的 20 字节保留区（官方全是 0，保留以便原样写回）
    pub reserved: Vec<u8>,
    /// 索引表用 u16 还是 u32 偏移（官方目前恒为 false = u32）
    pub use_short_offsets: bool,
    pub seg_count: u8,
    /// 解码时读到的块偏移（诊断用；编码时总是按实际块大小重算）
    pub block_offsets: Vec<u32>,
    pub dependencies: Vec<Dependency>,
    /// block0 的 ver2 分支表
    pub branches: Vec<Option<String>>,
    pub items: Vec<Item>,
    pub sprites: Vec<Sprite>,
    pub strings: Vec<String>,
    /// block5：覆盖字符串表指定下标
    pub custom_strings: Vec<(u16, String)>,
    /// block3 原始字节（本编辑器不产生，若存在则原样写回）
    pub hit_test_raw: Option<Vec<u8>>,
    /// 所有 `S` 字段的原始 u16 下标，按写入顺序：deps → branches → items → sprites。
    ///
    /// 官方写入器会用 `writeSEx(s, noCache)` 造重复表项，故"字符串→下标"不可逆；
    /// 逐字节回写时直接复用这个序列（见 [`crate::encode::encode_preserving`]）。
    pub s_indices: Vec<u16>,
    /// 结构归因表（解码时记录）
    pub marks: Vec<Mark>,
}

impl Package {
    pub fn item(&self, id: &str) -> Option<&Item> {
        self.items.iter().find(|i| i.id.as_deref() == Some(id))
    }

    pub fn atlases(&self) -> impl Iterator<Item = &Item> {
        self.items.iter().filter(|i| i.is_atlas())
    }

    /// 找到 `[start, end)` 区间所在的 mark（取最小包含区间）。
    pub fn mark_at(&self, pos: usize) -> Option<&Mark> {
        self.marks
            .iter()
            .filter(|m| m.start <= pos && pos < m.end)
            .min_by_key(|m| m.end - m.start)
    }
}

struct Cur<'a> {
    d: &'a [u8],
    p: usize,
    /// 每次 `s()` 读到的原始下标，按读取顺序记录（逐字节回写用）。
    s_rec: Vec<u16>,
}

type Res<T> = std::result::Result<T, Error>;

impl<'a> Cur<'a> {
    fn new(d: &'a [u8]) -> Self {
        Cur {
            d,
            p: 0,
            s_rec: Vec::new(),
        }
    }

    fn need(&self, n: usize) -> Res<()> {
        if self.p + n > self.d.len() {
            return Err(Error::Eof);
        }
        Ok(())
    }

    fn u8(&mut self) -> Res<u8> {
        self.need(1)?;
        let v = self.d[self.p];
        self.p += 1;
        Ok(v)
    }

    fn bool(&mut self) -> Res<bool> {
        Ok(self.u8()? != 0)
    }

    fn u16(&mut self) -> Res<u16> {
        self.need(2)?;
        let v = u16::from_be_bytes([self.d[self.p], self.d[self.p + 1]]);
        self.p += 2;
        Ok(v)
    }

    fn i16(&mut self) -> Res<i16> {
        Ok(self.u16()? as i16)
    }

    fn i32(&mut self) -> Res<i32> {
        self.need(4)?;
        let b = &self.d[self.p..self.p + 4];
        self.p += 4;
        Ok(i32::from_be_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn u32(&mut self) -> Res<u32> {
        Ok(self.i32()? as u32)
    }

    fn f32(&mut self) -> Res<f32> {
        Ok(f32::from_bits(self.u32()?))
    }

    /// 裸 UTF：u16 长度 + utf8
    fn utf(&mut self) -> Res<String> {
        let len = self.u16()? as usize;
        self.need(len)?;
        let s = String::from_utf8_lossy(&self.d[self.p..self.p + len]).into_owned();
        self.p += len;
        Ok(s)
    }

    fn raw(&mut self, n: usize) -> Res<Vec<u8>> {
        self.need(n)?;
        let v = self.d[self.p..self.p + n].to_vec();
        self.p += n;
        Ok(v)
    }

    fn bytes(&mut self) -> Res<Vec<u8>> {
        let n = self.i32()?;
        if n < 0 {
            return Err(Error::Format(format!("负的子缓冲长度 {n}")));
        }
        self.raw(n as usize)
    }

    /// readS：解析字符串索引
    fn s(&mut self, table: &[String]) -> Res<Option<String>> {
        let idx = self.u16()?;
        self.s_rec.push(idx);
        match idx {
            S_NULL => Ok(None),
            S_EMPTY => Ok(Some(String::new())),
            _ => table.get(idx as usize).cloned().map(Some).ok_or_else(|| {
                Error::Format(format!("字符串索引越界：{idx}（表长 {}）", table.len()))
            }),
        }
    }
}

/// 解码一个 `*_fui.bytes`。
pub fn decode(data: &[u8]) -> Res<Package> {
    let mut c = Cur::new(data);
    let mut marks = Vec::new();

    let magic = c.u32()?;
    if magic != crate::MAGIC {
        return Err(Error::Format("magic 不是 FGUI".into()));
    }
    let version = c.i32()?;
    let compressed = c.bool()?;
    let id_at = c.p;
    let id = c.utf()?;
    marks.push(Mark {
        start: id_at,
        end: c.p,
        label: "header.id".into(),
    });
    let name_at = c.p;
    let name = c.utf()?;
    marks.push(Mark {
        start: name_at,
        end: c.p,
        label: "header.name".into(),
    });
    let reserved = c.raw(20)?;
    marks.push(Mark {
        start: c.p - 20,
        end: c.p,
        label: "header.reserved(20)".into(),
    });
    // 以下所有 mark 都先按"body 内相对偏移"记录，最后统一平移到文件绝对偏移。
    let header_marks = marks.len();

    // 压缩包：从 indexTablePos 起整段 zlib，解压后是一个从 0 开始的新缓冲，
    // 因此块偏移都相对 0。
    let body: Vec<u8>;
    let mut c = if compressed {
        use flate2::read::DeflateDecoder;
        use std::io::Read;
        let mut out = Vec::new();
        DeflateDecoder::new(&data[c.p..])
            .read_to_end(&mut out)
            .map_err(|e| Error::Io(format!("zlib: {e}")))?;
        body = out;
        Cur::new(&body)
    } else {
        Cur::new(&data[c.p..])
    };
    let body_base = if compressed {
        0
    } else {
        data.len() - c.d.len()
    };
    marks.push(Mark {
        start: c.p,
        end: c.p,
        label: "indexTable".into(),
    });

    let index_pos = c.p;
    let seg_count = c.u8()?;
    if seg_count > 6 {
        return Err(Error::Format(format!(
            "segCount={seg_count} 超出已知的 6 个块"
        )));
    }
    let use_short_offsets = c.bool()?;
    let mut block_offsets = Vec::with_capacity(seg_count as usize);
    for _ in 0..seg_count {
        block_offsets.push(if use_short_offsets {
            c.u16()? as u32
        } else {
            c.u32()?
        });
    }
    marks.push(Mark {
        start: index_pos,
        end: c.p,
        label: format!("indexTable[{seg_count}] offsets={block_offsets:?}"),
    });

    // 块区间（用于 mark 与诊断）：按偏移排序求相邻边界
    let mut bounds = vec![(0usize, 0usize); seg_count as usize];
    {
        let mut present: Vec<(usize, usize)> = block_offsets
            .iter()
            .enumerate()
            .filter(|(_, o)| **o > 0)
            .map(|(i, o)| (i, index_pos + *o as usize))
            .collect();
        present.sort_by_key(|(_, abs)| *abs);
        for w in 0..present.len() {
            let end = if w + 1 < present.len() {
                present[w + 1].1
            } else {
                c.d.len()
            };
            bounds[present[w].0] = (present[w].1, end);
        }
    }

    let seek = |c: &mut Cur, block: usize| -> Res<bool> {
        if block >= seg_count as usize || block_offsets[block] == 0 {
            return Ok(false);
        }
        c.p = index_pos + block_offsets[block] as usize;
        Ok(true)
    };

    // block4 字符串表
    let mut strings: Vec<String> = Vec::new();
    if seek(&mut c, 4)? {
        let b0 = c.p;
        let cnt = c.i32()?;
        if !(0..=1_000_000).contains(&cnt) {
            return Err(Error::Format(format!("字符串表条目异常：{cnt}")));
        }
        strings.reserve(cnt as usize);
        for i in 0..cnt {
            let at = c.p;
            let s = c.utf()?;
            marks.push(Mark {
                start: at,
                end: c.p,
                label: format!("strings[{i}]"),
            });
            strings.push(s);
        }
        let (bs, _) = bounds[4];
        marks.push(Mark {
            start: bs,
            end: c.p.max(bs),
            label: format!("block4 strings[{cnt}]"),
        });
        let _ = b0;
    }

    // block5 自定义字符串
    let mut custom_strings = Vec::new();
    if seek(&mut c, 5)? {
        let bs = c.p;
        let cnt = c.i32()?;
        for i in 0..cnt.max(0) {
            let at = c.p;
            let idx = c.u16()?;
            let len = c.i32()?;
            if len < 0 {
                return Err(Error::Format("自定义字符串长度为负".into()));
            }
            let v = c.raw(len as usize)?;
            let s = String::from_utf8_lossy(&v).into_owned();
            marks.push(Mark {
                start: at,
                end: c.p,
                label: format!("customStrings[{i}] @{idx}"),
            });
            custom_strings.push((idx, s));
        }
        marks.push(Mark {
            start: bs,
            end: c.p,
            label: "block5 customStrings".into(),
        });
    }
    // 覆盖进字符串表（与运行时一致）
    for (idx, s) in &custom_strings {
        if let Some(slot) = strings.get_mut(*idx as usize) {
            *slot = s.clone();
        }
    }

    // block0 依赖 + 分支
    let mut dependencies = Vec::new();
    let mut branches = Vec::new();
    if seek(&mut c, 0)? {
        let bs = c.p;
        let cnt = c.i16()?;
        for i in 0..cnt.max(0) {
            let at = c.p;
            let dep_id = c.s(&strings)?;
            let dep_name = c.s(&strings)?;
            marks.push(Mark {
                start: at,
                end: c.p,
                label: format!(
                    "deps[{i}] {} -> {}",
                    dep_id.as_deref().unwrap_or("-"),
                    dep_name.as_deref().unwrap_or("-")
                ),
            });
            dependencies.push(Dependency {
                id: dep_id,
                name: dep_name,
            });
        }
        if version >= 2 {
            let cnt = c.i16()?;
            for i in 0..cnt.max(0) {
                let at = c.p;
                let b = c.s(&strings)?;
                marks.push(Mark {
                    start: at,
                    end: c.p,
                    label: format!("block0.branches[{i}]"),
                });
                branches.push(b);
            }
        }
        marks.push(Mark {
            start: bs,
            end: c.p,
            label: "block0 deps".into(),
        });
    }

    // block1 资源项
    let mut items: Vec<Item> = Vec::new();
    if seek(&mut c, 1)? {
        let cnt = c.i16()?;
        for i in 0..cnt.max(0) {
            let at = c.p;
            let next_rel = c.i32()?;
            let next_pos = c.p + next_rel.max(0) as usize;
            let type_id = c.u8()?;
            let mut it = Item::new(type_id);
            it.id = c.s(&strings)?;
            it.name = c.s(&strings)?;
            it.path = c.s(&strings)?;
            it.file = c.s(&strings)?;
            it.exported = c.bool()?;
            it.width = c.i32()?;
            it.height = c.i32()?;
            match type_id {
                0 => {
                    let option = c.u8()?;
                    it.scale = match option {
                        1 => {
                            let rect = [c.i32()?, c.i32()?, c.i32()?, c.i32()?];
                            let tile = c.i32()?;
                            Scale::Grid { rect, tile }
                        }
                        2 => Scale::Tile,
                        _ => Scale::None,
                    };
                    it.smoothing = c.bool()?;
                }
                1 => {
                    it.smoothing = c.bool()?;
                    it.raw_data = c.bytes()?;
                }
                5 => {
                    it.raw_data = c.bytes()?;
                }
                3 => {
                    it.extension = c.u8()?;
                    it.raw_data = c.bytes()?;
                }
                9 | 10 => {
                    it.skeleton = Some((c.f32()?, c.f32()?));
                }
                _ => {}
            }
            if version >= 2 {
                it.branch = c.s(&strings)?;
                let n = c.u8()?;
                for _ in 0..n {
                    it.branches.push(c.s(&strings)?);
                }
                let n = c.u8()?;
                for _ in 0..n {
                    it.high_res.push(c.s(&strings)?);
                }
            }
            marks.push(Mark {
                start: at,
                end: next_pos,
                label: format!("items[{i}] {} raw={}", it.label(), it.raw_data.len()),
            });
            items.push(it);
            c.p = next_pos.min(c.d.len());
        }
        let (bs, _) = bounds[1];
        marks.push(Mark {
            start: bs,
            end: c.p,
            label: format!("block1 items[{cnt}]"),
        });
    }

    // block2 图集切片
    let mut sprites = Vec::new();
    if seek(&mut c, 2)? {
        let bs = c.p;
        let cnt = c.i16()?;
        for i in 0..cnt.max(0) {
            let at = c.p;
            let next_rel = c.u16()? as usize;
            let next_pos = c.p + next_rel;
            let sprite_id = c.s(&strings)?;
            let atlas_id = c.s(&strings)?;
            let rect = [c.i32()?, c.i32()?, c.i32()?, c.i32()?];
            let rotated = c.bool()?;
            let mut offset = None;
            if version >= 2 && c.bool()? {
                offset = Some([c.i32()?, c.i32()?, c.i32()?, c.i32()?]);
            }
            marks.push(Mark {
                start: at,
                end: next_pos,
                label: format!(
                    "sprites[{i}] {} @{} rect={rect:?} rot={rotated}",
                    sprite_id.as_deref().unwrap_or("-"),
                    atlas_id.as_deref().unwrap_or("-")
                ),
            });
            sprites.push(Sprite {
                sprite_id,
                atlas_id,
                rect,
                rotated,
                offset,
            });
            c.p = next_pos.min(c.d.len());
        }
        let _ = bs;
    }

    // block3 像素命中（不解析，原样保留）
    let mut hit_test_raw = None;
    if seek(&mut c, 3)? {
        let (bs, be) = bounds[3];
        hit_test_raw = Some(c.d[bs..be.max(bs)].to_vec());
    }

    // 非压缩包的 mark 之前都是 body 相对偏移，统一平移到文件绝对偏移
    if body_base > 0 {
        for m in &mut marks[header_marks..] {
            m.start += body_base;
            m.end += body_base;
        }
    }
    let s_indices = std::mem::take(&mut c.s_rec);

    Ok(Package {
        version,
        compressed,
        id,
        name,
        reserved,
        use_short_offsets,
        seg_count,
        block_offsets,
        dependencies,
        branches,
        items,
        sprites,
        strings,
        custom_strings,
        hit_test_raw,
        s_indices,
        marks,
    })
}
