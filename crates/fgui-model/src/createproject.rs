//! 新建工程：生成 FGUI 工程骨架（.fairy + settings + assets 包）。
//!
//! 只在目标目录不存在（或为空）时创建；随后复用 `create_package` /
//! `create_component` 建一个可直接打开的默认包与空组件。所有文件走原子写。

use crate::{Error, Project, Result};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize)]
pub struct CreateProjectReport {
    pub root: String,
    pub name: String,
    pub project_type: String,
    pub package: String,
    pub component: String,
}

fn fnv64(s: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

fn project_id(seed: &str) -> String {
    let mut out = String::with_capacity(32);
    let mut n = fnv64(seed);
    for i in 0..4 {
        n ^= fnv64(&format!("{seed}:{i}"));
        out.push_str(&format!("{n:016x}"));
    }
    out.truncate(32);
    out
}

fn write_json(path: &Path, value: serde_json::Value) -> Result<()> {
    let text = serde_json::to_string_pretty(&value)
        .map_err(|e| Error::Invalid(format!("settings JSON 序列化失败：{e}")))?;
    crate::write_atomic(path, format!("{text}\n").as_bytes())
}

fn validate_name(name: &str) -> Result<()> {
    let name = name.trim();
    if name.is_empty() {
        return Err(Error::Invalid("项目名不能为空".into()));
    }
    if name == "." || name == ".." || name.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|'])
    {
        return Err(Error::Invalid(format!("非法项目名：{name}")));
    }
    Ok(())
}

fn validate_type(project_type: &str) -> Result<()> {
    if project_type.trim().is_empty() {
        return Err(Error::Invalid("项目类型不能为空".into()));
    }
    Ok(())
}

/// 在 `parent_dir` 下创建名为 `name` 的工程目录。
pub fn create_project(
    parent_dir: &Path,
    name: &str,
    project_type: &str,
) -> Result<CreateProjectReport> {
    let name = name.trim();
    validate_name(name)?;
    let project_type = project_type.trim();
    validate_type(project_type)?;

    let root: PathBuf = parent_dir.join(name);
    if root.exists() {
        let empty = std::fs::read_dir(&root)
            .map(|mut it| it.next().is_none())
            .unwrap_or(false);
        if !empty {
            return Err(Error::Invalid(format!(
                "目标目录已存在且不为空：{}",
                root.display()
            )));
        }
    }
    std::fs::create_dir_all(root.join("assets"))?;
    std::fs::create_dir_all(root.join("settings"))?;

    let seed = format!(
        "{}:{}:{}",
        root.display(),
        name,
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    );
    let id = project_id(&seed);
    let fairy = format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<projectDescription id=\"{id}\" type=\"{}\" version=\"3.0\"/>\n",
        project_type.replace('"', "&quot;")
    );
    firmware_file(&root, name, fairy.as_bytes())?;

    write_json(
        &root.join("settings/Adaptation.json"),
        serde_json::json!({
            "scaleMode": "ScaleWithScreenSize",
            "screenMathMode": "MatchWidthOrHeight",
            "designResolutionX": 1280,
            "designResolutionY": 720,
            "devices": [],
            "fileName": "Adaptation"
        }),
    )?;
    write_json(
        &root.join("settings/Common.json"),
        serde_json::json!({
            "font": "",
            "fontSize": 12,
            "textColor": "#bdbdbd",
            "fontAdjustment": false,
            "colorScheme": [],
            "fontSizeScheme": [],
            "fontScheme": [],
            "scrollBars": {
                "horizontal": "",
                "vertical": "",
                "defaultDisplay": "visible"
            },
            "tipsRes": "",
            "buttonClickSound": "",
            "pivot": "default",
            "fileName": "Common"
        }),
    )?;
    write_json(
        &root.join("settings/Publish.json"),
        serde_json::json!({
            "path": "../assets",
            "branchPath": "",
            "fileExtension": "bytes",
            "packageCount": 1,
            "compressDesc": true,
            "binaryFormat": true,
            "jpegQuality": 80,
            "compressPNG": false,
            "codeGeneration": {
                "allowGenCode": true,
                "codePath": "",
                "classNamePrefix": "",
                "memberNamePrefix": "",
                "packageName": "",
                "ignoreNoname": true,
                "getMemberByName": false,
                "codeType": ""
            },
            "includeHighResolution": 5,
            "branchProcessing": 0,
            "atlasSetting": {
                "maxSize": 2048,
                "paging": true,
                "sizeOption": "pot",
                "forceSquare": false,
                "allowRotation": true,
                "trimImage": true
            },
            "include2x": true,
            "include3x": false,
            "include4x": true,
            "fileName": "Publish"
        }),
    )?;
    write_json(
        &root.join("settings/CustomProperties.json"),
        serde_json::json!({}),
    )?;
    write_json(
        &root.join("settings/i18n.json"),
        serde_json::json!({ "langFiles": [] }),
    )?;

    let project = Project::open(&root)?;
    project.create_package("Package1")?;
    // 新建包后重新载入索引，create_component 才能看到这个包。
    let project = Project::open(&root)?;
    project.create_component("Package1", "Main", "/", 800, 600, None)?;

    Ok(CreateProjectReport {
        root: root.display().to_string(),
        name: name.to_string(),
        project_type: project_type.to_string(),
        package: "Package1".into(),
        component: "Main.xml".into(),
    })
}

/// `.fairy` 文件名跟随工程名；官方编辑器按目录里的 `.fairy` 打开。
fn firmware_file(root: &Path, name: &str, bytes: &[u8]) -> Result<()> {
    let path = root.join(format!("{name}.fairy"));
    crate::write_atomic(&path, bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_openable_project_with_default_package() {
        let parent = std::env::temp_dir().join(format!(
            "fgui-createproject-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&parent).unwrap();
        let r = create_project(&parent, "ProbeProj", "Unity").unwrap();
        assert!(Path::new(&r.root).is_dir());
        assert!(Path::new(&r.root)
            .join("assets/Package1/package.xml")
            .is_file());
        assert!(Path::new(&r.root)
            .join("assets/Package1/Main.xml")
            .is_file());
        assert!(Path::new(&r.root)
            .join("settings/Adaptation.json")
            .is_file());
        let p = Project::open(Path::new(&r.root)).unwrap();
        assert_eq!(p.packages.len(), 1);
        let text =
            std::fs::read_to_string(Path::new(&r.root).join("assets/Package1/Main.xml")).unwrap();
        assert!(text.contains("<component size=\"800,600\">"));
        assert!(text.contains("<displayList>"));
        let fairy = std::fs::read_to_string(Path::new(&r.root).join("ProbeProj.fairy")).unwrap();
        assert!(fairy.contains("type=\"Unity\""));
    }

    #[test]
    fn refuses_non_empty_target() {
        let parent = std::env::temp_dir().join(format!(
            "fgui-createproject-full-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let target = parent.join("Taken");
        std::fs::create_dir_all(&target).unwrap();
        std::fs::write(target.join("x.txt"), "x").unwrap();
        assert!(create_project(&parent, "Taken", "Unity").is_err());
    }
}
#[derive(Debug, Clone, Serialize)]
pub struct ProjectMeta {
    pub root: String,
    pub name: String,
    pub project_type: String,
    pub id: String,
    pub version: String,
}

fn fairy_file(root: &Path) -> Result<PathBuf> {
    let mut hits: Vec<PathBuf> = std::fs::read_dir(root)?
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.is_file()
                && p.extension()
                    .map(|e| e.eq_ignore_ascii_case("fairy"))
                    .unwrap_or(false)
        })
        .collect();
    hits.sort();
    hits.into_iter()
        .next()
        .ok_or_else(|| Error::NotFound(format!("{} 下没有 .fairy 描述文件", root.display())))
}

/// 读 `.fairy`（项目名取描述文件名，类型/版本取 projectDescription 属性）。
pub fn read_project_meta(root: &Path) -> Result<ProjectMeta> {
    let file = fairy_file(root)?;
    let text = std::fs::read_to_string(&file)?;
    let doc = fgui_xml::parse(&text)?;
    if doc.root.name != "projectDescription" {
        return Err(Error::Invalid(
            "`.fairy` 根节点不是 projectDescription".into(),
        ));
    }
    Ok(ProjectMeta {
        root: root.display().to_string(),
        name: file
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default(),
        project_type: doc.root.attr("type").unwrap_or("Unity").to_string(),
        id: doc.root.attr("id").unwrap_or_default().to_string(),
        version: doc.root.attr("version").unwrap_or("3.0").to_string(),
    })
}

/// 只写 projectDescription 的 type 属性；其它字节保持原样。
pub fn write_project_type(root: &Path, project_type: &str) -> Result<ProjectMeta> {
    let project_type = project_type.trim();
    if project_type.is_empty() {
        return Err(Error::Invalid("项目类型不能为空".into()));
    }
    let file = fairy_file(root)?;
    let text = std::fs::read_to_string(&file)?;
    let mut doc = fgui_xml::parse(&text)?;
    if let Some(a) = doc.root.attrs.iter_mut().find(|a| a.name == "type") {
        a.value = project_type.to_string();
        a.raw = fgui_xml::escape(project_type);
    } else {
        doc.root.attrs.push(fgui_xml::Attr {
            name: "type".into(),
            raw: fgui_xml::escape(project_type),
            value: project_type.to_string(),
        });
    }
    crate::write_atomic(&file, fgui_xml::write_raw(&doc).as_bytes())?;
    read_project_meta(root)
}
