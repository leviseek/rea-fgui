//! FairyGUI 发布包（`*_fui.bytes`）读取器。
//!
//! 格式来自官方运行时 `UIPackage.loadPackage` + `ByteBuffer`（大端、字符串走索引表）。
//! [`parse`] 只投影出"对照校验"需要的字段；需要全字段无损读写时用
//! [`decode::decode`] + [`encode::encode`]（往返 0 差异）。

use std::fmt;

pub mod atlas;
pub mod vips;
pub mod decode;
pub mod diff;
pub mod encode;
pub mod rawdata;
pub mod xmlcomponent;
pub mod xmlpkg;

pub use decode::{Item, Mark, Package, Scale, Sprite};

pub const MAGIC: u32 = 0x4647_5549; // "FGUI"

#[derive(Debug)]
pub enum Error {
    Io(String),
    Format(String),
    Eof,
    /// 该能力尚未实现（明确失败，不静默降级）
    Unsupported(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(m) => write!(f, "io: {m}"),
            Error::Format(m) => write!(f, "format: {m}"),
            Error::Eof => write!(f, "unexpected EOF"),
            Error::Unsupported(m) => write!(f, "unsupported: {m}"),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

pub fn type_name(t: u8) -> &'static str {
    match t {
        0 => "image",
        1 => "movieclip",
        2 => "sound",
        3 => "component",
        4 => "atlas",
        5 => "font",
        6 => "swf",
        7 => "misc",
        8 => "unknown",
        9 => "spine",
        10 => "dragonbones",
        _ => "?",
    }
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct PubItem {
    pub type_id: u8,
    pub type_name: String,
    pub id: String,
    pub name: String,
    pub file: Option<String>,
    pub width: i32,
    pub height: i32,
    pub scale9: Option<[i32; 4]>,
    pub scale_by_tile: bool,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct PubSprite {
    /// 切片键：图像项 id，或 movieclip 帧名
    pub item_id: String,
    /// 所属图集项 id（`atlas0` 等）
    pub atlas_id: String,
    pub rect: [i32; 4],
    pub rotated: bool,
    pub offset: Option<[i32; 4]>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct PubPackage {
    pub version: i32,
    pub compressed: bool,
    pub id: String,
    pub name: String,
    pub dependencies: Vec<(String, String)>,
    pub items: Vec<PubItem>,
    pub sprites: Vec<PubSprite>,
}

struct Buf<'a> {
    data: &'a [u8],
    pos: usize,
    version: i32,
    strings: Vec<String>,
}

impl<'a> Buf<'a> {
    fn new(data: &'a [u8]) -> Self {
        Buf { data, pos: 0, version: 0, strings: Vec::new() }
    }

    fn need(&self, n: usize) -> Result<()> {
        if self.pos + n > self.data.len() {
            return Err(Error::Eof);
        }
        Ok(())
    }

    fn u8(&mut self) -> Result<u8> {
        self.need(1)?;
        let v = self.data[self.pos];
        self.pos += 1;
        Ok(v)
    }

    fn u16(&mut self) -> Result<u16> {
        self.need(2)?;
        let v = u16::from_be_bytes([self.data[self.pos], self.data[self.pos + 1]]);
        self.pos += 2;
        Ok(v)
    }

    fn i16(&mut self) -> Result<i16> {
        Ok(self.u16()? as i16)
    }

    fn u32(&mut self) -> Result<u32> {
        self.need(4)?;
        let b = &self.data[self.pos..self.pos + 4];
        self.pos += 4;
        Ok(u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn i32(&mut self) -> Result<i32> {
        Ok(self.u32()? as i32)
    }

    fn f32(&mut self) -> Result<f32> {
        Ok(f32::from_bits(self.u32()?))
    }

    fn bool(&mut self) -> Result<bool> {
        Ok(self.u8()? == 1)
    }

    fn utf(&mut self) -> Result<String> {
        let len = self.u16()? as usize;
        self.need(len)?;
        let s = String::from_utf8_lossy(&self.data[self.pos..self.pos + len]).to_string();
        self.pos += len;
        Ok(s)
    }

    fn s(&mut self) -> Result<Option<String>> {
        let idx = self.u16()?;
        if idx == 65534 {
            return Ok(None);
        }
        if idx == 65533 {
            return Ok(Some(String::new()));
        }
        Ok(self.strings.get(idx as usize).cloned())
    }

    fn s_or_empty(&mut self) -> Result<String> {
        Ok(self.s()?.unwrap_or_default())
    }

    fn skip(&mut self, n: usize) {
        self.pos = (self.pos + n).min(self.data.len());
    }

    /// 官方 seek：先读 segCount，再按 short/long 取块偏移（相对 indexTablePos）。
    fn seek(&mut self, index_pos: usize, block: u8) -> Result<bool> {
        let tmp = self.pos;
        self.pos = index_pos;
        let seg_count = self.u8()?;
        if block >= seg_count {
            self.pos = tmp;
            return Ok(false);
        }
        let use_short = self.u8()? == 1;
        let new_pos = if use_short {
            self.pos += 2 * block as usize;
            self.u16()? as u32
        } else {
            self.pos += 4 * block as usize;
            self.u32()?
        };
        if new_pos > 0 {
            self.pos = index_pos + new_pos as usize;
            Ok(true)
        } else {
            self.pos = tmp;
            Ok(false)
        }
    }
}

/// 解析一个发布后的 `*_fui.bytes`。
pub fn parse(bytes: &[u8]) -> Result<PubPackage> {
    let mut b = Buf::new(bytes);
    if b.u32()? != MAGIC {
        return Err(Error::Format("magic 不是 FGUI".into()));
    }
    let version = b.i32()?;
    b.version = version;
    let compressed = b.bool()?;
    let id = b.utf()?;
    let name = b.utf()?;
    b.skip(20);

    let owned;
    let mut b = if compressed {
        use flate2::read::ZlibDecoder;
        use std::io::Read;
        let mut out = Vec::new();
        ZlibDecoder::new(&bytes[b.pos..])
            .read_to_end(&mut out)
            .map_err(|e| Error::Io(e.to_string()))?;
        owned = out;
        let mut nb = Buf::new(&owned);
        nb.version = version;
        nb
    } else {
        b
    };

    let index_pos = b.pos;

    // 字符串表（块 4）
    if b.seek(index_pos, 4)? {
        let cnt = b.i32()?;
        if cnt < 0 || cnt > 1_000_000 {
            return Err(Error::Format(format!("字符串表条目异常：{cnt}")));
        }
        let mut table = Vec::with_capacity(cnt as usize);
        for _ in 0..cnt {
            table.push(b.utf()?);
        }
        b.strings = table;
    }

    // 自定义字符串（块 5）：覆盖字符串表指定下标
    if b.seek(index_pos, 5)? {
        let cnt = b.i32()?.max(0);
        for _ in 0..cnt {
            let idx = b.u16()? as usize;
            let len = b.i32()?.max(0) as usize;
            b.need(len)?;
            let s = String::from_utf8_lossy(&b.data[b.pos..b.pos + len]).to_string();
            b.pos += len;
            if idx < b.strings.len() {
                b.strings[idx] = s;
            }
        }
    }

    // 依赖（块 0）
    let mut dependencies = Vec::new();
    if b.seek(index_pos, 0)? {
        let cnt = b.i16()?.max(0);
        for _ in 0..cnt {
            let dep_id = b.s_or_empty()?;
            let dep_name = b.s_or_empty()?;
            dependencies.push((dep_id, dep_name));
        }
    }

    // 资源项（块 1）
    let mut items = Vec::new();
    if b.seek(index_pos, 1)? {
        let cnt = b.u16()?;
        for _ in 0..cnt {
            let next_rel = b.i32()?;
            let next_pos = b.pos + next_rel.max(0) as usize;
            let type_id = b.u8()?;
            let item_id = b.s_or_empty()?;
            let item_name = b.s_or_empty()?;
            let _path = b.s()?;
            let file = b.s()?.filter(|s| !s.is_empty());
            let _exported = b.bool()?;
            let width = b.i32()?;
            let height = b.i32()?;
            let mut scale9 = None;
            let mut scale_by_tile = false;

            match type_id {
                0 => {
                    let scale_option = b.u8()?;
                    if scale_option == 1 {
                        let rect = [b.i32()?, b.i32()?, b.i32()?, b.i32()?];
                        let _tile = b.i32()?;
                        scale9 = Some(rect);
                    } else if scale_option == 2 {
                        scale_by_tile = true;
                    }
                    let _smoothing = b.bool()?;
                }
                1 | 5 => {
                    if type_id == 1 {
                        let _smoothing = b.bool()?;
                    }
                    let _raw = b.u32()?; // 子缓冲长度（这里不深入解析）
                    let len = _raw as usize;
                    b.need(len)?;
                    b.pos += len;
                }
                3 => {
                    let _extension = b.u8()?;
                    let len = b.u32()? as usize;
                    b.need(len)?;
                    b.pos += len;
                }
                9 | 10 => {
                    let _x = b.f32()?;
                    let _y = b.f32()?;
                }
                _ => {}
            }

            // ver2 起：分支 / 高清
            if version >= 2 {
                let branch = b.s()?;
                let branch_cnt = b.u8()?;
                if branch_cnt > 0 {
                    for _ in 0..branch_cnt {
                        let _ = b.s()?;
                    }
                }
                let _ = branch;
                let hr_cnt = b.u8()?;
                for _ in 0..hr_cnt {
                    let _ = b.s()?;
                }
            }

            items.push(PubItem {
                type_id,
                type_name: type_name(type_id).to_string(),
                id: item_id,
                name: item_name,
                file,
                width,
                height,
                scale9,
                scale_by_tile,
            });

            b.pos = next_pos.min(b.data.len());
        }
    }

    // 图集切片（块 2）
    // 每条：u16 nextRel | S 切片键 | S 图集项 id | i32 x,y,w,h | u8 rotated
    //       | ver2: u8 hasOffset [+ i32 x,y,w,h]
    let mut sprites = Vec::new();
    if b.seek(index_pos, 2)? {
        let cnt = b.i16()?.max(0);
        for _ in 0..cnt {
            let next_rel = b.u16()? as usize;
            let next_pos = b.pos + next_rel;
            let item_id = b.s_or_empty()?;
            let atlas_id = b.s_or_empty()?;
            let rect = [b.i32()?, b.i32()?, b.i32()?, b.i32()?];
            let rotated = b.bool()?;
            let mut offset = None;
            if version >= 2 && b.bool()? {
                offset = Some([b.i32()?, b.i32()?, b.i32()?, b.i32()?]);
            }
            sprites.push(PubSprite { item_id, atlas_id, rect, rotated, offset });
            b.pos = next_pos.min(b.data.len());
        }
    }

    Ok(PubPackage { version, compressed, id, name, dependencies, items, sprites })
}

/// PNG 宽高（读 IHDR，不解码像素）。
pub fn png_size(path: &std::path::Path) -> Result<(u32, u32)> {
    let data = std::fs::read(path).map_err(|e| Error::Io(e.to_string()))?;
    if data.len() < 24 || &data[..8] != b"\x89PNG\r\n\x1a\n" || &data[12..16] != b"IHDR" {
        return Err(Error::Format(format!("不是 PNG：{}", path.display())));
    }
    let w = u32::from_be_bytes([data[16], data[17], data[18], data[19]]);
    let h = u32::from_be_bytes([data[20], data[21], data[22], data[23]]);
    Ok((w, h))
}
