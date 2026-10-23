//! 只读 HTTP API + 静态站点：给 Vue 外壳（P2）用的最小后端。
//!
//! 端点：
//! - `GET /api/info?project=...`
//! - `GET /api/resources?project=...&package=...&kind=...`
//! - `GET /api/component?project=...&package=...&component=...`
//! - `GET /api/validate?project=...`
//!
//! 启动：`fgui-http --port 7878 [--static apps/viewer/dist]`

use axum::{
    extract::Query,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use fgui_model::Project;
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
struct ComponentQuery {
    project: String,
    package: String,
    component: String,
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

async fn component(Query(q): Query<ComponentQuery>) -> Response {
    let p = match project(&q.project) {
        Ok(p) => p,
        Err(r) => return r,
    };
    let result = p
        .package(&q.package)
        .and_then(|pkg| p.load_component(pkg, &q.component));
    match result {
        Ok(c) => Json(c.json()).into_response(),
        Err(e) => fail(e.to_string()),
    }
}

async fn validate(Query(q): Query<BaseQuery>) -> Response {
    match project(&q.project) {
        Ok(p) => Json(p.validate_json()).into_response(),
        Err(r) => r,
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
        .route("/api/validate", get(validate));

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
