//! 从工程 XML 发布一个包：MCP 与 HTTP 共用的高层入口。
//!
//! `from_scratch=true` 时不借基线（图集布局/构造数据全部现算），写给 MCP/HTTP 的
//! “发布”动作；`false` 时必须给 baseline，借它的图集布局与 component rawData。
//! 写出走 `fgui_model::write_atomic`（临时文件 + fsync + rename）。

use crate::{decode, encode, xmlpkg, Error};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub struct Request<'a> {
    pub project: &'a Path,
    pub package: &'a str,
    /// 官方 `<Pkg>_fui.bytes`；`from_scratch=false` 时必填
    pub baseline: Option<&'a [u8]>,
    pub from_scratch: bool,
    pub out: &'a Path,
    /// 自动生成图集时写出 atlas0.png 的路径（可选）
    pub atlas_png: Option<&'a Path>,
    pub branches: Option<&'a [String]>,
    /// 分支发布模式；`None` = 普通（不含分支）发布
    pub branch_mode: Option<crate::branch::BranchMode>,
    /// merged 模式的活跃分支
    pub branch: Option<&'a str>,
    /// 显式资源 id 映射（分支覆盖等）；键值均为 8 位字母数字
    pub id_map: Option<&'a HashMap<String, String>>,
    /// 当前编辑器把 rotated sprite 的 rect 写成 `(x,y,h,w)`
    pub rotated_wh: bool,
}

#[derive(Debug)]
pub struct Outcome {
    pub bytes: usize,
    pub from_scratch: bool,
}

pub fn from_xml(req: &Request) -> Result<Outcome, Error> {
    let baseline = req.baseline.map(decode::decode).transpose()?;
    if !req.from_scratch && baseline.is_none() {
        return Err(Error::Format(
            "from_scratch=false 时必须提供 baseline".into(),
        ));
    }
    let layout = baseline.as_ref().map(xmlpkg::Layout::from_package);
    let constructs = baseline.as_ref().map(xmlpkg::Constructs::from_package);
    let exclude = std::collections::HashSet::new();
    let opts = xmlpkg::Options {
        project: req.project,
        package: req.package,
        layout: layout.as_ref(),
        atlas_page: None,
        atlas_order: None,
        atlas_png: req.atlas_png,
        atlas_auto: req.from_scratch,
        generate_raw: req.from_scratch,
        constructs: constructs.as_ref(),
        exclude: &exclude,
        branches: req.branches,
    };
    // Old Cocos baselines also exist with Unity-style rects and atlas orientation.
    let clockwise = req.rotated_wh
        && fgui_model::createproject::read_project_meta(req.project)
            .is_ok_and(|m| m.project_type.eq_ignore_ascii_case("CocosCreator"));
    let mut built = match req.branch_mode {
        None => xmlpkg::build_impl(&opts, None, clockwise)?,
        Some(mode) => {
            let plan = crate::branch::discover(req.project, req.package)?;
            let ctx = crate::branch::BranchContext {
                mode,
                plan: &plan,
                active: req.branch,
            };
            xmlpkg::build_impl(&opts, Some(&ctx), clockwise)?
        }
    };
    if let Some(map) = req.id_map {
        crate::idmap::apply(&mut built, map)?;
    }
    if req.rotated_wh {
        for sprite in &mut built.sprites {
            if sprite.rotated {
                sprite.rect.swap(2, 3);
            }
        }
    }
    let bytes = encode::encode_preserving(&built)?;
    if let Some(parent) = req.out.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| Error::Io(format!("创建 {} 失败：{e}", parent.display())))?;
    }
    fgui_model::write_atomic(req.out, &bytes).map_err(|e| Error::Io(e.to_string()))?;
    Ok(Outcome {
        bytes: bytes.len(),
        from_scratch: req.from_scratch,
    })
}

/// HTTP 用：`out` 缺省为 `<project>/ui_dist/<package>.bytes`，且必须落在工程目录内。
pub fn http_out_path(project: &Path, package: &str, out: Option<&str>) -> Result<PathBuf, Error> {
    // 用绝对化的词法路径（不用 canonicalize：Windows 会带 \\?\ 前缀，和 absolute 不同形）
    let root =
        std::path::absolute(project).map_err(|e| Error::Io(format!("工程目录无法解析：{e}")))?;
    let path = match out {
        None => root.join("ui_dist").join(format!("{package}.bytes")),
        Some(p) => {
            let p = PathBuf::from(p);
            if p.is_absolute() {
                p
            } else {
                root.join(p)
            }
        }
    };
    let abs =
        std::path::absolute(&path).map_err(|e| Error::Io(format!("输出路径无法解析：{e}")))?;
    let norm = |p: &Path| PathBuf::from(p.to_string_lossy().to_lowercase());
    if !norm(&abs).starts_with(norm(&root)) {
        return Err(Error::Format(format!(
            "输出路径必须位于工程目录内：{}",
            abs.display()
        )));
    }
    Ok(abs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn http_out_path_defaults_and_confines() {
        let root = std::env::temp_dir().join(format!("fgui-pub-out-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let def = http_out_path(&root, "Basic", None).unwrap();
        assert_eq!(def.file_name().unwrap(), "Basic.bytes");
        assert!(def.starts_with(std::path::absolute(&root).unwrap()));
        assert!(http_out_path(&root, "Basic", Some("ui_dist/x.bytes")).is_ok());
        assert!(http_out_path(&root, "Basic", Some("../x.bytes")).is_err());
        let outside = std::env::temp_dir().join("fgui-pub-evil.bytes");
        assert!(http_out_path(&root, "Basic", outside.to_str()).is_err());
        let _ = std::fs::remove_dir_all(&root);
    }
}
