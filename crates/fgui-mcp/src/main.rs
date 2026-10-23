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

use fgui_model::{ApplyReport, Project, SetOp, StructOp};
use rmcp::{
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::*,
    schemars, tool, tool_handler, tool_router, ErrorData as McpError, ServerHandler, ServiceExt,
};
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Clone)]
pub struct FguiServer {
    tool_router: ToolRouter<Self>,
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
        }
    }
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
        Self { tool_router: Self::tool_router() }
    }

    #[tool(description = "打开 FGUI 工程并返回概览：包、资源统计、校验错误数。project 为工程根目录绝对路径。")]
    async fn fgui_open(&self, Parameters(a): Parameters<ProjectArg>) -> Result<String, McpError> {
        let p = open(&a.project)?;
        let issues = p.validate();
        let errors = issues.iter().filter(|i| i.level == "error").count();
        let mut packages = serde_json::Map::new();
        for pkg in &p.packages {
            let mut kinds = std::collections::BTreeMap::new();
            for r in &pkg.info.resources {
                *kinds.entry(r.kind.clone()).or_insert(0) += 1;
            }
            packages.insert(
                pkg.info.dir.clone(),
                serde_json::json!({
                    "id": pkg.info.id,
                    "resources": pkg.info.resources.len(),
                    "kinds": kinds,
                }),
            );
        }
        json(&serde_json::json!({
            "root": p.root.display().to_string(),
            "packages": packages,
            "validation": { "errors": errors, "total": issues.len() },
        }))
    }

    #[tool(description = "列出工程资源（可按包、类型过滤），返回 id/name/kind/path/exported/文件是否存在。")]
    async fn fgui_list_resources(
        &self,
        Parameters(a): Parameters<ListResourcesArg>,
    ) -> Result<String, McpError> {
        let p = open(&a.project)?;
        let mut out: Vec<serde_json::Value> = Vec::new();
        for pkg in &p.packages {
            if let Some(filter) = &a.package {
                if &pkg.info.dir != filter && &pkg.info.id != filter {
                    continue;
                }
            }
            for r in &pkg.info.resources {
                if let Some(kind) = &a.kind {
                    if &r.kind != kind {
                        continue;
                    }
                }
                out.push(serde_json::json!({
                    "package": pkg.info.dir,
                    "id": r.id,
                    "name": r.name,
                    "kind": r.kind,
                    "path": r.path,
                    "exported": r.exported,
                    "file": r.file,
                    "exists": r.file_exists,
                }));
            }
        }
        json(&serde_json::json!({ "count": out.len(), "resources": out }))
    }

    #[tool(description = "读取组件结构：返回 displayList 元素树（id、name、kind、全部属性、深度）。")]
    async fn fgui_read(&self, Parameters(a): Parameters<ReadArg>) -> Result<String, McpError> {
        let p = open(&a.project)?;
        let pkg = p
            .package(&a.package)
            .map_err(|e| McpError::invalid_params(format!("{e}"), None))?;
        let comp = p
            .load_component(pkg, &a.component)
            .map_err(|e| McpError::invalid_params(format!("{e}"), None))?;
        json(&comp.json())
    }

    #[tool(description = "反查资源引用：某个图片/组件被哪些组件的哪些元素引用（src / ui:// url）。")]
    async fn fgui_find_refs(&self, Parameters(a): Parameters<RefsArg>) -> Result<String, McpError> {
        let p = open(&a.project)?;
        let hits = p
            .find_refs(&a.package, &a.resource)
            .map_err(|e| McpError::invalid_params(format!("{e}"), None))?;
        json(&serde_json::json!({ "count": hits.len(), "refs": hits }))
    }

    #[tool(description = "工程校验：缺失文件、未知 src、坏 ui:// 引用、重复元素 id、XML 解析失败。")]
    async fn fgui_validate(&self, Parameters(a): Parameters<ProjectArg>) -> Result<String, McpError> {
        let p = open(&a.project)?;
        let issues = p.validate();
        let errors = issues.iter().filter(|i| i.level == "error").count();
        json(&serde_json::json!({ "errors": errors, "total": issues.len(), "issues": issues }))
    }

    #[tool(description = "修改单个元素的属性（或删除属性）。dry_run=true 只返回将要发生的变更，不写盘。写回按字节保留其他内容。")]
    async fn fgui_set(&self, Parameters(a): Parameters<SetArg>) -> Result<String, McpError> {
        let p = open(&a.project)?;
        let op = SetOp {
            package: a.package,
            component: a.component,
            element: a.element,
            attrs: a.attrs.unwrap_or_default(),
            remove: a.remove.unwrap_or_default(),
        };
        let report: ApplyReport = p
            .apply(&[op], a.dry_run.unwrap_or(false))
            .map_err(|e| McpError::invalid_params(format!("{e}"), None))?;
        json(&report)
    }

    #[tool(description = "结构编辑：add/remove/move/clone（作用在 displayList 直接子级）。带工程写锁、校验与回滚；dry_run=true 只报告。")]
    async fn fgui_struct(&self, Parameters(a): Parameters<StructArg>) -> Result<String, McpError> {
        let p = open(&a.project)?;
        let ops: Vec<StructOp> = a.ops.into_iter().map(StructOp::from).collect();
        let report = p
            .apply_struct(&ops, a.dry_run.unwrap_or(false))
            .map_err(|e| McpError::invalid_params(format!("{e}"), None))?;
        json(&report)
    }

    #[tool(description = "批量修改（跨组件、跨包）。事务语义：任一操作失败则整体不写；写后自动校验。dry_run=true 只报告。")]
    async fn fgui_bulk(&self, Parameters(a): Parameters<BulkArg>) -> Result<String, McpError> {
        let p = open(&a.project)?;
        let ops: Vec<SetOp> = a.ops.into_iter().map(SetOp::from).collect();
        let report = p
            .apply(&ops, a.dry_run.unwrap_or(false))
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
