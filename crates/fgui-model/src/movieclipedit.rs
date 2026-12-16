//! MovieClip（`.jta`）帧级读取/写回。
//!
//! 格式依据 OpenFairyGUI `parseJta` 与本项目发布解析器（`fgui-publish::xmlpkg`）：
//! `u16 markLen + "yytou" + i32 version + i8 fps + skip3`；
//! `version>=102` 再写 `4B 保留 + u16 boundsW + u16 boundsH`；然后
//! `u8 speed + u8 repeatDelay + i8 swing + i16 frameCount`；
//! 每帧 `i16 delay,x,y,w,h,textureIndex`；`i16 textureCount` +
//! 每纹理 `i32 len + bytes`；`version==101` 末尾 `4B 保留 + u16 w + u16 h`。
//!
//! 这里的目标是**保真编辑**：不认识的头部/尾部字节原样保留，未修改时
//! `build_bytes` 产出的字节与输入逐字节相同；增删/重排帧只改帧表，
//! 替换/新增图片只改纹理表。

use crate::journal::fnv_hex;
use crate::{write_atomic, Error, Project, ProjectLock, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

const FILE_MARK: &[u8] = b"yytou";

/// 一帧。字段与 `.jta` 的 i16 一致，读取后扩展成 i32 便于做边界检查。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MovieclipFrame {
    pub delay: i32,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    /// `< 0` 表示空帧（没有纹理）。
    pub texture: i32,
}

/// `.jta` 的可编辑状态。`textures` 是原始图片字节（JPEG/PNG），
/// 不直接序列化到 JSON；HTTP 层负责 base64。
#[derive(Debug, Clone)]
pub struct MovieclipState {
    pub version: i32,
    /// 对外显示的帧频（原始 0 按官方语义视为 24）。
    pub fps: i32,
    /// 文件里的原始 i8 帧频；保存未改时保留 0。
    pub fps_raw: i32,
    pub speed: i32,
    pub repeat_delay: i32,
    pub swing: bool,
    pub width: i32,
    pub height: i32,
    pub frames: Vec<MovieclipFrame>,
    pub textures: Vec<Vec<u8>>,
}

/// 保存时提交的完整帧文档（帧引用 `textures` 的下标）。
#[derive(Debug, Clone)]
pub struct MovieclipEdit {
    pub fps: i32,
    /// 文件里的原始 i8 帧频；0 表示官方默认 24。保存未改时保留 0，字节不变。
    pub fps_raw: i32,
    pub speed: i32,
    pub repeat_delay: i32,
    pub swing: bool,
    pub width: i32,
    pub height: i32,
    pub frames: Vec<MovieclipFrame>,
    pub textures: Vec<Vec<u8>>,
}

/// 读取结果：资源定位 + 当前哈希 + 文档状态。
#[derive(Debug)]
pub struct MovieclipFile {
    pub package: String,
    pub id: String,
    pub name: String,
    /// 相对工程根的路径（`/` 分隔）。
    pub file: String,
    pub hash: String,
    pub state: MovieclipState,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MovieclipSaveReport {
    pub package: String,
    pub id: String,
    pub file: String,
    pub written: bool,
    pub bytes: usize,
    pub hash: String,
    pub frame_count: usize,
    pub texture_count: usize,
    pub width: i32,
    pub height: i32,
}

#[derive(Debug)]
struct RawJta {
    mark: Vec<u8>,
    version: i32,
    fps_raw: i8,
    skip3: [u8; 3],
    /// version>=102 的 4 个保留字节（原样保留）。
    header_extra: Vec<u8>,
    width: i32,
    height: i32,
    speed: u8,
    repeat_delay: u8,
    swing: i8,
    frames: Vec<MovieclipFrame>,
    textures: Vec<Vec<u8>>,
    /// 纹理表之后的全部字节；version==101 时前 8 字节是保留+w/h。
    trailer: Vec<u8>,
}

struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn new(data: &'a [u8]) -> Self {
        Reader { data, pos: 0 }
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let end = self
            .pos
            .checked_add(n)
            .ok_or_else(|| Error::Parse(".jta 长度溢出".into()))?;
        let bytes = self
            .data
            .get(self.pos..end)
            .ok_or_else(|| Error::Parse(".jta 截断".into()))?;
        self.pos = end;
        Ok(bytes)
    }

    fn u8(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }

    fn i8(&mut self) -> Result<i8> {
        Ok(self.u8()? as i8)
    }

    fn u16(&mut self) -> Result<u16> {
        let b = self.take(2)?;
        Ok(u16::from_be_bytes([b[0], b[1]]))
    }

    fn i16(&mut self) -> Result<i16> {
        Ok(self.u16()? as i16)
    }

    fn i32(&mut self) -> Result<i32> {
        let b = self.take(4)?;
        Ok(i32::from_be_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn rest(&self) -> &'a [u8] {
        self.data.get(self.pos..).unwrap_or(&[])
    }
}

fn checked_i16(value: i32, what: &str) -> Result<i16> {
    i16::try_from(value).map_err(|_| Error::Invalid(format!("{what} 超出 i16 范围：{value}")))
}

fn checked_u16(value: i32, what: &str) -> Result<u16> {
    u16::try_from(value).map_err(|_| Error::Invalid(format!("{what} 超出 u16 范围：{value}")))
}

fn effective_fps(raw: i8) -> i32 {
    if raw <= 0 {
        24
    } else {
        raw as i32
    }
}

fn bounds_from_frames(frames: &[MovieclipFrame]) -> (i32, i32) {
    let mut min_x = i32::MAX;
    let mut min_y = i32::MAX;
    let mut max_x = 0i32;
    let mut max_y = 0i32;
    for frame in frames {
        if frame.width > 0 && frame.height > 0 {
            min_x = min_x.min(frame.x);
            min_y = min_y.min(frame.y);
            max_x = max_x.max(frame.x + frame.width);
            max_y = max_y.max(frame.y + frame.height);
        }
    }
    if min_x == i32::MAX {
        (0, 0)
    } else {
        (max_x - min_x.min(0), max_y - min_y.min(0))
    }
}

fn parse_raw(data: &[u8]) -> Result<RawJta> {
    let mut reader = Reader::new(data);
    let mark_len = reader.u16()? as usize;
    let mark = reader.take(mark_len)?.to_vec();
    if mark != FILE_MARK {
        return Err(Error::Invalid("不是 .jta（mark 应为 yytou）".into()));
    }
    let version = reader.i32()?;
    if !(100..=102).contains(&version) {
        return Err(Error::Invalid(format!("不支持的 .jta version {version}")));
    }
    let fps_raw = reader.i8()?;
    let skip_bytes = reader.take(3)?;
    let mut skip3 = [0u8; 3];
    skip3.copy_from_slice(skip_bytes);
    let header_extra = if version >= 102 {
        reader.take(4)?.to_vec()
    } else {
        Vec::new()
    };
    let mut width = 0i32;
    let mut height = 0i32;
    if version >= 102 {
        width = reader.u16()? as i32;
        height = reader.u16()? as i32;
    }
    let speed = reader.u8()?;
    let repeat_delay = reader.u8()?;
    let swing = reader.i8()?;
    let frame_count = reader.i16()?;
    if frame_count < 0 {
        return Err(Error::Parse("负 frameCount".into()));
    }
    let mut frames = Vec::with_capacity(frame_count as usize);
    for _ in 0..frame_count {
        let delay = reader.i16()? as i32;
        let x = reader.i16()? as i32;
        let y = reader.i16()? as i32;
        let width = reader.i16()? as i32;
        let height = reader.i16()? as i32;
        let texture = reader.i16()? as i32;
        if delay < 0 || width < 0 || height < 0 {
            return Err(Error::Parse("帧字段为负（delay/width/height）".into()));
        }
        frames.push(MovieclipFrame {
            delay,
            x,
            y,
            width,
            height,
            texture,
        });
    }
    let texture_count = reader.i16()?;
    if texture_count < 0 {
        return Err(Error::Parse("负 textureCount".into()));
    }
    let mut textures = Vec::with_capacity(texture_count as usize);
    for index in 0..texture_count {
        let len = reader.i32()?;
        if len < 0 {
            return Err(Error::Parse(format!("纹理 {index} 长度为负")));
        }
        textures.push(reader.take(len as usize)?.to_vec());
    }
    let trailer = reader.rest().to_vec();
    if version == 101 {
        if trailer.len() < 8 {
            return Err(Error::Parse(".jta version 101 缺少 bounds".into()));
        }
        width = u16::from_be_bytes([trailer[4], trailer[5]]) as i32;
        height = u16::from_be_bytes([trailer[6], trailer[7]]) as i32;
    } else if version == 100 {
        let (w, h) = bounds_from_frames(&frames);
        width = w;
        height = h;
    }
    Ok(RawJta {
        mark,
        version,
        fps_raw,
        skip3,
        header_extra,
        width,
        height,
        speed,
        repeat_delay,
        swing,
        frames,
        textures,
        trailer,
    })
}

/// 读取 `.jta` 字节为可编辑状态。
pub fn parse_bytes(data: &[u8]) -> Result<MovieclipState> {
    let raw = parse_raw(data)?;
    Ok(MovieclipState {
        version: raw.version,
        fps: effective_fps(raw.fps_raw),
        fps_raw: raw.fps_raw as i32,
        speed: raw.speed as i32,
        repeat_delay: raw.repeat_delay as i32,
        swing: raw.swing == 1,
        width: raw.width,
        height: raw.height,
        frames: raw.frames,
        textures: raw.textures,
    })
}

fn validate_edit(edit: &MovieclipEdit) -> Result<()> {
    if !(1..=127).contains(&edit.fps) {
        return Err(Error::Invalid(format!(
            "fps 必须在 1..127（.jta 存 i8）：{}",
            edit.fps
        )));
    }
    if !(0..=127).contains(&edit.fps_raw) {
        return Err(Error::Invalid(format!(
            "fpsRaw 必须在 0..127：{}",
            edit.fps_raw
        )));
    }
    let effective = if edit.fps_raw == 0 { 24 } else { edit.fps_raw };
    if effective != edit.fps {
        return Err(Error::Invalid(format!(
            "fps={} 与 fpsRaw={} 不一致（0 表示 24）",
            edit.fps, edit.fps_raw
        )));
    }
    if !(1..=255).contains(&edit.speed) {
        return Err(Error::Invalid(format!(
            "speed 必须在 1..255：{}",
            edit.speed
        )));
    }
    if !(0..=255).contains(&edit.repeat_delay) {
        return Err(Error::Invalid(format!(
            "repeatDelay 必须在 0..255：{}",
            edit.repeat_delay
        )));
    }
    checked_u16(edit.width, "bounds width")?;
    checked_u16(edit.height, "bounds height")?;
    if edit.frames.len() > i16::MAX as usize {
        return Err(Error::Invalid(format!(
            "帧数超过 {}：{}",
            i16::MAX,
            edit.frames.len()
        )));
    }
    if edit.textures.len() > i16::MAX as usize {
        return Err(Error::Invalid(format!(
            "纹理数超过 {}：{}",
            i16::MAX,
            edit.textures.len()
        )));
    }
    for (index, texture) in edit.textures.iter().enumerate() {
        if texture.is_empty() {
            return Err(Error::Invalid(format!("纹理 {index} 为空")));
        }
        image::load_from_memory(texture).map_err(|e| {
            Error::Invalid(format!(
                "纹理 {index} 不是可解码的 PNG/JPEG（.jta 只支持这两种）：{e}"
            ))
        })?;
    }
    for (index, frame) in edit.frames.iter().enumerate() {
        if frame.delay < 0 {
            return Err(Error::Invalid(format!("帧 {index} 的 delay 为负")));
        }
        checked_i16(frame.delay, &format!("帧 {index} delay"))?;
        checked_i16(frame.x, &format!("帧 {index} x"))?;
        checked_i16(frame.y, &format!("帧 {index} y"))?;
        checked_i16(frame.width, &format!("帧 {index} width"))?;
        checked_i16(frame.height, &format!("帧 {index} height"))?;
        if frame.width < 0 || frame.height < 0 {
            return Err(Error::Invalid(format!("帧 {index} 的宽/高为负")));
        }
        if frame.texture >= edit.textures.len() as i32 {
            return Err(Error::Invalid(format!(
                "帧 {index} 引用纹理 {}，但只有 {} 个纹理",
                frame.texture,
                edit.textures.len()
            )));
        }
    }
    Ok(())
}

fn write_raw(raw: &RawJta, edit: &MovieclipEdit) -> Result<Vec<u8>> {
    if raw.version != 101 && raw.version != 102 {
        return Err(Error::Invalid(format!(
            "暂不支持写 .jta version {}",
            raw.version
        )));
    }
    if raw.version >= 102 && raw.header_extra.len() != 4 {
        return Err(Error::Parse(
            ".jta version 102 头部保留字段不是 4 字节".into(),
        ));
    }
    let fps_out = edit.fps_raw as i8;
    let width = checked_u16(edit.width, "bounds width")?;
    let height = checked_u16(edit.height, "bounds height")?;
    let mut out = Vec::with_capacity(64 + edit.textures.iter().map(Vec::len).sum::<usize>());
    out.extend_from_slice(&(raw.mark.len() as u16).to_be_bytes());
    out.extend_from_slice(&raw.mark);
    out.extend_from_slice(&raw.version.to_be_bytes());
    out.push(fps_out as u8);
    out.extend_from_slice(&raw.skip3);
    if raw.version >= 102 {
        out.extend_from_slice(&raw.header_extra);
        out.extend_from_slice(&width.to_be_bytes());
        out.extend_from_slice(&height.to_be_bytes());
    }
    out.push(edit.speed as u8);
    out.push(edit.repeat_delay as u8);
    out.push(if edit.swing { 1u8 } else { 0u8 });
    out.extend_from_slice(&(edit.frames.len() as i16).to_be_bytes());
    for frame in &edit.frames {
        out.extend_from_slice(&checked_i16(frame.delay, "frame delay")?.to_be_bytes());
        out.extend_from_slice(&checked_i16(frame.x, "frame x")?.to_be_bytes());
        out.extend_from_slice(&checked_i16(frame.y, "frame y")?.to_be_bytes());
        out.extend_from_slice(&checked_i16(frame.width, "frame width")?.to_be_bytes());
        out.extend_from_slice(&checked_i16(frame.height, "frame height")?.to_be_bytes());
        out.extend_from_slice(&(frame.texture as i16).to_be_bytes());
    }
    out.extend_from_slice(&(edit.textures.len() as i16).to_be_bytes());
    for texture in &edit.textures {
        out.extend_from_slice(&(texture.len() as i32).to_be_bytes());
        out.extend_from_slice(texture);
    }
    if raw.version == 101 {
        if raw.trailer.len() < 8 {
            return Err(Error::Parse(".jta version 101 缺少 bounds".into()));
        }
        out.extend_from_slice(&raw.trailer[..4]);
        out.extend_from_slice(&width.to_be_bytes());
        out.extend_from_slice(&height.to_be_bytes());
        out.extend_from_slice(&raw.trailer[8..]);
    } else {
        out.extend_from_slice(&raw.trailer);
    }
    if parse_raw(&out).is_err() {
        return Err(Error::Invalid("生成的 .jta 无法回读".into()));
    }
    Ok(out)
}

/// 创建带完整 102 版文件头的动画，回读核对帧表与画布尺寸。
pub fn create_bytes(edit: &MovieclipEdit) -> Result<Vec<u8>> {
    validate_edit(edit)?;
    let raw = RawJta {
        mark: FILE_MARK.to_vec(),
        version: 102,
        fps_raw: edit.fps as _,
        skip3: Default::default(),
        header_extra: vec![0; 4],
        width: edit.width,
        height: edit.height,
        speed: edit.speed as _,
        repeat_delay: 0,
        swing: 0,
        frames: Default::default(),
        textures: Default::default(),
        trailer: Default::default(),
    };
    let bytes = write_raw(&raw, edit)?;
    let parsed = parse_bytes(&bytes)?;
    if parsed.frames.len() != edit.frames.len()
        || parsed.textures.len() != edit.textures.len()
        || parsed.width != edit.width
        || parsed.height != edit.height
    {
        return Err(Error::Invalid("新建动画回读失败".into()));
    }
    Ok(bytes)
}

/// 用原始 `.jta` 的未知字段/版本信息，写出一份编辑后的字节。
pub fn build_bytes(original: &[u8], edit: &MovieclipEdit) -> Result<Vec<u8>> {
    validate_edit(edit)?;
    let raw = parse_raw(original)?;
    write_raw(&raw, edit)
}

/// 图片字节的 MIME（HTTP 层用于 `<img>` data URL；只认 PNG/JPEG）。
pub fn texture_mime(bytes: &[u8]) -> &'static str {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        "image/png"
    } else if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        "image/jpeg"
    } else {
        "application/octet-stream"
    }
}

fn relative_file(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

impl Project {
    fn movieclip_resource(
        &self,
        package: &str,
        key: &str,
    ) -> Result<(String, String, String, PathBuf)> {
        let pkg = self.package(package)?;
        let res = pkg
            .resource_by_id(key)
            .or_else(|| pkg.resource_by_name(key))
            .ok_or_else(|| Error::NotFound(format!("{package} 中的资源 {key}")))?;
        if res.kind != "movieclip" {
            return Err(Error::Invalid(format!("{} 不是 movieclip", res.name)));
        }
        let path = pkg.resource_path(&res.id)?;
        Ok((res.id.clone(), res.name.clone(), res.path.clone(), path))
    }

    /// 读取 MovieClip 资源（帧表 + 纹理 + 当前文件哈希）。
    pub fn read_movieclip(&self, package: &str, key: &str) -> Result<MovieclipFile> {
        let (id, name, _path, path) = self.movieclip_resource(package, key)?;
        let bytes = std::fs::read(&path)?;
        let state = parse_bytes(&bytes)?;
        Ok(MovieclipFile {
            package: package.to_string(),
            id,
            name,
            file: relative_file(&self.root, &path),
            hash: fnv_hex(&bytes),
            state,
        })
    }

    /// 保存 MovieClip。`expect` 是读取时的文件哈希；不一致时拒绝覆盖。
    pub fn save_movieclip(
        &self,
        package: &str,
        key: &str,
        edit: &MovieclipEdit,
        expect: Option<&str>,
        dry_run: bool,
    ) -> Result<MovieclipSaveReport> {
        let (id, _name, _path, path) = self.movieclip_resource(package, key)?;
        let _lock = if dry_run {
            None
        } else {
            Some(ProjectLock::acquire(&self.root)?)
        };
        let original = std::fs::read(&path)?;
        if let Some(expect) = expect {
            let got = fnv_hex(&original);
            if got != expect {
                return Err(Error::Invalid(
                    ".jta 在读取之后又被改过，拒绝覆盖（请重新打开帧编辑器）".into(),
                ));
            }
        }
        let bytes = build_bytes(&original, edit)?;
        let hash = fnv_hex(&bytes);
        if !dry_run {
            write_atomic(&path, &bytes)?;
        }
        Ok(MovieclipSaveReport {
            package: package.to_string(),
            id,
            file: relative_file(&self.root, &path),
            written: !dry_run,
            bytes: bytes.len(),
            hash,
            frame_count: edit.frames.len(),
            texture_count: edit.textures.len(),
            width: edit.width,
            height: edit.height,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png_1x1() -> Vec<u8> {
        // 1×1 透明 PNG，避免测试依赖外部文件。
        let image = image::RgbaImage::from_pixel(1, 1, image::Rgba([0, 0, 0, 0]));
        let mut out = std::io::Cursor::new(Vec::new());
        image
            .write_to(&mut out, image::ImageFormat::Png)
            .expect("encode png");
        out.into_inner()
    }

    fn loading_jta() -> Option<Vec<u8>> {
        let path = Path::new("C:/Temp/fgui-baseline2/assets/Builder/images/loading.jta");
        std::fs::read(path).ok()
    }

    fn edit_from_state(state: &MovieclipState) -> MovieclipEdit {
        MovieclipEdit {
            fps: state.fps,
            fps_raw: state.fps_raw,
            speed: state.speed,
            repeat_delay: state.repeat_delay,
            swing: state.swing,
            width: state.width,
            height: state.height,
            frames: state.frames.clone(),
            textures: state.textures.clone(),
        }
    }

    #[test]
    fn roundtrip_loading_jta_is_byte_exact() {
        let Some(bytes) = loading_jta() else {
            eprintln!("SKIP: 找不到 loading.jta");
            return;
        };
        let state = parse_bytes(&bytes).expect("parse");
        let out = build_bytes(&bytes, &edit_from_state(&state)).expect("build");
        assert_eq!(out, bytes, "未编辑的 .jta 应逐字节相同");
        assert_eq!(state.frames.len(), 6);
        assert_eq!(state.textures.len(), 6);
        assert_eq!((state.width, state.height), (21, 19));
        assert_eq!(state.fps, 24);
    }

    #[test]
    fn edit_frames_and_textures_roundtrip() {
        let Some(bytes) = loading_jta() else {
            eprintln!("SKIP: 找不到 loading.jta");
            return;
        };
        let state = parse_bytes(&bytes).expect("parse");
        let mut edit = edit_from_state(&state);
        // 重排：第 0 帧移到第 1 帧后面。
        edit.frames.swap(0, 1);
        // 改帧延迟/边界。
        edit.frames[0].delay = 3;
        edit.width = 30;
        edit.height = 26;
        // 替换第 1 帧纹理为 1×1 PNG。
        let png = png_1x1();
        edit.textures.push(png.clone());
        edit.frames[1].texture = edit.textures.len() as i32 - 1;
        edit.frames[1].width = 1;
        edit.frames[1].height = 1;
        let out = build_bytes(&bytes, &edit).expect("build edit");
        let state2 = parse_bytes(&out).expect("reparse");
        assert_eq!(state2.width, 30);
        assert_eq!(state2.height, 26);
        assert_eq!(state2.frames[0].delay, 3);
        assert_eq!(state2.frames[1].width, 1);
        assert_eq!(state2.textures.len(), 7);
        assert!(state2.textures[6] == png);
        // 再写一次（无编辑）必须稳定。
        let out2 = build_bytes(&out, &edit_from_state(&state2)).expect("rebuild");
        assert_eq!(out, out2);
    }

    #[test]
    fn rejects_bad_texture_reference() {
        let Some(bytes) = loading_jta() else {
            eprintln!("SKIP: 找不到 loading.jta");
            return;
        };
        let state = parse_bytes(&bytes).expect("parse");
        let mut edit = edit_from_state(&state);
        edit.frames[0].texture = 999;
        let err = build_bytes(&bytes, &edit).expect_err("should reject");
        assert!(err.to_string().contains("引用纹理"));
    }

    #[test]
    fn rejects_non_jta() {
        assert!(parse_bytes(b"not a jta").is_err());
    }
}
