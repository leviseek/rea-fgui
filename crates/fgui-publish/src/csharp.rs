//! Unity component wrappers for a fresh editor publish directory.
use crate::{decode::Package, rawdata::ComponentDef};
use serde::Deserialize;
use std::{
    collections::{HashMap, HashSet},
    fs,
    io::Write,
    path::Path,
};

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct Settings {
    allow_gen_code: bool,
    code_path: String,
    code_type: String,
    package_name: String,
    class_name_prefix: String,
    member_name_prefix: String,
    ignore_noname: bool,
    get_member_by_name: bool,
}

struct Class {
    id: String,
    resource: String,
    name: String,
    base: &'static str,
    members: Vec<Member>,
}
struct Member {
    name: String,
    index: usize,
    kind: &'static str,
    ty: &'static str,
    reference: Option<String>,
}

fn identifier(name: &str) -> Result<(), String> {
    if name.is_empty()
        || name.starts_with(|c: char| c.is_ascii_digit())
        || !name.chars().all(|c| c == '_' || c.is_alphanumeric())
    {
        return Err(format!("无效 C# 标识符：{name}"));
    }
    Ok(())
}
fn object_type(t: u8) -> Result<&'static str, String> {
    const TYPES: &[&str] = &[
        "GImage",
        "GMovieClip",
        "GSwf",
        "GGraph",
        "GLoader",
        "GGroup",
        "GTextField",
        "GRichTextField",
        "GTextInput",
        "GComponent",
        "GList",
        "GLabel",
        "GButton",
        "GComboBox",
        "GProgressBar",
        "GSlider",
        "GScrollBar",
        "GTree",
        "GLoader3D",
    ];
    TYPES
        .get(t as usize)
        .copied()
        .ok_or_else(|| format!("未知对象类型：{t}"))
}
fn members(
    def: &ComponentDef,
    base: &str,
    settings: &Settings,
    package: &str,
    project: &fgui_model::Project,
    external: &mut HashMap<(String, String), &'static str>,
) -> Result<Vec<Member>, String> {
    let mut fields = Vec::new();
    for (index, c) in def.controllers.iter().enumerate() {
        if c.name.is_empty() || (matches!(base, "GButton" | "GComboBox") && c.name == "button") {
            continue;
        }
        fields.push(Member {
            name: c.name.clone(),
            index,
            kind: "Controller",
            ty: "Controller",
            reference: None,
        });
    }
    for (index, c) in def.children.iter().enumerate() {
        if c.name.is_empty()
            || settings.ignore_noname
                && c.name
                    .strip_prefix('n')
                    .is_some_and(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
        {
            continue;
        }
        let builtin = match base {
            "GButton" | "GLabel" | "GComboBox" => matches!(c.name.as_str(), "title" | "icon"),
            "GSlider" | "GProgressBar" => {
                matches!(c.name.as_str(), "title" | "bar" | "bar_v" | "grip" | "ani")
            }
            "GScrollBar" => matches!(c.name.as_str(), "bar" | "grip" | "arrow1" | "arrow2"),
            _ => false,
        };
        if builtin {
            continue;
        }
        let reference = if c.obj_type == 9 { c.src.clone() } else { None };
        let mut ty = object_type(c.obj_type)?;
        let reference = match (c.pkg_id.as_deref(), reference) {
            (Some(pkg), Some(id)) if !pkg.is_empty() && pkg != package => {
                // External members use the source component's SDK base, not a local wrapper.
                let key = (pkg.to_owned(), id);
                if let Some(&base) = external.get(&key) {
                    ty = base;
                } else {
                    let other = project
                        .package_by_id(pkg)
                        .ok_or_else(|| format!("跨包组件缺少包 {pkg}"))?;
                    let (_, path) = project
                        .component_path(other, &key.1)
                        .map_err(|e| e.to_string())?;
                    let (_, _, ext) =
                        crate::xmlpkg::component_meta(&path).map_err(|e| e.to_string())?;
                    if ext != 0 {
                        ty = object_type(ext)?;
                    }
                    external.insert(key, ty);
                }
                None
            }
            (_, local) => local,
        };
        fields.push(Member {
            name: c.name.clone(),
            index,
            kind: "Child",
            ty,
            reference,
        });
    }
    for (index, t) in def.transitions.iter().enumerate() {
        if !t.name.is_empty() {
            fields.push(Member {
                name: t.name.clone(),
                index,
                kind: "Transition",
                ty: "Transition",
                reference: None,
            });
        }
    }
    Ok(fields)
}

fn save(dir: &Path, name: &str, body: String) -> Result<(), String> {
    identifier(name)?;
    fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(dir.join(format!("{name}.cs")))
        .and_then(|mut file| file.write_all(body.as_bytes()))
        .map_err(|e| format!("{name}.cs：{e}"))
}

/// Only emit into the caller's new staging directory. Project codePath enables
/// generation but is not a trusted destination for writes or cleanup.
pub fn generate(root: &Path, dir: &str, out: &Path, package: &Package) -> Result<(), String> {
    let config = root.join("settings/Publish.json");
    if !config.try_exists().map_err(|e| e.to_string())? {
        return Ok(());
    }
    let json = fs::read_to_string(config).map_err(|e| e.to_string())?;
    let mut value: serde_json::Value =
        serde_json::from_str(json.trim_start_matches('\u{feff}')).map_err(|e| e.to_string())?;
    let Some(settings) = value.get_mut("codeGeneration") else {
        return Ok(());
    };
    let settings: Settings = serde_json::from_value(settings.take()).map_err(|e| e.to_string())?;
    if !settings.allow_gen_code || settings.code_path.is_empty() {
        return Ok(());
    }
    if !matches!(settings.code_type.as_str(), "" | "C#" | "cs" | "CSharp") {
        return Err("Unity 仅支持 C# 代码生成".into());
    }
    let pkg = &package.name;
    identifier(pkg)?;
    let ns = if settings.package_name.is_empty() {
        pkg.clone()
    } else {
        format!("{}.{pkg}", settings.package_name)
    };
    for part in ns.split('.') {
        identifier(part)?;
    }
    let project = fgui_model::Project::open(root).map_err(|e| e.to_string())?;
    let source = project.package(dir).map_err(|e| e.to_string())?;
    let mut classes = Vec::new();
    let mut external = HashMap::new();
    for item in package.items.iter().filter(|i| i.type_id == 3) {
        let id = item.id.as_deref().ok_or("缺少组件 ID")?;
        let resource = item.name.as_deref().ok_or("缺少组件名称")?;
        let (_, path) = project
            .component_path(source, id)
            .map_err(|e| e.to_string())?;
        let xml = fs::read_to_string(path).map_err(|e| e.to_string())?;
        let def = crate::xmlcomponent::parse_component(&xml, package.version)?;
        let base = if item.extension == 0 {
            "GComponent"
        } else {
            object_type(item.extension)?
        };
        classes.push(Class {
            id: id.into(),
            resource: resource.into(),
            name: format!("{}{resource}", settings.class_name_prefix),
            base,
            members: members(&def, base, &settings, &package.id, &project, &mut external)?,
        });
    }
    // FairyGUI registers components by resource ID, independently of package item order.
    classes.sort_by(|a, b| a.id.cmp(&b.id));
    let types: HashMap<_, _> = classes
        .iter()
        .map(|c| {
            (
                c.id.as_str(),
                if c.members.is_empty() {
                    c.base
                } else {
                    c.name.as_str()
                },
            )
        })
        .collect();
    let target = out.join("code").join(pkg);
    fs::create_dir_all(&target).map_err(|e| e.to_string())?;
    let mut registrations = String::new();
    for class in classes.iter().filter(|c| !c.members.is_empty()) {
        let Class {
            name,
            base,
            resource,
            id,
            ..
        } = class;
        identifier(name)?;
        let url = format!("ui://{}{id}", package.id);
        if !url[5..]
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            return Err("组件 URL 无效".into());
        }
        let mut fields = String::new();
        let mut setup = String::new();
        let mut seen = HashSet::new();
        for m in &class.members {
            let ty = m
                .reference
                .as_deref()
                .and_then(|r| types.get(r).copied())
                .unwrap_or(m.ty);
            let stem = format!("{}{}", settings.member_name_prefix, m.name);
            identifier(&stem)?;
            let mut field = stem.clone();
            let mut suffix = 2;
            while !seen.insert(field.clone()) {
                field = format!("{stem}_{suffix}");
                suffix += 1;
            }
            fields.push_str(&format!("        public {ty} {field};\n"));
            let cast = if m.kind == "Child" {
                format!("({ty})")
            } else {
                String::new()
            };
            let get = if settings.get_member_by_name {
                format!("Get{}(\"{}\")", m.kind, m.name)
            } else {
                format!("Get{}At({})", m.kind, m.index)
            };
            setup.push_str(&format!("            {field} = {cast}{get};\n"));
        }
        save(
            &target,
            name,
            format!(
                r#"using FairyGUI;
using FairyGUI.Utils;

namespace {ns}
{{
    public partial class {name} : {base}
    {{
{fields}        public const string URL = "{url}";

        public static {name} CreateInstance()
        {{
            return ({name})UIPackage.CreateObject("{pkg}", "{resource}");
        }}

        public override void ConstructFromXML(XML xml)
        {{
            base.ConstructFromXML(xml);

{setup}        }}
    }}
}}
"#
            ),
        )?;
        registrations.push_str(&format!(
            "            UIObjectFactory.SetPackageItemExtension({name}.URL, typeof({name}));\n"
        ));
    }
    save(
        &target,
        &format!("{pkg}Binder"),
        format!(
            r#"using FairyGUI;

namespace {ns}
{{
    public class {pkg}Binder
    {{
        public static void BindAll()
        {{
{registrations}        }}
    }}
}}
"#
        ),
    )
}
