//! 只读 HTTP API + 静态站点：给 Vue 外壳（P2）用的最小后端。
//!
//! 端点：
//! - `GET /api/info?project=...`
//! - `GET /api/resources?project=...&package=...&kind=...`
//! - `GET /api/component?project=...&package=...&component=...`
//! - `GET /api/validate?project=...`
//! - `GET /api/asset?project=...&package=...&id=...`（图片字节，带目录穿越防护）
//!
//! - `POST /api/set`：改属性（JSON body，支持 dry_run）
//!
//! 启动：`fgui-http --port 7878 [--static apps/viewer/dist]`

use axum::{
    extract::Query,
    http::{header, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use fgui_model::{Project, SetOp, StructOp};
use std::collections::BTreeMap;
use serde::Deserialize;
use serde_json::Value;
use std::path::PathBuf;
use tower_http::{cors::CorsLayer, services::ServeDir};

#[derive(Debug, Deserialize)]
struct BaseQuery {
    project: String,
}

#[derive(Debug, Deserialize)]
struct ListQuery {
    project: String,
    package: Option<String>,
    kind: Option<String>,
}

#[derive(Debug, Deserialize)]
struct AssetQuery {
    project: String,
    package: String,
    /// 资源 id 或文件名
    id: String,
}

#[derive(Debug, Deserialize)]
struct ComponentQuery {
    project: String,
    package: String,
    component: String,
    /// 控制器页：`name:id,name2:id2`；缺省 = XML 的 selected（运行时）语义
    page: Option<String>,
}

fn fail(msg: String) -> Response {
    (StatusCode::BAD_REQUEST, Json(serde_json::json!({ "error": msg }))).into_response()
}

fn project(path: &str) -> Result<Project, Response> {
    Project::open(&PathBuf::from(path)).map_err(|e| fail(e.to_string()))
}

async fn info(Query(q): Query<BaseQuery>) -> Response {
    match project(&q.project) {
        Ok(p) => Json(p.info_json()).into_response(),
        Err(r) => r,
    }
}

async fn resources(Query(q): Query<ListQuery>) -> Response {
    match project(&q.project) {
        Ok(p) => Json(p.resources_json(q.package.as_deref(), q.kind.as_deref())).into_response(),
        Err(r) => r,
    }
}

/// 解析 `state:1,type:a`：页 id 是 `pages` 列表里的偶数位（`0,a,1,b` => 0/1）。
fn parse_pages(c: &fgui_model::Component, spec: &str) -> Result<BTreeMap<String, String>, String> {
    let mut out = BTreeMap::new();
    for part in spec.split(',').filter(|p| !p.trim().is_empty()) {
        let (name, id) = part
            .split_once(':')
            .ok_or_else(|| format!("page 需要 name:id 形式：{part}"))?;
        let name = name.trim();
        let id = id.trim();
        let ctrl = c
            .controllers()
            .into_iter()
            .find(|x| x.get("name").map(|n| n == name).unwrap_or(false))
            .ok_or_else(|| format!("组件没有控制器 {name}"))?;
        let pages = ctrl.get("pages").cloned().unwrap_or_default();
        let ids: Vec<&str> = pages.split(',').step_by(2).collect();
        if !ids.contains(&id) {
            return Err(format!("控制器 {name} 没有页 {id}（可选：{}）", ids.join(",")));
        }
        out.insert(name.to_string(), id.to_string());
    }
    Ok(out)
}

async fn component(Query(q): Query<ComponentQuery>) -> Response {
    let p = match project(&q.project) {
        Ok(p) => p,
        Err(r) => return r,
    };
    let pkg = match p.package(&q.package) {
        Ok(pkg) => pkg,
        Err(e) => return fail(e.to_string()),
    };
    let c = match p.load_component(pkg, &q.component) {
        Ok(c) => c,
        Err(e) => return fail(e.to_string()),
    };
    let pages = match q.page.as_deref() {
        None => c.controller_pages(),
        Some(spec) => match parse_pages(&c, spec) {
            Ok(pages) => pages,
            Err(e) => return fail(e),
        },
    };
    Json(p.component_json_with_pages(pkg, &c, &pages)).into_response()
}

async fn validate(Query(q): Query<BaseQuery>) -> Response {
    match project(&q.project) {
        Ok(p) => Json(p.validate_json()).into_response(),
        Err(r) => r,
    }
}

async fn asset(Query(q): Query<AssetQuery>) -> Response {
    let p = match project(&q.project) {
        Ok(p) => p,
        Err(r) => return r,
    };
    let path = match p.package(&q.package).and_then(|pkg| pkg.resource_path(&q.id)) {
        Ok(x) => x,
        Err(e) => return fail(e.to_string()),
    };
    let (root, canon) = match (p.root.canonicalize(), path.canonicalize()) {
        (Ok(r), Ok(c)) => (r, c),
        _ => return fail("路径无法解析".into()),
    };
    if !canon.starts_with(&root) {
        return (StatusCode::FORBIDDEN, "path outside project").into_response();
    }
    let mime = match canon
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .as_deref()
    {
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("webp") => "image/webp",
        Some("gif") => "image/gif",
        Some("svg") => "image/svg+xml",
        _ => "application/octet-stream",
    };
    match tokio::fs::read(&canon).await {
        Ok(bytes) => (
            [
                (header::CONTENT_TYPE, mime),
                (header::CACHE_CONTROL, "no-cache"),
            ],
            bytes,
        )
            .into_response(),
        Err(e) => fail(e.to_string()),
    }
}

#[derive(Debug, Deserialize)]
struct SetBody {
    project: String,
    package: String,
    component: String,
    element: String,
    #[serde(default)]
    attrs: BTreeMap<String, String>,
    #[serde(default)]
    remove: Vec<String>,
    #[serde(default)]
    dry_run: bool,
}

async fn set_props(Json(body): Json<SetBody>) -> Response {
    let p = match project(&body.project) {
        Ok(p) => p,
        Err(r) => return r,
    };
    let op = SetOp {
        package: body.package,
        component: body.component,
        element: body.element,
        attrs: body.attrs,
        remove: body.remove,
    };
    match p.apply(&[op], body.dry_run) {
        Ok(report) => match serde_json::to_value(&report) {
            Ok(v) => Json(v).into_response(),
            Err(e) => fail(e.to_string()),
        },
        Err(e) => fail(e.to_string()),
    }
}

#[derive(Debug, Deserialize)]
struct CommandsBody {
    project: String,
    #[serde(default)]
    commands: Vec<fgui_model::Command>,
    #[serde(default)]
    dry_run: bool,
}

/// 命令层：批量应用 + 返回逆命令（整批失败会回滚）。
async fn apply_commands(Json(body): Json<CommandsBody>) -> Response {
    let p = match project(&body.project) {
        Ok(p) => p,
        Err(r) => return r,
    };
    match p.apply_commands(&body.commands, body.dry_run) {
        Ok(report) => match serde_json::to_value(&report) {
            Ok(v) => Json(v).into_response(),
            Err(e) => fail(e.to_string()),
        },
        Err(e) => fail(e.to_string()),
    }
}

#[derive(Debug, Deserialize)]
struct UndoBody {
    project: String,
}

/// 撤销最近一次编辑（返回的 inverse 就是重做命令）。
async fn undo(Json(body): Json<UndoBody>) -> Response {
    let p = match project(&body.project) {
        Ok(p) => p,
        Err(r) => return r,
    };
    match p.undo_last() {
        Ok(Some(report)) => match serde_json::to_value(&report) {
            Ok(v) => Json(serde_json::json!({ "undone": true, "report": v })).into_response(),
            Err(e) => fail(e.to_string()),
        },
        Ok(None) => Json(serde_json::json!({ "undone": false, "report": null })).into_response(),
        Err(e) => fail(e.to_string()),
    }
}

#[derive(Debug, Deserialize)]
struct StructBody {
    project: String,
    ops: Vec<StructOp>,
    #[serde(default)]
    dry_run: bool,
}

/// 结构编辑（增删/复制/移动）：与 MCP 的 fgui_struct 走同一套 fgui-model 事务，
/// 校验失败会回滚；`dry_run` 只报告不落盘。
async fn struct_edit(Json(body): Json<StructBody>) -> Response {
    let p = match project(&body.project) {
        Ok(p) => p,
        Err(r) => return r,
    };
    match p.apply_struct(&body.ops, body.dry_run) {
        Ok(report) => match serde_json::to_value(&report) {
            Ok(v) => Json(v).into_response(),
            Err(e) => fail(e.to_string()),
        },
        Err(e) => fail(e.to_string()),
    }
}

async fn health() -> Json<Value> {
    Json(serde_json::json!({ "ok": true, "service": "fgui-http" }))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut port: u16 = 7878;
    let mut static_dir: Option<String> = None;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--port" => port = args.next().and_then(|v| v.parse().ok()).unwrap_or(7878),
            "--static" => static_dir = args.next(),
            other => eprintln!("unknown arg: {other}"),
        }
    }

    let api = Router::new()
        .route("/api/health", get(health))
        .route("/api/info", get(info))
        .route("/api/resources", get(resources))
        .route("/api/component", get(component))
        .route("/api/validate", get(validate))
        .route("/api/asset", get(asset))
        .route("/api/set", post(set_props))
        .route("/api/struct", post(struct_edit))
        .route("/api/commands", post(apply_commands))
        .route("/api/undo", post(undo));

    let mut app = api.layer(CorsLayer::permissive());
    if let Some(dir) = static_dir {
        app = app.fallback_service(ServeDir::new(dir).append_index_html_on_directories(true));
        eprintln!("static: serving viewer from given dir");
    }

    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], port));
    println!("fgui-http listening on http://{addr}");
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}
