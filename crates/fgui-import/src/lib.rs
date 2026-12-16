//! FGUI 资产导入：把外部图片/字体/音频复制进包并登记 `package.xml`。
//!
//! 只做“资源登记 + 文件落盘”，不解析 PSD/Spine 的专有结构；这些后续在
//! 各自的 importer 中扩展。所有写入保留原 `package.xml` 的缩进与行尾风格。

use fgui_xml::{escape, parse};
use std::collections::HashSet;

pub mod dragonbones;
pub mod psd;
pub mod psd_meta;
pub mod psd_text;
pub mod psd_tree;
pub mod skeleton;
pub mod spine;
pub mod txn;
pub use dragonbones::{import_dragonbones, DragonBonesReport, DragonBonesRequest};
pub use psd::{import_psd, PsdReport, PsdRequest};
pub use spine::{import_spine, SpineReport, SpineRequest};
use std::fmt;
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub enum Error {
    Io(String),
    Invalid(String),
    Conflict(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(m) => write!(f, "io: {m}"),
            Error::Invalid(m) => write!(f, "invalid: {m}"),
            Error::Conflict(m) => write!(f, "conflict: {m}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e.to_string())
    }
}

impl From<fgui_model::Error> for Error {
    fn from(e: fgui_model::Error) -> Self {
        Error::Io(e.to_string())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetKind {
    Image,
    Font,
    Sound,
    Movieclip,
    Misc,
}

impl AssetKind {
    pub fn xml_name(self) -> &'static str {
        match self {
            AssetKind::Image => "image",
            AssetKind::Font => "font",
            AssetKind::Sound => "sound",
            AssetKind::Movieclip => "movieclip",
            AssetKind::Misc => "misc",
        }
    }

    #[allow(clippy::should_implement_trait)]
    pub fn from_str(s: &str) -> Result<Self, Error> {
        match s {
            "image" | "img" => Ok(Self::Image),
            "font" | "ttf" | "fnt" => Ok(Self::Font),
            "sound" | "audio" => Ok(Self::Sound),
            "movieclip" | "mc" => Ok(Self::Movieclip),
            "misc" | "other" => Ok(Self::Misc),
            _ => Err(Error::Invalid(format!(
                "未知资产类型 {s}（支持 image/font/sound/movieclip/misc）"
            ))),
        }
    }

    pub fn allowed_ext(self) -> &'static [&'static str] {
        match self {
            Self::Image => &["png", "jpg", "jpeg", "svg", "webp", "gif"],
            Self::Font => &["ttf", "otf", "ttc", "fnt"],
            Self::Sound => &["wav", "mp3", "ogg"],
            Self::Movieclip => &["jta"],
            Self::Misc => &[],
        }
    }
}

#[derive(Debug, Clone)]
pub struct ImportRequest {
    pub project: PathBuf,
    pub package: String,
    pub kind: AssetKind,
    pub source: PathBuf,
    /// 包内目录，例如 `/images/`；默认 `/`
    pub path: String,
    /// 目标文件名；默认取源文件名
    pub name: Option<String>,
    pub exported: bool,
    /// 额外 XML 属性（按给定顺序写在 exported 后）
    pub attrs: Vec<(String, String)>,
}

#[derive(Debug, serde::Serialize)]
pub struct ImportReport {
    pub id: String,
    pub name: String,
    pub path: String,
    pub file: String,
    pub kind: String,
}

fn base36(mut n: u64) -> String {
    const A: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let mut s = Vec::new();
    for _ in 0..5 {
        s.push(A[(n % 36) as usize] as char);
        n /= 36;
    }
    s.iter().rev().collect()
}

fn fnv(s: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

fn next_id(existing: &HashSet<String>, seed: &str) -> String {
    let mut n = fnv(seed);
    loop {
        let id = base36(n);
        if !existing.contains(&id) {
            return id;
        }
        n = n.wrapping_add(1);
    }
}

pub(crate) fn normalize_path(path: &str) -> Result<String, Error> {
    let p = path.trim();
    if p.is_empty() || p == "/" {
        return Ok("/".into());
    }
    if !p.starts_with('/') {
        return Err(Error::Invalid(format!("包内路径必须以 / 开头：{p}")));
    }
    if p.split('/').any(|s| s == "..") {
        return Err(Error::Invalid(format!("包内路径不能包含 ..：{p}")));
    }
    let mut p = p.to_string();
    if !p.ends_with('/') {
        p.push('/');
    }
    Ok(p)
}

fn validate_name(name: &str) -> Result<(), Error> {
    if name.is_empty() || name.contains(['/', '\\']) || name == "." || name == ".." {
        return Err(Error::Invalid(format!("非法文件名：{name}")));
    }
    if !name.is_ascii() {
        return Err(Error::Invalid(format!(
            "FGUI 资源名必须是 ASCII：{name}（中文名请先重命名）"
        )));
    }
    Ok(())
}

fn xml_attr(out: &mut String, key: &str, value: &str) {
    out.push(' ');
    out.push_str(key);
    out.push_str("=\"");
    out.push_str(&escape(value));
    out.push('"');
}

/// 导入一个资产并登记到包；返回分配到的 id。
pub fn import(req: &ImportRequest) -> Result<ImportReport, Error> {
    let pkg_dir = req.project.join("assets").join(&req.package);
    let pkg_file = pkg_dir.join("package.xml");
    if !pkg_file.is_file() {
        return Err(Error::Invalid(format!(
            "找不到 {}（包名或工程路径错误）",
            pkg_file.display()
        )));
    }
    let src_name = req
        .source
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(|| Error::Invalid("源文件没有文件名".into()))?;
    let name = req.name.clone().unwrap_or_else(|| src_name.to_string());
    validate_name(&name)?;
    let ext = Path::new(&name)
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if req.kind != AssetKind::Misc && !req.kind.allowed_ext().contains(&ext.as_str()) {
        return Err(Error::Invalid(format!(
            "{} 不支持扩展名 .{ext}",
            req.kind.xml_name()
        )));
    }
    if !req.source.is_file() {
        return Err(Error::Invalid(format!(
            "源文件不存在：{}",
            req.source.display()
        )));
    }
    let path = normalize_path(&req.path)?;
    let target_dir = pkg_dir.join(path.trim_start_matches('/'));
    let target = target_dir.join(&name);
    if target.exists() && target != req.source {
        return Err(Error::Conflict(format!("目标已存在：{}", target.display())));
    }

    let text = std::fs::read_to_string(&pkg_file)?;
    let doc = parse(&text).map_err(|e| Error::Invalid(format!("package.xml: {e}")))?;
    let mut ids = HashSet::new();
    let mut names = HashSet::new();
    for e in doc.root.elems().flat_map(|e| e.elems()) {
        if let Some(id) = e.attr("id") {
            ids.insert(id.to_string());
        }
        if let (Some(p), Some(n)) = (e.attr("path"), e.attr("name")) {
            names.insert((p.to_string(), n.to_string()));
        }
    }
    if names.contains(&(path.clone(), name.clone())) {
        return Err(Error::Conflict(format!("资源已登记：{path}{name}")));
    }
    let id = next_id(&ids, &format!("{}:{}:{}", req.package, path, name));

    std::fs::create_dir_all(&target_dir)?;
    if target != req.source {
        std::fs::copy(&req.source, &target)?;
    }

    let mut line = String::new();
    line.push('<');
    line.push_str(req.kind.xml_name());
    xml_attr(&mut line, "id", &id);
    xml_attr(&mut line, "name", &name);
    xml_attr(&mut line, "path", &path);
    if req.exported {
        xml_attr(&mut line, "exported", "true");
    }
    for (k, v) in &req.attrs {
        xml_attr(&mut line, k, v);
    }
    line.push_str("/>");

    let crlf = text.contains("\r\n");
    let close = "</resources>";
    let pos = text
        .rfind(close)
        .ok_or_else(|| Error::Invalid("package.xml 缺少 </resources>".into()))?;
    let line_start = text[..pos].rfind('\n').map(|i| i + 1).unwrap_or(pos);
    let close_indent = &text[line_start..pos];
    let indent = if close_indent.trim().is_empty() {
        format!("{close_indent}  ")
    } else {
        "    ".to_string()
    };
    let nl = if crlf { "\r\n" } else { "\n" };
    let mut out = String::with_capacity(text.len() + line.len() + 32);
    out.push_str(&text[..line_start]);
    out.push_str(&indent);
    out.push_str(&line);
    out.push_str(nl);
    out.push_str(&text[line_start..]);
    fgui_model::write_atomic(&pkg_file, out.as_bytes())?;

    // 重新解析一次，保证登记后仍是合法 XML。
    let check = std::fs::read_to_string(&pkg_file)?;
    parse(&check).map_err(|e| Error::Invalid(format!("写入后 package.xml 非法：{e}")))?;

    Ok(ImportReport {
        id,
        name,
        path,
        file: target.to_string_lossy().replace('\\', "/"),
        kind: req.kind.xml_name().into(),
    })
}

/// 导入单个资产并立即跑 FGUI 校验；新增 error 级问题时回滚本次新增文件。
pub fn import_checked(req: &ImportRequest) -> Result<ImportReport, Error> {
    let pkg_dir = req.project.join("assets").join(&req.package);
    if !pkg_dir.join("package.xml").is_file() {
        return import(req);
    }
    txn::import_guarded(&req.project, &pkg_dir, || import(req))
}

/// 直接登记一个资源项（不复制文件）。供 PSD/Spine 等专用 importer 复用。
pub fn register_entry(
    package_dir: &Path,
    kind: &str,
    name: &str,
    path: &str,
    exported: bool,
    attrs: &[(String, String)],
) -> Result<String, Error> {
    validate_name(name)?;
    let path = normalize_path(path)?;
    let pkg_file = package_dir.join("package.xml");
    let text = std::fs::read_to_string(&pkg_file)?;
    let doc = parse(&text).map_err(|e| Error::Invalid(format!("package.xml: {e}")))?;
    let mut ids = HashSet::new();
    let mut names = HashSet::new();
    for e in doc.root.elems().flat_map(|e| e.elems()) {
        if let Some(id) = e.attr("id") {
            ids.insert(id.to_string());
        }
        if let (Some(p), Some(n)) = (e.attr("path"), e.attr("name")) {
            names.insert((p.to_string(), n.to_string()));
        }
    }
    if names.contains(&(path.clone(), name.to_string())) {
        return Err(Error::Conflict(format!("资源已登记：{path}{name}")));
    }
    let id = next_id(&ids, &format!("{kind}:{path}:{name}"));
    let mut line = String::new();
    line.push('<');
    line.push_str(kind);
    xml_attr(&mut line, "id", &id);
    xml_attr(&mut line, "name", name);
    xml_attr(&mut line, "path", &path);
    if exported {
        xml_attr(&mut line, "exported", "true");
    }
    for (k, v) in attrs {
        xml_attr(&mut line, k, v);
    }
    line.push_str("/>");
    let close = "</resources>";
    let pos = text
        .rfind(close)
        .ok_or_else(|| Error::Invalid("package.xml 缺少 </resources>".into()))?;
    let line_start = text[..pos].rfind('\n').map(|i| i + 1).unwrap_or(pos);
    let close_indent = &text[line_start..pos];
    let indent = if close_indent.trim().is_empty() {
        format!("{close_indent}  ")
    } else {
        "    ".to_string()
    };
    let nl = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut out = String::with_capacity(text.len() + line.len() + 32);
    out.push_str(&text[..line_start]);
    out.push_str(&indent);
    out.push_str(&line);
    out.push_str(nl);
    out.push_str(&text[line_start..]);
    fgui_model::write_atomic(&pkg_file, out.as_bytes())?;
    let check = std::fs::read_to_string(&pkg_file)?;
    parse(&check).map_err(|e| Error::Invalid(format!("写入后 package.xml 非法：{e}")))?;
    Ok(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_project(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!(
            "fgui-import-{tag}-{}-{}",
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
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\r\n<packageDescription id=\"testpkg\">\r\n  <resources>\r\n  </resources>\r\n  <publish name=\"Test\"/>\r\n</packageDescription>\r\n",
        )
        .unwrap();
        root
    }

    #[test]
    fn imports_font_and_image_preserving_crlf() {
        let root = temp_project("font");
        let font = root.join("font.ttf");
        std::fs::write(&font, b"fake-ttf").unwrap();
        let r = import(&ImportRequest {
            project: root.clone(),
            package: "Test".into(),
            kind: AssetKind::Font,
            source: font,
            path: "/fonts/".into(),
            name: None,
            exported: true,
            attrs: vec![
                ("renderMode".into(), "sdfaa".into()),
                ("samplePointSize".into(), "90".into()),
            ],
        })
        .unwrap();
        assert_eq!(r.name, "font.ttf");
        assert_eq!(r.path, "/fonts/");
        assert!(root.join(&r.file).is_file());
        let text = std::fs::read_to_string(root.join("assets/Test/package.xml")).unwrap();
        assert!(text.contains("<font id=\""));
        assert!(text.contains("renderMode=\"sdfaa\""));
        assert!(text.contains("\r\n"));
        parse(&text).unwrap();

        let img = root.join("bg.png");
        std::fs::write(&img, b"fake-png").unwrap();
        let r2 = import(&ImportRequest {
            project: root,
            package: "Test".into(),
            kind: AssetKind::Image,
            source: img,
            path: "/images/".into(),
            name: None,
            exported: false,
            attrs: vec![],
        })
        .unwrap();
        assert!(r2.id != r.id);
        assert!(r2.file.ends_with("images/bg.png"));
    }
}
