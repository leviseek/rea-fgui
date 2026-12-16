use super::*;
use std::path::Path;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plugin_scan_distinguishes_missing_and_unsafe_entries_without_running_code() {
        let dir = tempfile::tempdir().unwrap();
        let plugins = dir.path().join("plugins");
        for (name, entry) in [
            ("a", "main.lua"),
            ("b", "missing.lua"),
            ("c", "../a/main.lua"),
        ] {
            let folder = plugins.join(name);
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::write(
                folder.join("package.json"),
                format!(r#"{{"name":"{name}","version":"1.0","main":"{entry}"}}"#),
            )
            .unwrap();
        }
        std::fs::write(plugins.join("a/main.lua"), "error('do not execute')").unwrap();
        std::fs::create_dir(plugins.join("d")).unwrap();
        std::fs::write(plugins.join("d/package.json"), "{").unwrap();
        let rows = plugins_at(dir.path()).unwrap();
        assert_eq!(rows.len(), 4);
        for (row, expected) in rows
            .iter()
            .zip(["入口存在", "缺少入口", "路径无效", "清单无效"])
        {
            assert!(row.label.contains(expected), "{row:?}");
        }
        std::fs::write(plugins.join("b/missing.lua"), "").unwrap();
        assert!(plugins_at(dir.path()).unwrap()[1]
            .label
            .contains("入口存在"));
    }
    #[test]
    fn invalid_font_is_not_presented_as_a_valid_face() {
        assert!(font_details(b"invalid").is_err());
    }
    #[cfg(windows)]
    #[test]
    fn installed_font_reports_family_metrics_and_coverage() {
        let file =
            std::path::PathBuf::from(std::env::var_os("WINDIR").unwrap()).join("Fonts/arial.ttf");
        if !file.is_file() {
            return;
        }
        let details = font_details(&std::fs::read(file).unwrap()).unwrap();
        assert!(details.iter().any(|s| s.contains("Arial")));
        assert!(details.iter().any(|s| s.contains("字形数")));
        assert!(details.iter().any(|s| s.contains("A ✓")));
    }
}

fn font_details(data: &[u8]) -> Result<Vec<String>, String> {
    use ttf_parser::{name_id, Face};
    let face = Face::parse(data, 0).map_err(|_| "无法解析字体文件".to_string())?;
    let name = |id| {
        face.names()
            .into_iter()
            .filter(|n| n.name_id == id)
            .find_map(|n| n.to_string())
            .unwrap_or_else(|| "未提供".into())
    };
    let coverage = ['A', '0', '中', '文', 'あ', '한']
        .into_iter()
        .map(|ch| {
            format!(
                "{ch} {}",
                if face.glyph_index(ch).is_some() {
                    "✓"
                } else {
                    "缺"
                }
            )
        })
        .collect::<Vec<_>>()
        .join("    ");
    Ok(vec![
        format!("字体家族：{}", name(name_id::FAMILY)),
        format!("样式：{}", name(name_id::SUBFAMILY)),
        format!("PostScript：{}", name(name_id::POST_SCRIPT_NAME)),
        format!("版本：{}", name(name_id::VERSION)),
        format!(
            "字形数：{}    每 em 单位：{}",
            face.number_of_glyphs(),
            face.units_per_em()
        ),
        format!(
            "上升部：{}    下降部：{}    行间距：{}",
            face.ascender(),
            face.descender(),
            face.line_gap()
        ),
        format!("示例字符覆盖：{coverage}"),
        format!(
            "字面：1 / {}",
            ttf_parser::fonts_in_collection(data).unwrap_or(1)
        ),
    ])
}

#[derive(Clone, Debug)]
pub(super) struct Entry {
    pub dir: std::path::PathBuf,
    pub label: String,
    pub main: Option<std::path::PathBuf>,
}
fn plugin_description(dir: &Path) -> Result<(String, Option<std::path::PathBuf>), String> {
    let manifest = dir.join("package.json");
    let metadata = manifest
        .symlink_metadata()
        .map_err(|_| "缺少 package.json")?;
    if !metadata.is_file() || metadata.len() > 256 * 1024 {
        return Err("清单无效或超过 256 KiB".into());
    }
    let bytes = std::fs::read(manifest).map_err(|_| "无法读取插件清单")?;
    let info: serde_json::Value =
        serde_json::from_slice(bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&bytes))
            .map_err(|_| "清单无效")?;
    let name = info["displayName"]
        .as_str()
        .or_else(|| info["name"].as_str())
        .ok_or("清单无效：缺少名称")?;
    let version = info["version"].as_str().unwrap_or("未标版本");
    let main = info["main"]
        .as_str()
        .filter(|v| !v.is_empty())
        .ok_or("未声明 main 入口")?;
    let path = Path::new(main);
    if path.components().any(|c| {
        !matches!(
            c,
            std::path::Component::Normal(_) | std::path::Component::CurDir
        )
    }) {
        return Err("入口路径无效".into());
    }
    let base = dir.canonicalize().map_err(|_| "插件目录无效")?;
    let (status, entry) = match dir.join(path).canonicalize() {
        Ok(p) if !p.starts_with(base) => ("入口路径无效", None),
        Ok(p) if p.is_file() && p.extension().is_some_and(|s| s.eq_ignore_ascii_case("lua")) => {
            ("入口存在", Some(p))
        }
        Ok(p) if p.is_file() => ("仅支持 Lua 入口", None),
        _ => ("缺少入口", None),
    };
    Ok((format!("{name}  {version}\n{main} · {status}"), entry))
}
pub(super) fn plugins_at(root: &Path) -> Result<Vec<Entry>, String> {
    let base = root.join("plugins");
    match base.symlink_metadata() {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(vec![]),
        Ok(m) if m.is_dir() => {}
        _ => return Err("无法读取工程插件目录".into()),
    }
    let mut dirs = vec![];
    for item in std::fs::read_dir(&base).map_err(|e| e.to_string())? {
        let item = item.map_err(|e| e.to_string())?;
        if item.file_type().is_ok_and(|t| t.is_dir()) {
            dirs.push(item.path());
        }
    }
    dirs.sort();
    Ok(dirs
        .into_iter()
        .map(|dir| {
            let (info, main) = plugin_description(&dir).unwrap_or_else(|e| (e, None));
            let label = format!(
                "{} · {}",
                dir.file_name().unwrap_or_default().to_string_lossy(),
                info
            );
            Entry { dir, label, main }
        })
        .collect())
}
impl Editor {
    pub(super) fn refresh_plugins(&mut self) {
        self.plugins.entries = Some(plugins_at(&self.ws.project.root));
    }
    pub(super) fn open_font_info(&mut self, index: usize, cx: &mut Context<Self>) {
        if !self.leave(cx) {
            return;
        }
        let result = (|| -> Result<Vec<String>, String> {
            let e = self.ws.entries.get(index).ok_or("字体资源已变化")?;
            let pkg = &self.ws.project.packages[e.package];
            let r = pkg.resource_by_id(&e.id).ok_or("字体未登记")?;
            let path = pkg.resource_file(r);
            let meta = path.symlink_metadata().map_err(|_| "字体文件不存在")?;
            if !meta.is_file()
                || meta.len() > 64 * 1024 * 1024
                || !path.canonicalize().map_err(|e| e.to_string())?.starts_with(
                    self.ws
                        .project
                        .root
                        .canonicalize()
                        .map_err(|e| e.to_string())?,
                )
            {
                return Err("字体文件路径异常或大小超过 64 MiB".into());
            }
            let mut rows = font_details(&std::fs::read(path).map_err(|e| e.to_string())?)?;
            rows.insert(0, format!("{}{} · {} 字节", r.path, r.name, meta.len()));
            Ok(rows)
        })();
        match result {
            Ok(rows) => self.font_info = Some(rows),
            Err(e) => self.status = e,
        }
        cx.notify();
    }
    pub(super) fn font_info_view(&self, cx: &mut Context<Self>) -> Div {
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .bg(rgb(0x292b30))
            .text_color(rgb(0xdfe5ec))
            .child(div().flex().items_center().gap_3().child("字体信息").child(
                button("返回工作台").on_click(cx.listener(|this, _, _, cx| {
                    this.font_info = None;
                    cx.notify();
                })),
            ))
            .child(
                div()
                    .id("font-details")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .children(
                        self.font_info
                            .iter()
                            .flatten()
                            .map(|row| div().py_1().child(row.clone())),
                    ),
            )
    }
}
