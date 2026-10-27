//! PSD 图层名上的显式 FGUI 元数据约定。
//!
//! FairyGUI 没有官方的 PSD 图层命名协议；这里定义两个可验证、可报错的后缀：
//!
//! - `@9grid(x,y,w,h)`：只用于图片层，等价于 `package.xml` 的
//!   `scale="9grid" scale9grid="x,y,w,h"`；
//! - `@gearColor(controller=…; pages=…; values=…; default=…)`：等价于
//!   `<gearColor>` 元素，`values` 用 `|` 分页、用 `,` 分文本色/描边色。
//!
//! 后缀顺序任意、可同时出现。未识别的 `@...` 原样保留，避免破坏普通图层名；
//! 已识别但格式错误的后缀直接报错（不静默忽略）。

use crate::Error;

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct GearColor {
    pub controller: String,
    pub pages: String,
    pub values: String,
    pub default: Option<String>,
}

impl GearColor {
    /// 写成 `<gearColor .../>`；缩进由调用方控制。
    pub fn element(&self) -> String {
        let mut out = format!(
            "<gearColor controller=\"{}\" pages=\"{}\" values=\"{}\"",
            fgui_xml::escape(&self.controller),
            fgui_xml::escape(&self.pages),
            fgui_xml::escape(&self.values)
        );
        if let Some(default) = &self.default {
            out.push_str(&format!(" default=\"{}\"", fgui_xml::escape(default)));
        }
        out.push_str("/>");
        out
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LayerMeta {
    /// 去掉已知后缀后的图层名（用于文件名 / FGUI name）。
    pub name: String,
    /// 规范化的 `x,y,w,h`。
    pub nine_grid: Option<String>,
    pub gear_color: Option<GearColor>,
}

impl LayerMeta {
    pub fn nine_grid_attrs(&self) -> Vec<(String, String)> {
        match &self.nine_grid {
            Some(grid) => vec![
                ("scale".into(), "9grid".into()),
                ("scale9grid".into(), grid.clone()),
            ],
            None => Vec::new(),
        }
    }
}

fn parse_u32(raw: &str, what: &str) -> Result<i32, Error> {
    let n: i32 = raw
        .trim()
        .parse()
        .map_err(|_| Error::Invalid(format!("{what} 需为非负整数：{raw}")))?;
    if n < 0 {
        return Err(Error::Invalid(format!("{what} 不能为负：{raw}")));
    }
    Ok(n)
}

fn parse_nine_grid(inner: &str) -> Result<String, Error> {
    let parts: Vec<&str> = inner.split(',').collect();
    if parts.len() != 4 {
        return Err(Error::Invalid(format!(
            "@9grid 需要 4 个值 x,y,w,h：{inner}"
        )));
    }
    let x = parse_u32(parts[0], "@9grid x")?;
    let y = parse_u32(parts[1], "@9grid y")?;
    let w = parse_u32(parts[2], "@9grid w")?;
    let h = parse_u32(parts[3], "@9grid h")?;
    if w == 0 || h == 0 {
        return Err(Error::Invalid(format!("@9grid 宽高必须为正：{inner}")));
    }
    Ok(format!("{x},{y},{w},{h}"))
}

fn valid_color(raw: &str) -> bool {
    let s = raw.trim();
    let Some(hex) = s.strip_prefix('#') else {
        return false;
    };
    matches!(hex.len(), 6 | 8) && hex.chars().all(|c| c.is_ascii_hexdigit())
}

fn valid_color_pair(raw: &str) -> bool {
    let parts: Vec<&str> = raw.split(',').collect();
    (parts.len() == 1 || parts.len() == 2) && parts.iter().all(|p| valid_color(p))
}

fn parse_gear_color(inner: &str) -> Result<GearColor, Error> {
    let mut controller = None;
    let mut pages = None;
    let mut values = None;
    let mut default = None;
    for part in inner.split(';') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let (key, value) = part
            .split_once('=')
            .ok_or_else(|| Error::Invalid(format!("@gearColor 参数需为 key=value：{part}")))?;
        let key = key.trim();
        let value = value.trim();
        match key {
            "controller" => controller = Some(value.to_string()),
            "pages" => pages = Some(value.to_string()),
            "values" => values = Some(value.to_string()),
            "default" => default = Some(value.to_string()),
            other => {
                return Err(Error::Invalid(format!(
                    "@gearColor 未知参数 {other}（可用 controller/pages/values/default）"
                )));
            }
        }
    }
    let controller =
        controller.ok_or_else(|| Error::Invalid("@gearColor 缺少 controller".into()))?;
    let pages = pages.ok_or_else(|| Error::Invalid("@gearColor 缺少 pages".into()))?;
    let values = values.ok_or_else(|| Error::Invalid("@gearColor 缺少 values".into()))?;
    if controller.is_empty() {
        return Err(Error::Invalid("@gearColor controller 不能为空".into()));
    }
    let page_list: Vec<i32> = pages
        .split(',')
        .map(|p| parse_u32(p, "@gearColor pages"))
        .collect::<Result<_, _>>()?;
    if page_list.is_empty() {
        return Err(Error::Invalid("@gearColor pages 不能为空".into()));
    }
    let segments: Vec<&str> = values.split('|').collect();
    if segments.len() != page_list.len() {
        return Err(Error::Invalid(format!(
            "@gearColor values 分段数（{}）必须等于 pages 数（{}）",
            segments.len(),
            page_list.len()
        )));
    }
    if !segments.iter().all(|s| valid_color_pair(s)) {
        return Err(Error::Invalid(format!(
            "@gearColor values 需为 #rrggbb 或 #rrggbb,#rrggbb：{values}"
        )));
    }
    if let Some(d) = &default {
        if !valid_color_pair(d) {
            return Err(Error::Invalid(format!(
                "@gearColor default 需为 #rrggbb 或 #rrggbb,#rrggbb：{d}"
            )));
        }
    }
    Ok(GearColor {
        controller,
        pages: page_list
            .iter()
            .map(|p| p.to_string())
            .collect::<Vec<_>>()
            .join(","),
        values: segments
            .iter()
            .map(|s| s.split(',').map(str::trim).collect::<Vec<_>>().join(","))
            .collect::<Vec<_>>()
            .join("|"),
        default: default.map(|d| d.split(',').map(str::trim).collect::<Vec<_>>().join(",")),
    })
}

/// 解析并剥离图层名末尾的已知注解。注解顺序任意。
pub fn parse_layer_name(raw: &str) -> Result<LayerMeta, Error> {
    let mut name = raw.trim().to_string();
    let mut nine_grid = None;
    let mut gear_color = None;
    loop {
        let Some(pos) = name.rfind('@') else {
            break;
        };
        let suffix = &name[pos..];
        if let Some(inner) = suffix
            .strip_prefix("@9grid(")
            .and_then(|s| s.strip_suffix(')'))
        {
            if nine_grid.is_some() {
                return Err(Error::Invalid(format!("图层 {raw} 重复标注 @9grid")));
            }
            nine_grid = Some(parse_nine_grid(inner)?);
            name.truncate(pos);
            name = name.trim_end().to_string();
            continue;
        }
        if let Some(inner) = suffix
            .strip_prefix("@gearColor(")
            .and_then(|s| s.strip_suffix(')'))
        {
            if gear_color.is_some() {
                return Err(Error::Invalid(format!("图层 {raw} 重复标注 @gearColor")));
            }
            gear_color = Some(parse_gear_color(inner)?);
            name.truncate(pos);
            name = name.trim_end().to_string();
            continue;
        }
        if suffix.starts_with("@9grid(") {
            return Err(Error::Invalid(format!("图层 {raw} 的 @9grid 未闭合")));
        }
        if suffix.starts_with("@gearColor(") {
            return Err(Error::Invalid(format!("图层 {raw} 的 @gearColor 未闭合")));
        }
        break;
    }
    if name.is_empty() {
        return Err(Error::Invalid(format!("图层 {raw} 去掉注解后为空")));
    }
    Ok(LayerMeta {
        name,
        nine_grid,
        gear_color,
    })
}

/// 校验 9grid 四元组没有超出图片尺寸。
pub fn validate_nine_grid(grid: &str, width: i32, height: i32, layer: &str) -> Result<(), Error> {
    let parts: Vec<i32> = grid
        .split(',')
        .map(|p| p.parse::<i32>().unwrap_or(-1))
        .collect();
    if parts.len() != 4 {
        return Err(Error::Invalid(format!(
            "图层 {layer} 的 9grid 非法：{grid}"
        )));
    }
    if parts[0] + parts[2] > width || parts[1] + parts[3] > height {
        return Err(Error::Invalid(format!(
            "图层 {layer} 的 @9grid({grid}) 超出图片 {width}x{height}"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_nine_grid_and_gear_color_in_any_order() {
        let meta = parse_layer_name(
            "img_panel@9grid(4, 6, 8, 10)@gearColor(controller=button; pages=0,1; values=#ffffff,#000000|#cccccc; default=#bdbdbd)",
        )
        .unwrap();
        assert_eq!(meta.name, "img_panel");
        assert_eq!(meta.nine_grid.as_deref(), Some("4,6,8,10"));
        let gear = meta.gear_color.unwrap();
        assert_eq!(gear.controller, "button");
        assert_eq!(gear.pages, "0,1");
        assert_eq!(gear.values, "#ffffff,#000000|#cccccc");
        assert_eq!(gear.default.as_deref(), Some("#bdbdbd"));
        assert!(gear.element().contains("pages=\"0,1\""));

        let meta = parse_layer_name(
            "a@gearColor(controller=state; pages=2; values=#00ff00)@9grid(0,0,1,1)",
        )
        .unwrap();
        assert_eq!(meta.name, "a");
        assert_eq!(meta.nine_grid.as_deref(), Some("0,0,1,1"));
        assert_eq!(meta.gear_color.unwrap().pages, "2");
    }

    #[test]
    fn unknown_at_names_stay_intact() {
        let meta = parse_layer_name("btn_ok@2x").unwrap();
        assert_eq!(meta.name, "btn_ok@2x");
        let meta = parse_layer_name("txt_hello@Panel(x)").unwrap();
        assert_eq!(meta.name, "txt_hello@Panel(x)");
    }

    #[test]
    fn rejects_malformed_or_inconsistent_annotations() {
        assert!(parse_layer_name("a@9grid(1,2,3)").is_err());
        assert!(parse_layer_name("a@9grid(0,0,0,4)").is_err());
        assert!(parse_layer_name("a@9grid(0,0,4,4").is_err());
        assert!(parse_layer_name("a@gearColor(controller=c; pages=0,1; values=#fff)").is_err());
        assert!(
            parse_layer_name("a@gearColor(controller=c; pages=0; values=#ffffff; note=x)").is_err()
        );
        assert!(parse_layer_name("a@gearColor(controller=c; pages=0; values=white)").is_err());
        assert!(parse_layer_name(
            "a@gearColor(controller=c; pages=0; values=#ffffff,#000000,#111111)"
        )
        .is_err());
    }

    #[test]
    fn validates_nine_grid_against_image_bounds() {
        assert!(validate_nine_grid("4,4,8,8", 20, 20, "a").is_ok());
        assert!(validate_nine_grid("14,4,8,8", 20, 20, "a").is_err());
        assert!(validate_nine_grid("4,14,8,8", 20, 20, "a").is_err());
    }
}
