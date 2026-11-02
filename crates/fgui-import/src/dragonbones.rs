//! DragonBones 资源登记：skeleton JSON + texture JSON + texture PNG → `<dragonbones>`。

use crate::{import, register_entry, AssetKind, Error, ImportReport, ImportRequest};
use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct DragonBonesRequest {
    pub project: PathBuf,
    pub package: String,
    pub path: String,
    /// `*_ske.json`
    pub skeleton: PathBuf,
    /// `*_tex.json`
    pub texture_json: PathBuf,
    pub texture: PathBuf,
    pub width: i32,
    pub height: i32,
    pub anchor: String,
    pub atlas_names: String,
    pub exported: bool,
}

#[derive(Debug, Serialize)]
pub struct DragonBonesReport {
    pub dragonbones_id: String,
    pub skeleton: String,
    pub texture_json: ImportReport,
    pub texture: ImportReport,
    pub require: Vec<String>,
    pub width: i32,
    pub height: i32,
    pub version: Option<String>,
}

fn file_name(p: &Path) -> Result<String, Error> {
    p.file_name()
        .and_then(|s| s.to_str())
        .map(str::to_string)
        .ok_or_else(|| Error::Invalid(format!("没有文件名：{}", p.display())))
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

/// 导入 DragonBones 资源；结束后跑 FGUI 校验，新增 error 级问题自动回滚。
pub fn import_dragonbones(req: &DragonBonesRequest) -> Result<DragonBonesReport, Error> {
    let pkg_dir = req.project.join("assets").join(&req.package);
    if !pkg_dir.join("package.xml").is_file() {
        return Err(Error::Invalid(format!(
            "找不到包 {} 的 package.xml",
            req.package
        )));
    }
    crate::txn::import_guarded(&req.project, &pkg_dir, || import_dragonbones_inner(req))
}

fn import_dragonbones_inner(req: &DragonBonesRequest) -> Result<DragonBonesReport, Error> {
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
    if !skel_name.to_ascii_lowercase().ends_with(".json") {
        return Err(Error::Invalid("DragonBones skeleton 需要 .json".into()));
    }
    copy_file(&req.skeleton, &target_dir.join(&skel_name))?;

    // DragonBones 5.x 的 armature[0].aabb 提供骨架包围盒；未显式给尺寸时用它。
    let mut width = req.width;
    let mut height = req.height;
    let mut version = None;
    if let Ok(text) = std::fs::read_to_string(&req.skeleton) {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) {
            version = v["version"].as_str().map(str::to_string);
            if let Some(aabb) = v["armature"]
                .as_array()
                .and_then(|a| a.first())
                .map(|a| &a["aabb"])
            {
                if width <= 0 {
                    width = aabb["width"].as_f64().unwrap_or(0.0).round() as i32;
                }
                if height <= 0 {
                    height = aabb["height"].as_f64().unwrap_or(0.0).round() as i32;
                }
            }
        }
    }

    let texture_json = import(&ImportRequest {
        project: req.project.clone(),
        package: req.package.clone(),
        kind: AssetKind::Misc,
        source: req.texture_json.clone(),
        path: path.clone(),
        name: Some(file_name(&req.texture_json)?),
        exported: false,
        attrs: vec![],
    })?;
    let texture = import(&ImportRequest {
        project: req.project.clone(),
        package: req.package.clone(),
        kind: AssetKind::Image,
        source: req.texture.clone(),
        path: path.clone(),
        name: Some(file_name(&req.texture)?),
        exported: false,
        attrs: vec![],
    })?;
    let require = vec![texture_json.id.clone(), texture.id.clone()];
    let attrs = vec![
        ("width".into(), width.to_string()),
        ("height".into(), height.to_string()),
        ("require".into(), require.join(",")),
        ("atlasNames".into(), req.atlas_names.clone()),
        ("anchor".into(), req.anchor.clone()),
    ];
    let dragonbones_id = register_entry(
        &pkg_dir,
        "dragonbones",
        &skel_name,
        &path,
        req.exported,
        &attrs,
    )?;
    Ok(DragonBonesReport {
        dragonbones_id,
        skeleton: skel_name,
        texture_json,
        texture,
        require,
        width,
        height,
        version,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dragonbones_auto_size_from_armature_aabb() {
        let root = std::env::temp_dir().join(format!(
            "fgui-db-size-{}-{}",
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
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>
<packageDescription id=\"testpkg\">
  <resources>
  </resources>
</packageDescription>
",
        )
        .unwrap();
        let skel = root.join("dragon_ske.json");
        let texj = root.join("dragon_tex.json");
        let tex = root.join("dragon.png");
        std::fs::write(
            &skel,
            br#"{"version":"5.5","armature":[{"aabb":{"x":-64,"y":-10,"width":74.2,"height":20.6}}]}"#,
        )
        .unwrap();
        std::fs::write(&texj, b"{}").unwrap();
        std::fs::write(&tex, b"png").unwrap();
        let r = import_dragonbones(&DragonBonesRequest {
            project: root.clone(),
            package: "Test".into(),
            path: "/dragon/".into(),
            skeleton: skel,
            texture_json: texj,
            texture: tex,
            width: 0,
            height: 0,
            anchor: "0,0".into(),
            atlas_names: "dragon".into(),
            exported: false,
        })
        .unwrap();
        assert_eq!((r.width, r.height), (74, 21));
        assert_eq!(r.version.as_deref(), Some("5.5"));
        let xml = std::fs::read_to_string(pkg.join("package.xml")).unwrap();
        assert!(xml.contains("width=\"74\""), "{xml}");
        assert!(xml.contains("height=\"21\""), "{xml}");
    }

    #[test]
    fn dragonbones_import_registers_require() {
        let root = std::env::temp_dir().join(format!(
            "fgui-db-{}-{}",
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
        let skel = root.join("dragon_ske.json");
        let texj = root.join("dragon_tex.json");
        let tex = root.join("dragon.png");
        std::fs::write(&skel, b"{}").unwrap();
        std::fs::write(&texj, b"{}").unwrap();
        std::fs::write(&tex, b"png").unwrap();
        let r = import_dragonbones(&DragonBonesRequest {
            project: root.clone(),
            package: "Test".into(),
            path: "/dragon/".into(),
            skeleton: skel,
            texture_json: texj,
            texture: tex,
            width: 100,
            height: 200,
            anchor: "0,0".into(),
            atlas_names: "dragon".into(),
            exported: false,
        })
        .unwrap();
        assert_eq!(r.require.len(), 2);
        let xml = std::fs::read_to_string(pkg.join("package.xml")).unwrap();
        assert!(xml.contains("<dragonbones "));
        assert!(xml.contains("<misc "));
        assert!(xml.contains("<image "));
        assert!(xml.contains("atlasNames=\"dragon\""));
    }
}
