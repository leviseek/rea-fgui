//! 组件构造序列化（rawData）写入器 —— 从 0 生成 `*_fui.bytes` 的 component 子缓冲。
//!
//! 格式参考官方在线编辑器的 `openfairygui-backend-browser.js`（`encodeComponent` 一族，
//! 只读参考，见 `docs/publish-write.md` §6.1）：
//! - 8 个 block（0 头 / 1 控制器 / 2 显示列表 / 3 关系 / 4 高级属性 / 5 过渡 / 6 扩展 / 7 滚动面板）；
//! - 块偏移 u32 相对本 buffer 起点；字符串走包的字符串表（`writeS`）。
//!
//! 本文件先落地 block 框架 + 头 + 空显示列表（用 `Builder/ViewGrid_content` 的
//! 73 字节官方 rawData 做逐字节回归），后续按 §6.1 逐块补齐。

use std::collections::HashMap;

pub const NULL_STRING_INDEX: u16 = 0xfffe;
pub const EMPTY_STRING_INDEX: u16 = 0xfffd;
pub const BLOCK_COUNT: u8 = 8;

/// 大端写入缓冲 + 字符串表（与官方 `WriteBuffer` 同语义：可回填块偏移）。
#[derive(Default)]
pub struct WriteBuffer {
    buf: Vec<u8>,
    pos: usize,
    strings: Vec<String>,
    map: HashMap<String, u16>,
}

impl WriteBuffer {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn pos(&self) -> usize {
        self.pos
    }
    /// 移动写指针（不截断；与官方 `buf.pos = ...` 一致，用于回填块偏移）。
    pub fn set_pos(&mut self, p: usize) {
        self.pos = p;
    }
    pub fn into_vec(self) -> Vec<u8> {
        self.buf
    }
    pub fn strings(&self) -> &[String] {
        &self.strings
    }
    fn put(&mut self, bytes: &[u8]) {
        let end = self.pos + bytes.len();
        if self.buf.len() < end {
            self.buf.resize(end, 0);
        }
        self.buf[self.pos..end].copy_from_slice(bytes);
        self.pos = end;
    }
    pub fn write_u8(&mut self, v: u8) {
        self.put(&[v]);
    }
    pub fn write_bool(&mut self, v: bool) {
        self.put(&[if v { 1 } else { 0 }]);
    }
    pub fn write_u16(&mut self, v: u16) {
        self.put(&v.to_be_bytes());
    }
    pub fn write_i16(&mut self, v: i16) {
        self.put(&v.to_be_bytes());
    }
    pub fn write_u32(&mut self, v: u32) {
        self.put(&v.to_be_bytes());
    }
    pub fn write_i32(&mut self, v: i32) {
        self.put(&v.to_be_bytes());
    }
    pub fn write_f32(&mut self, v: f32) {
        self.put(&v.to_be_bytes());
    }
    pub fn write_bytes(&mut self, b: &[u8]) {
        self.put(b);
    }
    /// 注册字符串并返回下标（null → 0xfffe，空串 → 0xfffd）。
    pub fn add_string(&mut self, s: Option<&str>) -> u16 {
        match s {
            None => NULL_STRING_INDEX,
            Some("") => EMPTY_STRING_INDEX,
            Some(v) => {
                if let Some(&i) = self.map.get(v) {
                    return i;
                }
                let i = self.strings.len() as u16;
                self.strings.push(v.to_string());
                self.map.insert(v.to_string(), i);
                i
            }
        }
    }
    /// 官方 `writeS`：写字符串表下标。
    pub fn write_s(&mut self, s: Option<&str>) {
        let i = self.add_string(s);
        self.write_u16(i);
    }
    /// 官方 `writeSEx`：`no_cache` 时强制新增表项，`empty_as_null` 时空串也记 null。
    pub fn write_sex(&mut self, s: Option<&str>, no_cache: bool, empty_as_null: bool) {
        match s {
            None => self.write_u16(NULL_STRING_INDEX),
            Some("") if empty_as_null => self.write_u16(NULL_STRING_INDEX),
            Some(v) => {
                if no_cache {
                    let i = self.strings.len() as u16;
                    self.strings.push(v.to_string());
                    self.write_u16(i);
                } else {
                    let i = self.add_string(Some(v));
                    self.write_u16(i);
                }
            }
        }
    }
}

/// 组件的头/空块骨架（第一片：无显示列表、无控制器/关系/过渡/扩展）。
#[derive(Debug, Clone, Default)]
pub struct ComponentDef {
    pub width: i32,
    pub height: i32,
    pub min_width: i32,
    pub max_width: i32,
    pub min_height: i32,
    pub max_height: i32,
    pub pivot_x: f32,
    pub pivot_y: f32,
    pub pivot_as_anchor: bool,
    /// 上,下,左,右
    pub margin: Option<[i32; 4]>,
    /// 0 visible / 1 hidden / 2 scroll
    pub overflow: u8,
    pub clip_soft_x: i32,
    pub clip_soft_y: i32,
    pub custom_data: Option<String>,
    pub opaque: bool,
    /// 格式版本（包 version；>=5 才写 addedToStage/removedFromStage 音效）
    pub version: i32,
}

/// 组件 rawData（块 0–5 + 空扩展/滚动面板）；字符串表由 `buf` 携带。
pub fn encode_component(def: &ComponentDef, _strings: &mut WriteBuffer) -> Vec<u8> {
    let mut buf = WriteBuffer::new();
    let index_table_pos = buf.pos();
    buf.write_u8(BLOCK_COUNT);
    buf.write_u8(0);
    let offsets_pos = buf.pos();
    for _ in 0..BLOCK_COUNT {
        buf.write_u32(0);
    }

    let block0 = buf.pos() - index_table_pos;
    write_header(&mut buf, def);
    let block1 = buf.pos() - index_table_pos;
    buf.write_i16(0); // 控制器数
    let block2 = buf.pos() - index_table_pos;
    buf.write_i16(0); // 显示列表数
    let block3 = buf.pos() - index_table_pos;
    buf.write_u8(0); // 关系组数
    let block4 = buf.pos() - index_table_pos;
    write_advanced(&mut buf, def);
    let block5 = buf.pos() - index_table_pos;
    buf.write_i16(0); // 过渡数
    // block6 扩展定义、block7 滚动面板：本片为空
    let block6 = 0u32;
    let block7 = 0u32;

    let saved = buf.pos();
    buf.set_pos(offsets_pos);
    for off in [
        block0 as u32,
        block1 as u32,
        block2 as u32,
        block3 as u32,
        block4 as u32,
        block5 as u32,
        block6,
        block7,
    ] {
        buf.write_u32(off);
    }
    buf.set_pos(saved);
    buf.into_vec()
}

fn write_header(buf: &mut WriteBuffer, def: &ComponentDef) {
    buf.write_i32(def.width);
    buf.write_i32(def.height);
    let has_restrict =
        def.min_width > 0 || def.max_width > 0 || def.min_height > 0 || def.max_height > 0;
    buf.write_bool(has_restrict);
    if has_restrict {
        buf.write_i32(def.min_width);
        buf.write_i32(def.max_width);
        buf.write_i32(def.min_height);
        buf.write_i32(def.max_height);
    }
    let has_pivot = def.pivot_x != 0.0 || def.pivot_y != 0.0;
    buf.write_bool(has_pivot);
    if has_pivot {
        buf.write_f32(def.pivot_x);
        buf.write_f32(def.pivot_y);
        buf.write_bool(def.pivot_as_anchor);
    }
    let has_margin = def.margin.map(|m| m.iter().any(|&v| v != 0)).unwrap_or(false);
    buf.write_bool(has_margin);
    if has_margin {
        let m = def.margin.unwrap_or([0; 4]);
        for v in m {
            buf.write_i32(v);
        }
    }
    buf.write_u8(def.overflow);
    let has_clip = def.clip_soft_x != 0 || def.clip_soft_y != 0;
    buf.write_bool(has_clip);
    if has_clip {
        buf.write_i32(def.clip_soft_x);
        buf.write_i32(def.clip_soft_y);
    }
}

fn write_advanced(buf: &mut WriteBuffer, def: &ComponentDef) {
    buf.write_sex(def.custom_data.as_deref(), true, true);
    buf.write_bool(def.opaque);
    buf.write_i16(-1); // mask
    buf.write_s(None); // hitTest 前缀
    buf.write_i32(0);
    buf.write_i32(0);
    if def.version >= 5 {
        buf.write_s(None); // addedToStageSound
        buf.write_s(None); // removedFromStageSound
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_component_matches_official_bytes() {
        // Builder/ViewGrid_content：400×400、overflow=hidden、无显示列表/控制器/关系/过渡。
        let def = ComponentDef {
            width: 400,
            height: 400,
            overflow: 1,
            opaque: true,
            version: 7,
            ..Default::default()
        };
        let mut strings = WriteBuffer::new();
        let bytes = encode_component(&def, &mut strings);
        let expected: Vec<u8> = vec![
            0x08, 0x00, // BLOCK_COUNT + 0
            0x00, 0x00, 0x00, 0x22, 0x00, 0x00, 0x00, 0x2f, // 0,1 → 34,47
            0x00, 0x00, 0x00, 0x31, 0x00, 0x00, 0x00, 0x33, // 2,3 → 49,51
            0x00, 0x00, 0x00, 0x34, 0x00, 0x00, 0x00, 0x47, // 4,5 → 52,71
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // 6,7 → 0,0
            0x00, 0x00, 0x01, 0x90, 0x00, 0x00, 0x01, 0x90, // w,h = 400,400
            0x00, 0x00, 0x00, 0x01, 0x00, // no restrict / no pivot / no margin / hidden / no clip
            0x00, 0x00, // 控制器数 0
            0x00, 0x00, // 显示列表数 0
            0x00, // 关系组数 0
            0xff, 0xfe, 0x01, 0xff, 0xff, 0xff, 0xfe, // customData null / opaque true / mask -1 / hitTest null
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // hitTest 两个 i32 0
            0xff, 0xfe, 0xff, 0xfe, // 两个音效 null
            0x00, 0x00, // 过渡数 0
        ];
        assert_eq!(bytes.len(), 73);
        assert_eq!(bytes, expected);
    }
}

