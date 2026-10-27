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

pub fn import_spine(req: &SpineRequest) -> Result<SpineReport, Error> {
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

    // JSON skeleton 自带画布尺寸；未显式给 --width/--height 时直接读取。
    let mut width = req.width;
    let mut height = req.height;
    if (width <= 0 || height <= 0) && ext == "json" {
        if let Ok(text) = std::fs::read_to_string(&req.skeleton) {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) {
                let sk = &v["skeleton"];
                if width <= 0 {
                    width = sk["width"].as_f64().unwrap_or(0.0).round() as i32;
                }
                if height <= 0 {
                    height = sk["height"].as_f64().unwrap_or(0.0).round() as i32;
                }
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
    })
}

#[cfg(test)]
mod tests {
    use super::*;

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
