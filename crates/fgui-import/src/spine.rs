//! Spine 资源登记：复制 skeleton + atlas + textures，并生成 `<spine require=...>`。
//!
//! 这里做的是 FGUI 包资源层的导入；Spine 运行时预览/骨骼解析不在本模块。

use crate::{import, register_entry, AssetKind, Error, ImportReport, ImportRequest};
use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct SpineRequest {
    pub project: PathBuf,
    pub package: String,
    pub path: String,
    pub skeleton: PathBuf,
    pub atlas: Option<PathBuf>,
    pub textures: Vec<PathBuf>,
    pub width: i32,
    pub height: i32,
    pub anchor: String,
    pub atlas_names: Option<String>,
    pub exported: bool,
}

#[derive(Debug, Serialize)]
pub struct SpineReport {
    pub spine_id: String,
    pub skeleton: String,
    pub atlas: Option<ImportReport>,
    pub textures: Vec<ImportReport>,
    pub require: Vec<String>,
    pub width: i32,
    pub height: i32,
    pub version: Option<String>,
}

#[derive(Debug, PartialEq)]
pub(crate) struct SpineBinaryMeta {
    pub version: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

struct BinReader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> BinReader<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    fn remaining(&self) -> usize {
        self.data.len().saturating_sub(self.pos)
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8], Error> {
        if self.remaining() < n {
            return Err(Error::Invalid("Spine .skel 头部截断".into()));
        }
        let out = &self.data[self.pos..self.pos + n];
        self.pos += n;
        Ok(out)
    }

    fn read_i32(&mut self) -> Result<i32, Error> {
        let b = self.take(4)?;
        Ok(i32::from_be_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn read_f32(&mut self) -> Result<f32, Error> {
        let b = self.take(4)?;
        Ok(f32::from_be_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn read_varint(&mut self) -> Result<u32, Error> {
        let mut value = 0u32;
        let mut shift = 0;
        loop {
            let b = self.take(1)?[0];
            value |= ((b & 0x7f) as u32) << shift;
            if b & 0x80 == 0 {
                break;
            }
            shift += 7;
            if shift >= 35 {
                return Err(Error::Invalid("Spine .skel varint 过长".into()));
            }
        }
        Ok(value)
    }

    /// Spine 的字符串长度含末尾 NUL，实际字节数为 `len - 1`。
    fn read_string(&mut self) -> Result<String, Error> {
        let len = self.read_varint()? as usize;
        if len == 0 {
            return Err(Error::Invalid("Spine .skel 字符串为空".into()));
        }
        let bytes = self.take(len - 1)?;
        String::from_utf8(bytes.to_vec())
            .map_err(|_| Error::Invalid("Spine .skel 字符串不是 UTF-8".into()))
    }
}

fn looks_like_version(s: &str) -> bool {
    s.starts_with(|c: char| c.is_ascii_digit()) && s.contains('.') && s.len() <= 32
}

/// 读取 Spine 二进制 skeleton 头部。
///
/// - Spine 4.0+：`i32 lowHash, i32 highHash, string version, f32 x, y, width, height`
/// - Spine 3.x：`string hash, string version, f32 x, y, width, height`
pub(crate) fn read_binary_meta(data: &[u8]) -> Result<SpineBinaryMeta, Error> {
    let mut r = BinReader::new(data);
    let mut version = None;

    // 先按 4.x 布局探测；版本串不像版本时回到起点走 3.x。
    if data.len() >= 9 {
        let saved = r.pos;
        let _low = r.read_i32()?;
        let _high = r.read_i32()?;
        if let Ok(v) = r.read_string() {
            if looks_like_version(&v) {
                version = Some(v);
            }
        }
        if version.is_none() {
            r.pos = saved;
        }
    }
    if version.is_none() {
        let _hash = r.read_string()?;
        let v = r.read_string()?;
        if !looks_like_version(&v) {
            return Err(Error::Invalid(format!(
                "Spine .skel 版本头不识别：{v}"
            )));
        }
        version = Some(v);
    }

    let x = r.read_f32()?;
    let y = r.read_f32()?;
    let width = r.read_f32()?;
    let height = r.read_f32()?;
    Ok(SpineBinaryMeta {
        version: version.unwrap_or_default(),
        x,
        y,
        width,
        height,
    })
}

fn copy_file(src: &Path, dst: &Path) -> Result<(), Error> {
    if !src.is_file() {
        return Err(Error::Invalid(format!("文件不存在：{}", src.display())));
    }
    if dst.exists() && dst != src {
        return Err(Error::Conflict(format!("目标已存在：{}", dst.display())));
    }
    if let Some(parent) = dst.parent() {
        std::fs::create_dir_all(parent)?;
    }
    if dst != src {
        std::fs::copy(src, dst)?;
    }
    Ok(())
}

fn file_name(p: &Path) -> Result<String, Error> {
    p.file_name()
        .and_then(|s| s.to_str())
        .map(str::to_string)
        .ok_or_else(|| Error::Invalid(format!("没有文件名：{}", p.display())))
}

/// 导入 Spine 资源；结束后跑 FGUI 校验，新增 error 级问题自动回滚。
pub fn import_spine(req: &SpineRequest) -> Result<SpineReport, Error> {
    let pkg_dir = req.project.join("assets").join(&req.package);
    if !pkg_dir.join("package.xml").is_file() {
        return Err(Error::Invalid(format!(
            "找不到包 {} 的 package.xml",
            req.package
        )));
    }
    crate::txn::import_guarded(&req.project, &pkg_dir, || import_spine_inner(req))
}

fn import_spine_inner(req: &SpineRequest) -> Result<SpineReport, Error> {
    let pkg_dir = req.project.join("assets").join(&req.package);
    if !pkg_dir.join("package.xml").is_file() {
        return Err(Error::Invalid(format!(
            "找不到包 {} 的 package.xml",
            req.package
        )));
    }
    let path = crate::normalize_path(&req.path)?;
    let target_dir = pkg_dir.join(path.trim_start_matches('/'));
    std::fs::create_dir_all(&target_dir)?;

    let skel_name = file_name(&req.skeleton)?;
    let ext = Path::new(&skel_name)
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if !["skel", "json"].contains(&ext.as_str()) {
        return Err(Error::Invalid(format!(
            "Spine skeleton 需要 .skel 或 .json：{skel_name}"
        )));
    }
    copy_file(&req.skeleton, &target_dir.join(&skel_name))?;

    // skeleton 自带画布尺寸；未显式给 --width/--height 时直接读取。
    let mut width = req.width;
    let mut height = req.height;
    let mut version = None;
    if (width <= 0 || height <= 0) && ext == "json" {
        if let Ok(text) = std::fs::read_to_string(&req.skeleton) {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) {
                let sk = &v["skeleton"];
                version = sk["spine"].as_str().map(str::to_string);
                if width <= 0 {
                    width = sk["width"].as_f64().unwrap_or(0.0).round() as i32;
                }
                if height <= 0 {
                    height = sk["height"].as_f64().unwrap_or(0.0).round() as i32;
                }
            }
        }
    } else if ext == "skel" {
        let data = std::fs::read(&req.skeleton)
            .map_err(|e| Error::Io(format!("读 {} 失败：{e}", req.skeleton.display())))?;
        match read_binary_meta(&data) {
            Ok(meta) => {
                if width <= 0 {
                    width = meta.width.round() as i32;
                }
                if height <= 0 {
                    height = meta.height.round() as i32;
                }
                version = Some(meta.version);
            }
            Err(e) if width > 0 && height > 0 => {
                eprintln!("Spine .skel 元数据读取失败（沿用显式尺寸）：{e}");
            }
            Err(e) => return Err(e),
        }
    } else if ext == "json" {
        // 显式尺寸已给齐时仍记录版本，便于报告。
        if let Ok(text) = std::fs::read_to_string(&req.skeleton) {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) {
                version = v["skeleton"]["spine"].as_str().map(str::to_string);
            }
        }
    }

    let mut require = Vec::new();
    let atlas = if let Some(src) = &req.atlas {
        let name = file_name(src)?;
        let r = import(&ImportRequest {
            project: req.project.clone(),
            package: req.package.clone(),
            kind: AssetKind::Misc,
            source: src.clone(),
            path: path.clone(),
            name: Some(name),
            exported: false,
            attrs: vec![],
        })?;
        require.push(r.id.clone());
        Some(r)
    } else {
        None
    };

    let mut textures = Vec::new();
    for src in &req.textures {
        let name = file_name(src)?;
        let r = import(&ImportRequest {
            project: req.project.clone(),
            package: req.package.clone(),
            kind: AssetKind::Image,
            source: src.clone(),
            path: path.clone(),
            name: Some(name),
            exported: false,
            attrs: vec![],
        })?;
        require.push(r.id.clone());
        textures.push(r);
    }

    let atlas_names = req.atlas_names.clone().or_else(|| {
        req.atlas
            .as_ref()
            .and_then(|p| p.file_stem())
            .and_then(|s| s.to_str())
            .map(str::to_string)
    });
    let mut attrs = vec![
        ("width".into(), width.to_string()),
        ("height".into(), height.to_string()),
        (
            "require".into(),
            require.join(","),
        ),
        (
            "atlasNames".into(),
            atlas_names.unwrap_or_default(),
        ),
        ("anchor".into(), req.anchor.clone()),
    ];
    attrs.retain(|(k, v)| k != "atlasNames" || !v.is_empty());
    let spine_id = register_entry(
        &pkg_dir,
        "spine",
        &skel_name,
        &path,
        req.exported,
        &attrs,
    )?;
    Ok(SpineReport {
        spine_id,
        skeleton: skel_name,
        atlas,
        textures,
        require,
        width,
        height,
        version,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn varint(mut n: u32, out: &mut Vec<u8>) {
        loop {
            let mut b = (n & 0x7f) as u8;
            n >>= 7;
            if n != 0 {
                b |= 0x80;
            }
            out.push(b);
            if n == 0 {
                break;
            }
        }
    }

    fn string(s: &str, out: &mut Vec<u8>) {
        varint(s.len() as u32 + 1, out);
        out.extend_from_slice(s.as_bytes());
    }

    fn f32(v: f32, out: &mut Vec<u8>) {
        out.extend_from_slice(&v.to_be_bytes());
    }

    fn skel_4(w: f32, h: f32) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&[0, 0, 0, 1]);
        out.extend_from_slice(&[0, 0, 0, 0]);
        string("4.2.33", &mut out);
        f32(12.5, &mut out);
        f32(-4.0, &mut out);
        f32(w, &mut out);
        f32(h, &mut out);
        f32(1.0, &mut out);
        out.push(0);
        out
    }

    fn skel_3(w: f32, h: f32) -> Vec<u8> {
        let mut out = Vec::new();
        string("0f1e2d3c4b5a6978", &mut out);
        string("3.8.99", &mut out);
        f32(0.0, &mut out);
        f32(0.0, &mut out);
        f32(w, &mut out);
        f32(h, &mut out);
        out.push(0);
        out
    }

    #[test]
    fn reads_spine_binary_header_3_and_4() {
        let meta = read_binary_meta(&skel_4(100.4, 200.6)).unwrap();
        assert_eq!(meta.version, "4.2.33");
        assert_eq!(meta.x, 12.5);
        assert_eq!(meta.y, -4.0);
        assert_eq!((meta.width, meta.height), (100.4, 200.6));

        let meta = read_binary_meta(&skel_3(64.0, 128.0)).unwrap();
        assert_eq!(meta.version, "3.8.99");
        assert_eq!((meta.width, meta.height), (64.0, 128.0));

        assert!(read_binary_meta(b"not-a-skeleton").is_err());
    }

    #[test]
    fn spine_import_reads_skel_size() {
        let root = std::env::temp_dir().join(format!(
            "fgui-spine-skel-{}-{}",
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
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<packageDescription id=\"testpkg\">\n  <resources>\n  </resources>\n</packageDescription>\n",
        )
        .unwrap();
        let skel = root.join("hero.skel");
        std::fs::write(&skel, skel_4(100.4, 200.6)).unwrap();
        let r = import_spine(&SpineRequest {
            project: root.clone(),
            package: "Test".into(),
            path: "/spine/".into(),
            skeleton: skel,
            atlas: None,
            textures: Vec::new(),
            width: 0,
            height: 0,
            anchor: "50,190".into(),
            atlas_names: None,
            exported: false,
        })
        .unwrap();
        assert_eq!((r.width, r.height), (100, 201));
        assert_eq!(r.version.as_deref(), Some("4.2.33"));
        let xml = std::fs::read_to_string(pkg.join("package.xml")).unwrap();
        assert!(xml.contains("width=\"100\""), "{xml}");
        assert!(xml.contains("height=\"201\""), "{xml}");
    }

    #[test]
    fn spine_import_registers_require() {
        let root = std::env::temp_dir().join(format!(
            "fgui-spine-{}-{}",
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
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<packageDescription id=\"testpkg\">\n  <resources>\n  </resources>\n</packageDescription>\n",
        ).unwrap();
        let skel = root.join("hero.json");
        let atlas = root.join("hero.atlas");
        let tex = root.join("hero.png");
        std::fs::write(&skel, br#"{"skeleton":{"width":100.2,"height":200.6}}"#).unwrap();
        std::fs::write(&atlas, b"atlas").unwrap();
        std::fs::write(&tex, b"png").unwrap();
        let r = import_spine(&SpineRequest {
            project: root.clone(),
            package: "Test".into(),
            path: "/spine/".into(),
            skeleton: skel,
            atlas: Some(atlas),
            textures: vec![tex],
            width: 0,
            height: 0,
            anchor: "50,190".into(),
            atlas_names: Some("hero".into()),
            exported: false,
        })
        .unwrap();
        assert_eq!(r.require.len(), 2);
        let xml = std::fs::read_to_string(pkg.join("package.xml")).unwrap();
        assert!(xml.contains("<spine "));
        assert!(xml.contains("atlasNames=\"hero\""));
        assert!(xml.contains("width=\"100\""));
        assert!(xml.contains("height=\"201\""));
        assert!(xml.contains("require=\""));
        assert!(xml.contains("<misc "));
        assert!(xml.contains("<image "));
        assert!(root.join("assets/Test/spine/hero.json").is_file());
    }
}
