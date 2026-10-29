//! FGUI MCP server：把工程模型暴露成 agent 可直接调用的工具。
//!
//! 工具面（P1）：
//! - `fgui_open`           工程概览（包、资源数量、校验摘要）
//! - `fgui_list_resources` 资源清单（可按包/类型过滤）
//! - `fgui_read`           读组件结构（元素 id/name/kind/attrs）
//! - `fgui_find_refs`      反查资源被谁引用
//! - `fgui_validate`       工程校验（缺失文件/坏引用/重复 id/解析失败）
//! - `fgui_set`            改单个元素的属性（支持 dry_run）
//! - `fgui_bulk`           批量改（事务：全部成功才落盘）

use fgui_import::{AssetKind, DragonBonesRequest, ImportRequest, PsdRequest, SpineRequest};
use fgui_model::{Command, Project, SetOp, StructOp};
use rmcp::{
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::*,
    schemars, tool, tool_handler, tool_router, ErrorData as McpError, ServerHandler, ServiceExt,
};
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Clone)]
pub struct FguiServer {
    // rmcp 的 #[tool_router] 宏通过这个字段生成路由；编译器看不到宏内部读取。
    #[allow(dead_code)]
    tool_router: ToolRouter<Self>,
}

impl Default for FguiServer {
    fn default() -> Self {
        Self::new()
    }
}

// ----------------------------- 参数模型 -----------------------------

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ProjectArg {
    /// FGUI 工程目录（含 assets/ 与 *.fairy），绝对路径
    pub project: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ListResourcesArg {
    pub project: String,
    /// 包目录名或包 id；省略则全部
    pub package: Option<String>,
    /// component / image / font / sound …
    pub kind: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ReadArg {
    pub project: String,
    pub package: String,
    /// 组件名（如 `MainView.xml` 或 `MainView`）或资源 id
    pub component: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct RefsArg {
    pub project: String,
    pub package: String,
    /// 资源名（`bg.png`）或资源 id
    pub resource: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct SetArg {
    pub project: String,
    pub package: String,
    pub component: String,
    /// 元素 id 或 name；空字符串表示组件根节点
    pub element: String,
    #[serde(default)]
    pub attrs: Option<std::collections::BTreeMap<String, String>>,
    #[serde(default)]
    pub remove: Option<Vec<String>>,
    /// 只算不写
    #[serde(default)]
    pub dry_run: Option<bool>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct BulkArg {
    pub project: String,
    pub ops: Vec<SetOpArg>,
    #[serde(default)]
    pub dry_run: Option<bool>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct StructArg {
    pub project: String,
    pub ops: Vec<StructOpArg>,
    #[serde(default)]
    pub dry_run: Option<bool>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct StructOpArg {
    /// add | remove | move | clone
    pub op: String,
    pub package: String,
    pub component: String,
    #[serde(default)]
    pub element: Option<String>,
    #[serde(default)]
    pub index: Option<usize>,
    /// add 时的元素类型：image / text / component / graph …
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub attrs: Option<std::collections::BTreeMap<String, String>>,
    #[serde(default)]
    pub new_id: Option<String>,
}

impl From<StructOpArg> for StructOp {
    fn from(a: StructOpArg) -> Self {
        StructOp {
            op: a.op,
            package: a.package,
            component: a.component,
            element: a.element.unwrap_or_default(),
            index: a.index,
            kind: a.kind,
            name: a.name,
            attrs: a.attrs,
            new_id: a.new_id,
            raw: None,
            collapse_if_empty: None,
        }
    }
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ImportAssetArg {
    pub project: String,
    pub package: String,
    /// image / font / sound / misc
    pub kind: String,
    /// 外部源文件绝对路径
    pub file: String,
    /// 包内目录，默认按类型
    pub path: Option<String>,
    pub name: Option<String>,
    #[serde(default)]
    pub exported: bool,
    #[serde(default)]
    pub attrs: Option<std::collections::BTreeMap<String, String>>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ImportPsdArg {
    pub project: String,
    pub package: String,
    pub file: String,
    #[serde(default)]
    pub path: Option<String>,
    #[serde(default)]
    pub prefix: Option<String>,
    #[serde(default)]
    pub layers: bool,
    #[serde(default)]
    pub include_hidden: bool,
    #[serde(default)]
    pub component: Option<String>,
    #[serde(default)]
    pub component_path: Option<String>,
    #[serde(default)]
    pub nested: bool,
    #[serde(default)]
    pub manifest: Option<String>,
    /// 文本 bbox 外扩比例，默认 0.25；0 关闭。
    #[serde(default)]
    pub text_padding: Option<f64>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ImportSpineArg {
    pub project: String,
    pub package: String,
    pub skeleton: String,
    pub atlas: Option<String>,
    #[serde(default)]
    pub textures: Vec<String>,
    #[serde(default)]
    pub path: Option<String>,
    #[serde(default)]
    pub width: Option<i32>,
    #[serde(default)]
    pub height: Option<i32>,
    #[serde(default)]
    pub anchor: Option<String>,
    #[serde(default)]
    pub atlas_names: Option<String>,
    #[serde(default)]
    pub exported: bool,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ImportDragonBonesArg {
    pub project: String,
    pub package: String,
    pub skeleton: String,
    pub texture_json: String,
    pub texture: String,
    #[serde(default)]
    pub path: Option<String>,
    #[serde(default)]
    pub width: Option<i32>,
    #[serde(default)]
    pub height: Option<i32>,
    #[serde(default)]
    pub anchor: Option<String>,
    #[serde(default)]
    pub atlas_names: Option<String>,
    #[serde(default)]
    pub exported: bool,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct PublishArg {
    pub project: String,
    /// 包目录名，如 Basic / Builder
    pub package: String,
    /// 输出 *_fui.bytes 的绝对路径
    pub out: String,
    /// 可选官方发布包；提供且 from_scratch=false 时借用其 rawData/布局/字符串表
    #[serde(default)]
    pub baseline: Option<String>,
    /// 默认：没有 baseline 就从 XML 从零生成
    #[serde(default)]
    pub from_scratch: Option<bool>,
    /// from-scratch 自动图集时可选写出的 atlas0.png 路径
    #[serde(default)]
    pub atlas_png: Option<String>,
    /// 包级分支列表（XML 无分支定义时显式给出）
    #[serde(default)]
    pub branches: Option<Vec<String>>,
    /// 当前编辑器版本把 rotated sprite 的 rect 写成 (x,y,h,w)；旧基线是 (x,y,w,h)
    #[serde(default)]
    pub rotated_wh: Option<bool>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct SetOpArg {
    pub package: String,
    pub component: String,
    pub element: String,
    #[serde(default)]
    pub attrs: Option<std::collections::BTreeMap<String, String>>,
    #[serde(default)]
    pub remove: Option<Vec<String>>,
}

impl From<SetOpArg> for SetOp {
    fn from(a: SetOpArg) -> Self {
        SetOp {
            package: a.package,
            component: a.component,
            element: a.element,
            attrs: a.attrs.unwrap_or_default(),
            remove: a.remove.unwrap_or_default(),
        }
    }
}

// ----------------------------- 工具实现 -----------------------------

fn open(path: &str) -> Result<Project, McpError> {
    Project::open(&PathBuf::from(path))
        .map_err(|e| McpError::invalid_params(format!("打开工程失败：{e}"), None))
}

fn json<T: serde::Serialize>(v: &T) -> Result<String, McpError> {
    serde_json::to_string_pretty(v)
        .map_err(|e| McpError::internal_error(format!("序列化失败：{e}"), None))
}

#[tool_router]
impl FguiServer {
    pub fn new() -> Self {
        Self {
            tool_router: Self::tool_router(),
        }
    }

    #[tool(
        description = "打开 FGUI 工程并返回概览：包、资源统计、校验错误数。project 为工程根目录绝对路径。"
    )]
    async fn fgui_open(&self, Parameters(a): Parameters<ProjectArg>) -> Result<String, McpError> {
        json(&open(&a.project)?.info_json())
    }

    #[tool(
        description = "列出工程资源（可按包、类型过滤），返回 id/name/kind/path/exported/文件是否存在。"
    )]
    async fn fgui_list_resources(
        &self,
        Parameters(a): Parameters<ListResourcesArg>,
    ) -> Result<String, McpError> {
        let p = open(&a.project)?;
        json(&p.resources_json(a.package.as_deref(), a.kind.as_deref()))
    }

    #[tool(
        description = "读取组件结构：返回 displayList 元素树（id、name、kind、全部属性、深度）。"
    )]
    async fn fgui_read(&self, Parameters(a): Parameters<ReadArg>) -> Result<String, McpError> {
        let p = open(&a.project)?;
        let pkg = p
            .package(&a.package)
            .map_err(|e| McpError::invalid_params(format!("{e}"), None))?;
        let comp = p
            .load_component(pkg, &a.component)
            .map_err(|e| McpError::invalid_params(format!("{e}"), None))?;
        json(&p.component_json(pkg, &comp))
    }

    #[tool(
        description = "反查资源引用：某个图片/组件被哪些组件的哪些元素引用（src / ui:// url）。"
    )]
    async fn fgui_find_refs(&self, Parameters(a): Parameters<RefsArg>) -> Result<String, McpError> {
        let p = open(&a.project)?;
        let hits = p
            .find_refs(&a.package, &a.resource)
            .map_err(|e| McpError::invalid_params(format!("{e}"), None))?;
        json(&serde_json::json!({ "count": hits.len(), "refs": hits }))
    }

    #[tool(
        description = "工程校验：缺失文件、未知 src、坏 ui:// 引用、重复元素 id、XML 解析失败。"
    )]
    async fn fgui_validate(
        &self,
        Parameters(a): Parameters<ProjectArg>,
    ) -> Result<String, McpError> {
        json(&open(&a.project)?.validate_json())
    }

    #[tool(description = "撤销最近一次命令层编辑（带文件哈希校验；返回的 inverse 就是重做命令）。")]
    async fn fgui_undo(&self, Parameters(a): Parameters<ProjectArg>) -> Result<String, McpError> {
        let p = open(&a.project)?;
        match p
            .undo_last()
            .map_err(|e| McpError::invalid_params(format!("{e}"), None))?
        {
            Some(report) => json(&serde_json::json!({ "undone": true, "report": report })),
            None => json(&serde_json::json!({ "undone": false, "report": null })),
        }
    }

    #[tool(
        description = "发布包：从工程 XML 构建 *_fui.bytes。默认从零生成；给 baseline 且 from_scratch=false 时借用官方 rawData/布局/字符串表做对照。"
    )]
    async fn fgui_publish(
        &self,
        Parameters(a): Parameters<PublishArg>,
    ) -> Result<String, McpError> {
        let from_scratch = a.from_scratch.unwrap_or(a.baseline.is_none());
        let baseline = match a.baseline.as_deref() {
            Some(path) => {
                let bytes = std::fs::read(path)
                    .map_err(|e| McpError::invalid_params(format!("读 {path} 失败：{e}"), None))?;
                Some(
                    fgui_publish::decode::decode(&bytes)
                        .map_err(|e| McpError::invalid_params(format!("{e}"), None))?,
                )
            }
            None => None,
        };
        if !from_scratch && baseline.is_none() {
            return Err(McpError::invalid_params(
                "from_scratch=false 时必须提供 baseline",
                None,
            ));
        }
        let layout = baseline
            .as_ref()
            .map(fgui_publish::xmlpkg::Layout::from_package);
        let constructs = baseline
            .as_ref()
            .map(fgui_publish::xmlpkg::Constructs::from_package);
        let project = PathBuf::from(&a.project);
        let out = PathBuf::from(&a.out);
        let atlas_png = a.atlas_png.as_ref().map(PathBuf::from);
        let exclude = std::collections::HashSet::new();
        let opts = fgui_publish::xmlpkg::Options {
            project: &project,
            package: &a.package,
            layout: layout.as_ref(),
            atlas_page: None,
            atlas_order: None,
            atlas_png: atlas_png.as_deref(),
            atlas_auto: from_scratch,
            generate_raw: from_scratch,
            constructs: constructs.as_ref(),
            exclude: &exclude,
            branches: a.branches.as_deref(),
        };
        let mut built = fgui_publish::xmlpkg::build(&opts)
            .map_err(|e| McpError::invalid_params(format!("{e}"), None))?;
        if a.rotated_wh.unwrap_or(false) {
            for sprite in &mut built.sprites {
                if sprite.rotated {
                    sprite.rect.swap(2, 3);
                }
            }
        }
        let bytes = fgui_publish::encode::encode_preserving(&built)
            .map_err(|e| McpError::invalid_params(format!("{e}"), None))?;
        if let Some(parent) = out.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| McpError::internal_error(format!("创建目录失败：{e}"), None))?;
        }
        fgui_model::write_atomic(&out, &bytes)
            .map_err(|e| McpError::internal_error(format!("写发布包失败：{e}"), None))?;
        json(&serde_json::json!({
            "out": out.display().to_string(),
            "package": a.package,
            "bytes": bytes.len(),
            "from_scratch": from_scratch,
        }))
    }

    #[tool(
        description = "修改单个元素的属性（或删除属性）。dry_run=true 只返回将要发生的变更，不写盘。写回按字节保留其他内容。"
    )]
    async fn fgui_set(&self, Parameters(a): Parameters<SetArg>) -> Result<String, McpError> {
        let p = open(&a.project)?;
        let op = SetOp {
            package: a.package,
            component: a.component,
            element: a.element,
            attrs: a.attrs.unwrap_or_default(),
            remove: a.remove.unwrap_or_default(),
        };
        let report = p
            .apply_commands(&[Command::Set(op)], a.dry_run.unwrap_or(false))
            .map_err(|e| McpError::invalid_params(format!("{e}"), None))?;
        json(&report)
    }

    #[tool(
        description = "结构编辑：add/remove/move/clone（作用在 displayList 直接子级）。带工程写锁、校验与回滚；dry_run=true 只报告。"
    )]
    async fn fgui_struct(&self, Parameters(a): Parameters<StructArg>) -> Result<String, McpError> {
        let p = open(&a.project)?;
        let commands: Vec<Command> = a
            .ops
            .into_iter()
            .map(|op| Command::Struct(StructOp::from(op)))
            .collect();
        let report = p
            .apply_commands(&commands, a.dry_run.unwrap_or(false))
            .map_err(|e| McpError::invalid_params(format!("{e}"), None))?;
        json(&report)
    }

    #[tool(
        description = "批量修改（跨组件、跨包）。事务语义：任一操作失败则整体不写；写后自动校验。dry_run=true 只报告。"
    )]
    async fn fgui_bulk(&self, Parameters(a): Parameters<BulkArg>) -> Result<String, McpError> {
        let p = open(&a.project)?;
        let commands: Vec<Command> = a
            .ops
            .into_iter()
            .map(|op| Command::Set(SetOp::from(op)))
            .collect();
        let report = p
            .apply_commands(&commands, a.dry_run.unwrap_or(false))
            .map_err(|e| McpError::invalid_params(format!("{e}"), None))?;
        json(&report)
    }
    #[tool(
        description = "导入普通资产（image/font/sound/misc）到包并登记 package.xml。file 为外部绝对路径。"
    )]
    async fn fgui_import_asset(
        &self,
        Parameters(a): Parameters<ImportAssetArg>,
    ) -> Result<String, McpError> {
        let kind = AssetKind::from_str(&a.kind)
            .map_err(|e| McpError::invalid_params(format!("{e}"), None))?;
        let path = a.path.unwrap_or_else(|| match kind {
            AssetKind::Image => "/images/".into(),
            AssetKind::Font => "/fonts/".into(),
            AssetKind::Sound => "/sounds/".into(),
            AssetKind::Misc => "/".into(),
        });
        let attrs: Vec<(String, String)> = a.attrs.unwrap_or_default().into_iter().collect();
        let report = fgui_import::import_checked(&ImportRequest {
            project: PathBuf::from(&a.project),
            package: a.package,
            kind,
            source: PathBuf::from(&a.file),
            path,
            name: a.name,
            exported: a.exported,
            attrs,
        })
        .map_err(|e| McpError::invalid_params(format!("{e}"), None))?;
        json(&report)
    }

    #[tool(description = "导入 PSD：合成图/图层 + 可选 FGUI 组件（扁平或按组嵌套）。")]
    async fn fgui_import_psd(
        &self,
        Parameters(a): Parameters<ImportPsdArg>,
    ) -> Result<String, McpError> {
        let report = fgui_import::import_psd(&PsdRequest {
            project: PathBuf::from(&a.project),
            package: a.package,
            source: PathBuf::from(&a.file),
            path: a.path.unwrap_or_else(|| "/psd/".into()),
            prefix: a.prefix.unwrap_or_default(),
            flatten: true,
            layers: a.layers,
            include_hidden: a.include_hidden,
            manifest: a.manifest.map(PathBuf::from),
            component: a.component,
            component_path: a.component_path.unwrap_or_else(|| "/".into()),
            nested: a.nested,
            text_padding: a.text_padding.unwrap_or(0.25) as f32,
        })
        .map_err(|e| McpError::invalid_params(format!("{e}"), None))?;
        json(&report)
    }

    #[tool(description = "导入 Spine：skeleton + atlas + textures，登记 spine/misc/image。")]
    async fn fgui_import_spine(
        &self,
        Parameters(a): Parameters<ImportSpineArg>,
    ) -> Result<String, McpError> {
        let report = fgui_import::import_spine(&SpineRequest {
            project: PathBuf::from(&a.project),
            package: a.package,
            path: a.path.unwrap_or_else(|| "/spine/".into()),
            skeleton: PathBuf::from(&a.skeleton),
            atlas: a.atlas.map(PathBuf::from),
            textures: a.textures.into_iter().map(PathBuf::from).collect(),
            width: a.width.unwrap_or(0),
            height: a.height.unwrap_or(0),
            anchor: a.anchor.unwrap_or_else(|| "0,0".into()),
            atlas_names: a.atlas_names,
            exported: a.exported,
        })
        .map_err(|e| McpError::invalid_params(format!("{e}"), None))?;
        json(&report)
    }

    #[tool(
        description = "导入 DragonBones：skeleton + texture-json + png，登记 dragonbones/misc/image。"
    )]
    async fn fgui_import_dragonbones(
        &self,
        Parameters(a): Parameters<ImportDragonBonesArg>,
    ) -> Result<String, McpError> {
        let report = fgui_import::import_dragonbones(&DragonBonesRequest {
            project: PathBuf::from(&a.project),
            package: a.package,
            path: a.path.unwrap_or_else(|| "/dragon/".into()),
            skeleton: PathBuf::from(&a.skeleton),
            texture_json: PathBuf::from(&a.texture_json),
            texture: PathBuf::from(&a.texture),
            width: a.width.unwrap_or(0),
            height: a.height.unwrap_or(0),
            anchor: a.anchor.unwrap_or_else(|| "0,0".into()),
            atlas_names: a.atlas_names.unwrap_or_default(),
            exported: a.exported,
        })
        .map_err(|e| McpError::invalid_params(format!("{e}"), None))?;
        json(&report)
    }
}

#[tool_handler]
impl ServerHandler for FguiServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let server = FguiServer::new().serve(rmcp::transport::stdio()).await?;
    server.waiting().await?;
    Ok(())
}
