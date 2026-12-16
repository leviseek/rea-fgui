//! Read-only skeleton metadata for the editor. No atlas or texture decoding required.
use crate::Error;
use serde_json::Value;
use std::{io::Read, path::Path};

#[derive(Debug)]
pub struct SkeletonInfo {
    pub version: String,
    pub size: [f64; 2],
    pub bones: usize,
    pub animations: Vec<String>,
    pub binary: bool,
}

pub fn inspect(path: &Path, kind: &str) -> Result<SkeletonInfo, Error> {
    let binary = kind == "spine"
        && path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("skel"));
    let limit = if binary { 4096 } else { 16 * 1024 * 1024 };
    let mut bytes = Vec::new();
    std::fs::File::open(path)?
        .take(limit + 1)
        .read_to_end(&mut bytes)?;
    parse(&bytes, kind, binary)
}
fn parse(bytes: &[u8], kind: &str, binary: bool) -> Result<SkeletonInfo, Error> {
    if binary {
        let meta = crate::spine::read_binary_meta(bytes)?;
        return Ok(SkeletonInfo {
            version: meta.version,
            size: [meta.width.into(), meta.height.into()],
            bones: 0,
            animations: vec![],
            binary: true,
        });
    }
    if bytes.len() > 16 * 1024 * 1024 {
        return Err(Error::Invalid("骨骼 JSON 超过 16 MiB，跳过解析".into()));
    }
    let root: Value =
        serde_json::from_slice(bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(bytes))
            .map_err(|e| Error::Invalid(format!("骨骼 JSON 无法解析：{e}")))?;
    let mut names = std::collections::BTreeSet::new();
    let (version, bounds, bones) = match kind {
        "spine" if root["bones"].is_array() || root["animations"].is_object() => {
            if let Some(animations) = root["animations"].as_object() {
                names.extend(animations.keys().cloned());
            }
            (
                &root["skeleton"]["spine"],
                &root["skeleton"],
                root["bones"].as_array().map_or(0, Vec::len),
            )
        }
        "dragonbones" => {
            let arms = root["armature"]
                .as_array()
                .filter(|v| !v.is_empty())
                .ok_or_else(|| Error::Invalid("DragonBones 缺少骨架".into()))?;
            let mut bones = 0;
            for arm in arms {
                bones += arm["bone"].as_array().map_or(0, Vec::len);
                if let Some(animations) = arm["animation"].as_array() {
                    names.extend(
                        animations
                            .iter()
                            .filter_map(|a| a["name"].as_str().map(str::to_owned)),
                    );
                }
            }
            (&root["version"], &arms[0]["aabb"], bones)
        }
        _ => return Err(Error::Invalid("无法识别骨骼格式".into())),
    };
    let size = ["width", "height"].map(|key| bounds[key].as_f64().unwrap_or_default());
    Ok(SkeletonInfo {
        version: version.as_str().unwrap_or("未知版本").to_owned(),
        size,
        bones,
        animations: names.into_iter().filter(|s| !s.trim().is_empty()).collect(),
        binary: false,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn animation_names_and_bounds() {
        let meta=parse(br#"{"skeleton":{"spine":"4.2","width":120,"height":80},"bones":[{}],"animations":{"run":{},"idle":{}}}"#,"spine",false).unwrap();
        assert_eq!(meta.animations, ["idle", "run"]);
        assert_eq!(meta.size, [120., 80.]);
        assert_eq!(meta.bones, 1);
        let meta=parse(br#"{"version":"5.5","armature":[{"bone":[{}],"aabb":{"width":85},"animation":[{"name":"walk"}]},{"animation":[{"name":"walk"},{"name":"fly"}]}]}"#,"dragonbones",false).unwrap();
        assert_eq!(meta.animations, ["fly", "walk"]);
        assert_eq!(meta.size[0], 85.);
        assert_eq!(meta.version, "5.5");
        assert!(parse(b"invalid", "spine", false).is_err());
    }
    #[test]
    fn reads_binary_header_without_inventing_animations() {
        let mut data = vec![0; 8];
        data.push(7);
        data.extend(b"4.2.33");
        for value in [0f32, 0., 55., 90.] {
            data.extend(value.to_be_bytes());
        }
        let meta = parse(&data, "spine", true).unwrap();
        assert!(meta.binary);
        assert_eq!(meta.size, [55., 90.]);
        assert_eq!(meta.version, "4.2.33");
        assert!(meta.animations.is_empty());
        assert!(parse(&data[..10], "spine", true).is_err());
    }
}
