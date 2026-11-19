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
//! - `POST /api/create-package` / `POST /api/create-component`：新建包/组件
//! - `POST /api/import`：导入图片/字体/音频（可用源路径或 base64 上传）
//!
//! 默认只接受同源请求，并可用 `--token` 要求令牌；`--dev` 才开放任意 Origin。
//! 启动：`fgui-http --port 7878 [--static apps/viewer/dist] [--project <工程>] [--token <token>] [--dev]`

use axum::{
    extract::{Query, Request, State},
    http::{header, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use fgui_import::{import_checked, AssetKind, ImportRequest};
use fgui_model::{createproject, Project, SetOp, StructOp};
use serde::Deserialize;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use tower_http::{cors::CorsLayer, services::ServeDir};

#[derive(Clone)]
struct AppState {
    /// 启动时绑定的唯一工程；None = 每个请求自带 project。
    bound: Option<PathBuf>,
    /// 非空时 /api/* 必须带 X-Rea-Token 或 Authorization: Bearer。
    token: Option<String>,
    /// 显式 dev：允许任意 Origin（Vite 5178 等），仅此模式开 permissive CORS。
    dev: bool,
    port: u16,
    /// 收到 `/api/shutdown` 时通知主循环退出（给启动脚本“先关旧实例再起新的”用）。
    shutdown: std::sync::Arc<tokio::sync::Notify>,
    /// 每个工程当前活跃的分支（None/缺省 = 主干）。本地单用户编辑器，按工程根路径隔离。
    active_branches: std::sync::Arc<std::sync::Mutex<HashMap<PathBuf, String>>>,
}

#[derive(Debug, Deserialize)]
struct BaseQuery {
    project: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ListQuery {
    project: Option<String>,
    package: Option<String>,
    kind: Option<String>,
}

#[derive(Debug, Deserialize)]
struct AssetQuery {
    project: Option<String>,
    package: String,
    /// 资源 id 或文件名
    id: String,
}

#[derive(Debug, Deserialize)]
struct MovieclipQuery {
    project: Option<String>,
    package: String,
    id: String,
    /// 指定帧返回 PNG；省略则返回逐帧 meta（data URL + delay）
    #[serde(default)]
    frame: Option<usize>,
}

#[derive(Debug, Deserialize)]
struct MovieclipStateQuery {
    project: Option<String>,
    package: String,
    id: String,
}

#[derive(Debug, Deserialize)]
struct MovieclipDocBody {
    fps: i32,
    /// 原始 i8 帧频；0 表示 24。省略时按 fps 写。
    #[serde(default)]
    fps_raw: Option<i32>,
    speed: i32,
    repeat_delay: i32,
    swing: bool,
    width: i32,
    height: i32,
    frames: Vec<fgui_model::MovieclipFrame>,
    /// 每张纹理的 base64（PNG/JPEG）；直接写入 `.jta`。
    textures: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct MovieclipSaveBody {
    project: Option<String>,
    package: String,
    id: String,
    #[serde(default)]
    dry_run: bool,
    /// 读取时 `/api/movieclip/state` 返回的 hash；不一致拒绝覆盖。
    #[serde(default)]
    expect: Option<String>,
    doc: MovieclipDocBody,
}

#[derive(Debug, Deserialize)]
struct FontStateQuery {
    project: Option<String>,
    package: String,
    id: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct FontSaveBody {
    project: Option<String>,
    package: String,
    id: String,
    #[serde(default)]
    dry_run: bool,
    /// 读取时 `/api/font/state` 返回的 hash；不一致拒绝覆盖。
    #[serde(default)]
    expect: Option<String>,
    size: i32,
    line_height: i32,
    #[serde(default)]
    default_advance: i32,
    #[serde(default)]
    resizable: bool,
    #[serde(default)]
    colored: bool,
    glyphs: Vec<fgui_model::FontGlyph>,
}

#[derive(Debug, Deserialize)]
struct ComponentQuery {
    project: Option<String>,
    package: String,
    component: String,
    /// 控制器页：`name:id,name2:id2`；缺省 = XML 的 selected（运行时）语义
    page: Option<String>,
}

fn fail(msg: String) -> Response {
    (
        StatusCode::BAD_REQUEST,
        Json(serde_json::json!({ "error": msg })),
    )
        .into_response()
}

fn forbidden(msg: &str) -> Response {
    (
        StatusCode::FORBIDDEN,
        Json(serde_json::json!({ "error": msg })),
    )
        .into_response()
}

fn unauthorized() -> Response {
    (
        StatusCode::UNAUTHORIZED,
        Json(serde_json::json!({ "error": "需要有效的 X-Rea-Token" })),
    )
        .into_response()
}

#[allow(clippy::result_large_err)]
fn project_root(state: &AppState, requested: Option<&str>) -> Result<PathBuf, Response> {
    let path = match (&state.bound, requested) {
        (Some(bound), Some(requested)) => {
            let requested = PathBuf::from(requested)
                .canonicalize()
                .map_err(|e| fail(format!("project 路径无法解析：{e}")))?;
            if &requested != bound {
                return Err(forbidden("project 与启动时绑定的工程不一致"));
            }
            bound.clone()
        }
        (Some(bound), None) => bound.clone(),
        (None, Some(requested)) => PathBuf::from(requested),
        (None, None) => return Err(fail("缺少 project 参数".into())),
    };
    Ok(path)
}

fn branch_key(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}

fn resolve_project(state: &AppState, requested: Option<&str>) -> Result<Project, Response> {
    let path = project_root(state, requested)?;
    let key = branch_key(&path);
    let branch = state
        .active_branches
        .lock()
        .ok()
        .and_then(|map| map.get(&key).cloned());
    Project::open_branch(&path, branch.as_deref()).map_err(|e| fail(e.to_string()))
}

fn origin_allowed(origin: &str, port: u16) -> bool {
    [
        format!("http://127.0.0.1:{port}"),
        format!("http://localhost:{port}"),
        format!("http://[::1]:{port}"),
    ]
    .iter()
    .any(|allowed| allowed == origin)
}

fn request_token(req: &Request) -> Option<String> {
    req.headers()
        .get("x-rea-token")
        .and_then(|v| v.to_str().ok())
        .map(str::to_string)
        .or_else(|| {
            req.headers()
                .get(header::AUTHORIZATION)
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.strip_prefix("Bearer "))
                .map(str::to_string)
        })
        .or_else(|| {
            // 静态查看器给 <img>/<canvas> 资源 URL 带 token 用；本地工具，可接受。
            req.uri().query().and_then(|q| {
                q.split('&')
                    .find_map(|p| p.strip_prefix("token="))
                    .filter(|t| !t.is_empty())
                    .map(str::to_string)
            })
        })
}

async fn guard(State(state): State<AppState>, req: Request, next: Next) -> Response {
    let path = req.uri().path().to_string();
    if path.starts_with("/api/") && path != "/api/health" {
        if let Some(expected) = &state.token {
            if request_token(&req).as_deref() != Some(expected.as_str()) {
                return unauthorized();
            }
        }
        // 默认只允许同源；curl / Node 脚本没有 Origin，按本地可信调用处理。
        if !state.dev {
            if let Some(origin) = req.headers().get(header::ORIGIN) {
                let Ok(origin) = origin.to_str() else {
                    return forbidden("Origin 非法");
                };
                if !origin_allowed(origin, state.port) {
                    return forbidden("跨域写请求被拒绝；开发模式请显式加 --dev");
                }
            }
        }
    }
    next.run(req).await
}

async fn info(State(state): State<AppState>, Query(q): Query<BaseQuery>) -> Response {
    match resolve_project(&state, q.project.as_deref()) {
        Ok(p) => Json(p.info_json()).into_response(),
        Err(r) => r,
    }
}

async fn resources(State(state): State<AppState>, Query(q): Query<ListQuery>) -> Response {
    match resolve_project(&state, q.project.as_deref()) {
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
            return Err(format!(
                "控制器 {name} 没有页 {id}（可选：{}）",
                ids.join(",")
            ));
        }
        out.insert(name.to_string(), id.to_string());
    }
    Ok(out)
}

async fn component(State(state): State<AppState>, Query(q): Query<ComponentQuery>) -> Response {
    let p = match resolve_project(&state, q.project.as_deref()) {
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

/// movieclip 第一帧 PNG（设计态预览）。
async fn movieclip(State(state): State<AppState>, Query(q): Query<MovieclipQuery>) -> Response {
    let p = match resolve_project(&state, q.project.as_deref()) {
        Ok(p) => p,
        Err(r) => return r,
    };
    let pkg = match p.package(&q.package) {
        Ok(pkg) => pkg,
        Err(e) => return fail(e.to_string()),
    };
    let Some(res) = pkg.resource_by_id(&q.id) else {
        return fail(format!("找不到资源 {}", q.id));
    };
    if res.kind != "movieclip" {
        return fail(format!("{} 不是 movieclip", q.id));
    }
    let path = match pkg.resource_path(&q.id) {
        Ok(path) => path,
        Err(e) => return fail(e.to_string()),
    };
    match fgui_publish::xmlpkg::movieclip_frames_png(&path, &res.id) {
        Ok(frames) if frames.is_empty() => fail("movieclip 没有可预览的帧".into()),
        Ok(frames) => {
            if let Some(index) = q.frame {
                let Some((_, png)) = frames.get(index) else {
                    return fail(format!("帧 {index} 越界（共 {} 帧）", frames.len()));
                };
                return (
                    [
                        (header::CONTENT_TYPE, "image/png"),
                        (header::CACHE_CONTROL, "no-cache"),
                    ],
                    png.clone(),
                )
                    .into_response();
            }
            use base64::Engine;
            let frames: Vec<Value> = frames
                .iter()
                .enumerate()
                .map(|(index, (delay, png))| {
                    serde_json::json!({
                        "index": index,
                        "delay": delay,
                        "png": format!(
                            "data:image/png;base64,{}",
                            base64::engine::general_purpose::STANDARD.encode(png)
                        ),
                    })
                })
                .collect();
            Json(serde_json::json!({ "count": frames.len(), "frames": frames })).into_response()
        }
        Err(e) => fail(e.to_string()),
    }
}

/// MovieClip 帧编辑状态：帧表 + 纹理字节（base64）+ 文件 hash。
async fn movieclip_state(
    State(state): State<AppState>,
    Query(q): Query<MovieclipStateQuery>,
) -> Response {
    let p = match resolve_project(&state, q.project.as_deref()) {
        Ok(p) => p,
        Err(r) => return r,
    };
    let file = match p.read_movieclip(&q.package, &q.id) {
        Ok(f) => f,
        Err(e) => return fail(e.to_string()),
    };
    use base64::Engine;
    let textures: Vec<Value> = file
        .state
        .textures
        .iter()
        .map(|bytes| {
            serde_json::json!({
                "mime": fgui_model::movieclipedit::texture_mime(bytes),
                "data": base64::engine::general_purpose::STANDARD.encode(bytes),
            })
        })
        .collect();
    Json(serde_json::json!({
        "package": file.package,
        "id": file.id,
        "name": file.name,
        "file": file.file,
        "hash": file.hash,
        "version": file.state.version,
        "fps": file.state.fps,
        "fpsRaw": file.state.fps_raw,
        "speed": file.state.speed,
        "repeatDelay": file.state.repeat_delay,
        "swing": file.state.swing,
        "width": file.state.width,
        "height": file.state.height,
        "frames": file.state.frames,
        "textures": textures,
    }))
    .into_response()
}

/// 保存 MovieClip 帧文档；`.jta` 原子写，`expect` 做乐观并发校验。
async fn save_movieclip(
    State(state): State<AppState>,
    Json(body): Json<MovieclipSaveBody>,
) -> Response {
    let p = match resolve_project(&state, body.project.as_deref()) {
        Ok(p) => p,
        Err(r) => return r,
    };
    use base64::Engine;
    let mut textures = Vec::with_capacity(body.doc.textures.len());
    for (index, data) in body.doc.textures.iter().enumerate() {
        let bytes = match base64::engine::general_purpose::STANDARD.decode(data) {
            Ok(bytes) => bytes,
            Err(e) => return fail(format!("纹理 {index} 不是合法 base64：{e}")),
        };
        textures.push(bytes);
    }
    let edit = fgui_model::MovieclipEdit {
        fps: body.doc.fps,
        fps_raw: body.doc.fps_raw.unwrap_or(body.doc.fps),
        speed: body.doc.speed,
        repeat_delay: body.doc.repeat_delay,
        swing: body.doc.swing,
        width: body.doc.width,
        height: body.doc.height,
        frames: body.doc.frames,
        textures,
    };
    match p.save_movieclip(
        &body.package,
        &body.id,
        &edit,
        body.expect.as_deref(),
        body.dry_run,
    ) {
        Ok(report) => Json(report).into_response(),
        Err(e) => fail(e.to_string()),
    }
}

/// 位图字体 `.fnt` 的字形表 + 当前文件哈希。
async fn font_state(State(state): State<AppState>, Query(q): Query<FontStateQuery>) -> Response {
    let p = match resolve_project(&state, q.project.as_deref()) {
        Ok(p) => p,
        Err(r) => return r,
    };
    let file = match p.read_font(&q.package, &q.id) {
        Ok(f) => f,
        Err(e) => return fail(e.to_string()),
    };
    Json(serde_json::json!({
        "package": file.package,
        "id": file.id,
        "name": file.name,
        "file": file.file,
        "hash": file.hash,
        "format": file.state.format,
        "face": file.state.face,
        "size": file.state.size,
        "lineHeight": file.state.line_height,
        "defaultAdvance": file.state.default_advance,
        "resizable": file.state.resizable,
        "colored": file.state.colored,
        "atlas": file.state.atlas,
        "atlasImage": file.state.atlas_image,
        "glyphs": file.state.glyphs,
    }))
    .into_response()
}

/// 保存位图字体；`.fnt` 原子写，`expect` 做乐观并发校验。
async fn save_font(State(state): State<AppState>, Json(body): Json<FontSaveBody>) -> Response {
    let p = match resolve_project(&state, body.project.as_deref()) {
        Ok(p) => p,
        Err(r) => return r,
    };
    let edit = fgui_model::FontEdit {
        size: body.size,
        line_height: body.line_height,
        default_advance: body.default_advance,
        resizable: body.resizable,
        colored: body.colored,
        glyphs: body.glyphs,
    };
    match p.save_font(
        &body.package,
        &body.id,
        &edit,
        body.expect.as_deref(),
        body.dry_run,
    ) {
        Ok(report) => Json(report).into_response(),
        Err(e) => fail(e.to_string()),
    }
}

async fn validate(State(state): State<AppState>, Query(q): Query<BaseQuery>) -> Response {
    match resolve_project(&state, q.project.as_deref()) {
        Ok(p) => Json(p.validate_json()).into_response(),
        Err(r) => r,
    }
}

async fn asset(State(state): State<AppState>, Query(q): Query<AssetQuery>) -> Response {
    let p = match resolve_project(&state, q.project.as_deref()) {
        Ok(p) => p,
        Err(r) => return r,
    };
    let path = match p
        .package(&q.package)
        .and_then(|pkg| pkg.resource_path(&q.id))
    {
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
    project: Option<String>,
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

async fn set_props(State(state): State<AppState>, Json(body): Json<SetBody>) -> Response {
    let p = match resolve_project(&state, body.project.as_deref()) {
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
    project: Option<String>,
    #[serde(default)]
    commands: Vec<fgui_model::Command>,
    #[serde(default)]
    dry_run: bool,
    /// 上一份 CommandReport.files；用于撤销/重做时拒绝覆盖外部改动
    #[serde(default)]
    expect: Option<BTreeMap<String, String>>,
}

/// 命令层：批量应用 + 返回逆命令（整批失败会回滚）。
async fn apply_commands(State(state): State<AppState>, Json(body): Json<CommandsBody>) -> Response {
    let p = match resolve_project(&state, body.project.as_deref()) {
        Ok(p) => p,
        Err(r) => return r,
    };
    match p.apply_commands_checked(&body.commands, body.dry_run, body.expect.as_ref()) {
        Ok(report) => match serde_json::to_value(&report) {
            Ok(v) => Json(v).into_response(),
            Err(e) => fail(e.to_string()),
        },
        Err(e) => fail(e.to_string()),
    }
}

#[derive(Debug, Deserialize)]
struct ResourceEditBody {
    project: Option<String>,
    package: String,
    id: String,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    path: Option<String>,
}

async fn rename_resource(
    State(state): State<AppState>,
    Json(body): Json<ResourceEditBody>,
) -> Response {
    let p = match resolve_project(&state, body.project.as_deref()) {
        Ok(p) => p,
        Err(r) => return r,
    };
    match p.rename_resource(&body.package, &body.id, body.name.as_deref().unwrap_or("")) {
        Ok(r) => Json(r).into_response(),
        Err(e) => fail(e.to_string()),
    }
}

async fn move_resource(
    State(state): State<AppState>,
    Json(body): Json<ResourceEditBody>,
) -> Response {
    let p = match resolve_project(&state, body.project.as_deref()) {
        Ok(p) => p,
        Err(r) => return r,
    };
    match p.move_resource(&body.package, &body.id, body.path.as_deref().unwrap_or("/")) {
        Ok(r) => Json(r).into_response(),
        Err(e) => fail(e.to_string()),
    }
}

async fn delete_resource(
    State(state): State<AppState>,
    Json(body): Json<ResourceEditBody>,
) -> Response {
    let p = match resolve_project(&state, body.project.as_deref()) {
        Ok(p) => p,
        Err(r) => return r,
    };
    match p.delete_resource(&body.package, &body.id) {
        Ok(r) => Json(r).into_response(),
        Err(e) => fail(e.to_string()),
    }
}

async fn copy_resource(
    State(state): State<AppState>,
    Json(body): Json<ResourceEditBody>,
) -> Response {
    let p = match resolve_project(&state, body.project.as_deref()) {
        Ok(p) => p,
        Err(r) => return r,
    };
    match p.copy_resource(&body.package, &body.id, body.name.as_deref()) {
        Ok(r) => Json(r).into_response(),
        Err(e) => fail(e.to_string()),
    }
}

#[derive(Debug, Deserialize)]
struct CreateFolderBody {
    project: Option<String>,
    package: String,
    #[serde(default)]
    path: Option<String>,
    name: String,
}

async fn create_folder(
    State(state): State<AppState>,
    Json(body): Json<CreateFolderBody>,
) -> Response {
    let p = match resolve_project(&state, body.project.as_deref()) {
        Ok(p) => p,
        Err(r) => return r,
    };
    match p.create_folder(
        &body.package,
        body.path.as_deref().unwrap_or("/"),
        &body.name,
    ) {
        Ok(r) => Json(r).into_response(),
        Err(e) => fail(e.to_string()),
    }
}

#[derive(Debug, Deserialize)]
struct RenameFolderBody {
    project: Option<String>,
    package: String,
    path: String,
    name: String,
}

async fn rename_folder(
    State(state): State<AppState>,
    Json(body): Json<RenameFolderBody>,
) -> Response {
    let p = match resolve_project(&state, body.project.as_deref()) {
        Ok(p) => p,
        Err(r) => return r,
    };
    match p.rename_folder(&body.package, &body.path, &body.name) {
        Ok(r) => Json(r).into_response(),
        Err(e) => fail(e.to_string()),
    }
}

#[derive(Debug, Deserialize)]
struct DeleteFolderBody {
    project: Option<String>,
    package: String,
    path: String,
    #[serde(default)]
    dry_run: bool,
    #[serde(default)]
    force: bool,
}

async fn delete_folder(
    State(state): State<AppState>,
    Json(body): Json<DeleteFolderBody>,
) -> Response {
    let p = match resolve_project(&state, body.project.as_deref()) {
        Ok(p) => p,
        Err(r) => return r,
    };
    match p.delete_folder(&body.package, &body.path, body.dry_run, body.force) {
        Ok(r) => Json(r).into_response(),
        Err(e) => fail(e.to_string()),
    }
}

#[derive(Debug, Deserialize)]
struct DuplicateFolderBody {
    project: Option<String>,
    package: String,
    path: String,
}

async fn duplicate_folder(
    State(state): State<AppState>,
    Json(body): Json<DuplicateFolderBody>,
) -> Response {
    let p = match resolve_project(&state, body.project.as_deref()) {
        Ok(p) => p,
        Err(r) => return r,
    };
    match p.duplicate_folder(&body.package, &body.path) {
        Ok(r) => Json(r).into_response(),
        Err(e) => fail(e.to_string()),
    }
}

#[derive(Debug, Deserialize)]
struct PasteBody {
    project: Option<String>,
    package: String,
    #[serde(default)]
    path: Option<String>,
    #[serde(default)]
    items: Vec<fgui_model::resourceedit::PasteItem>,
}

async fn paste_resources(State(state): State<AppState>, Json(body): Json<PasteBody>) -> Response {
    let p = match resolve_project(&state, body.project.as_deref()) {
        Ok(p) => p,
        Err(r) => return r,
    };
    match p.paste_resources(
        &body.package,
        body.path.as_deref().unwrap_or("/"),
        &body.items,
    ) {
        Ok(r) => Json(r).into_response(),
        Err(e) => fail(e.to_string()),
    }
}

#[derive(Debug, Deserialize)]
struct ExportedBody {
    project: Option<String>,
    package: String,
    id: String,
    exported: bool,
}

async fn set_resource_exported(
    State(state): State<AppState>,
    Json(body): Json<ExportedBody>,
) -> Response {
    let p = match resolve_project(&state, body.project.as_deref()) {
        Ok(p) => p,
        Err(r) => return r,
    };
    match p.set_resource_exported(&body.package, &body.id, body.exported) {
        Ok(r) => Json(r).into_response(),
        Err(e) => fail(e.to_string()),
    }
}

#[derive(Debug, Deserialize)]
struct ImageScaleBody {
    project: Option<String>,
    package: String,
    id: String,
    /// `normal`（无缩放）/ `9grid` / `tile`
    #[serde(default)]
    mode: Option<String>,
    /// `x,y,w,h`；`mode=9grid` 时必填
    #[serde(default)]
    scale9grid: Option<String>,
}

/// 解析 `x,y,w,h`；空串当作“没给”。
fn parse_grid4(spec: Option<&str>) -> Result<Option<[i32; 4]>, String> {
    let Some(raw) = spec.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    let parts: Vec<&str> = raw.split(',').map(str::trim).collect();
    if parts.len() != 4 {
        return Err(format!("九宫格需要 4 个值 x,y,w,h：{raw}"));
    }
    let mut out = [0i32; 4];
    for (i, p) in parts.iter().enumerate() {
        out[i] = p
            .parse::<i32>()
            .map_err(|_| format!("九宫格第 {} 个值不是整数：{p}", i + 1))?;
    }
    Ok(Some(out))
}

async fn set_resource_scale9(
    State(state): State<AppState>,
    Json(body): Json<ImageScaleBody>,
) -> Response {
    let grid = match parse_grid4(body.scale9grid.as_deref()) {
        Ok(v) => v,
        Err(e) => return fail(e),
    };
    let p = match resolve_project(&state, body.project.as_deref()) {
        Ok(p) => p,
        Err(r) => return r,
    };
    let mode = body.mode.as_deref().unwrap_or("normal");
    match p.set_image_scale(&body.package, &body.id, mode, grid) {
        Ok(r) => Json(r).into_response(),
        Err(e) => fail(e.to_string()),
    }
}

#[derive(Debug, Deserialize)]
struct ReplaceResourceBody {
    project: Option<String>,
    package: String,
    id: String,
    /// 服务器本地源文件路径（与 data_base64 二选一）
    #[serde(default)]
    source: Option<String>,
    /// 浏览器上传内容
    #[serde(default)]
    data_base64: Option<String>,
    /// 上传文件名（只用于生成临时文件后缀）
    #[serde(default)]
    name: Option<String>,
}

fn write_temp_upload(data: &str, name: Option<&str>) -> Result<PathBuf, String> {
    use base64::Engine;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(data)
        .map_err(|e| format!("上传内容不是合法 base64：{e}"))?;
    let safe = name
        .and_then(|n| std::path::Path::new(n).file_name().and_then(|s| s.to_str()))
        .unwrap_or("upload.bin");
    let path = std::env::temp_dir().join(format!(
        "rea-replace-{}-{}-{safe}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    std::fs::write(&path, bytes).map_err(|e| format!("写临时上传文件失败：{e}"))?;
    Ok(path)
}

async fn replace_resource(
    State(state): State<AppState>,
    Json(body): Json<ReplaceResourceBody>,
) -> Response {
    let p = match resolve_project(&state, body.project.as_deref()) {
        Ok(p) => p,
        Err(r) => return r,
    };
    let mut temp: Option<PathBuf> = None;
    let source = if let Some(path) = body
        .source
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        PathBuf::from(path)
    } else if let Some(data) = body
        .data_base64
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        match write_temp_upload(data, body.name.as_deref()) {
            Ok(path) => {
                temp = Some(path.clone());
                path
            }
            Err(e) => return fail(e),
        }
    } else {
        return fail("Update Resource 需要 source 或 data_base64".into());
    };
    let report = p.replace_resource(&body.package, &body.id, &source);
    if let Some(path) = temp {
        let _ = std::fs::remove_file(path);
    }
    match report {
        Ok(r) => Json(r).into_response(),
        Err(e) => fail(e.to_string()),
    }
}

#[derive(Debug, Deserialize)]
struct PackageQuery {
    project: Option<String>,
    package: String,
}

async fn package_meta(State(state): State<AppState>, Query(q): Query<PackageQuery>) -> Response {
    let p = match resolve_project(&state, q.project.as_deref()) {
        Ok(p) => p,
        Err(r) => return r,
    };
    match p.package_settings(&q.package) {
        Ok(r) => Json(r).into_response(),
        Err(e) => fail(e.to_string()),
    }
}

#[derive(Debug, Deserialize)]
struct PackageSettingsBody {
    project: Option<String>,
    package: String,
    #[serde(default)]
    jpeg_quality: Option<i32>,
    #[serde(default)]
    compress_png: Option<bool>,
}

async fn set_package_settings(
    State(state): State<AppState>,
    Json(body): Json<PackageSettingsBody>,
) -> Response {
    let p = match resolve_project(&state, body.project.as_deref()) {
        Ok(p) => p,
        Err(r) => return r,
    };
    match p.set_package_settings(&body.package, body.jpeg_quality, body.compress_png) {
        Ok(r) => Json(r).into_response(),
        Err(e) => fail(e.to_string()),
    }
}

#[derive(Debug, Deserialize)]
struct PackageExportBody {
    project: Option<String>,
    package: String,
    #[serde(default)]
    out: Option<String>,
}

/// 整包导出为 `.fairypackage`（ZIP，工程目录内）。缺省写到 `out/<包名>.fairypackage`。
async fn export_package_bundle(
    State(state): State<AppState>,
    Json(body): Json<PackageExportBody>,
) -> Response {
    let p = match resolve_project(&state, body.project.as_deref()) {
        Ok(p) => p,
        Err(r) => return r,
    };
    let out = body
        .out
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| format!("out/{}.fairypackage", body.package));
    match p.export_package_bundle(&body.package, std::path::Path::new(&out)) {
        Ok(r) => Json(r).into_response(),
        Err(e) => fail(e.to_string()),
    }
}

#[derive(Debug, Deserialize)]
struct PackageImportBody {
    project: Option<String>,
    #[serde(default)]
    data_base64: Option<String>,
    #[serde(default)]
    source: Option<String>,
    #[serde(default)]
    mode: Option<String>,
    #[serde(default)]
    package: Option<String>,
    #[serde(default)]
    path: Option<String>,
    #[serde(default)]
    dry_run: bool,
}

/// 导入 `.fairypackage`：`new` 建新包，`existing` 合并进已有包的指定路径。
async fn import_package_bundle(
    State(state): State<AppState>,
    Json(body): Json<PackageImportBody>,
) -> Response {
    let p = match resolve_project(&state, body.project.as_deref()) {
        Ok(p) => p,
        Err(r) => return r,
    };
    let bytes = if let Some(data) = body.data_base64.as_deref() {
        use base64::Engine;
        let data = data
            .strip_prefix("data:")
            .and_then(|s| s.split_once(",").map(|(_, rest)| rest))
            .unwrap_or(data);
        match base64::engine::general_purpose::STANDARD.decode(data) {
            Ok(b) => b,
            Err(e) => return fail(format!("资源包不是合法 base64：{e}")),
        }
    } else if let Some(source) = body.source.as_deref() {
        match tokio::fs::read(source).await {
            Ok(b) => b,
            Err(e) => return fail(format!("读取资源包失败：{e}")),
        }
    } else {
        return fail("导入资源包需要 source 或 data_base64".into());
    };
    if body.dry_run {
        return match p.inspect_package_bundle(&bytes) {
            Ok(info) => Json(info).into_response(),
            Err(e) => fail(e.to_string()),
        };
    }
    let mode = body.mode.as_deref().unwrap_or("new");
    match p.import_package_bundle(
        &bytes,
        mode,
        body.package.as_deref(),
        body.path.as_deref(),
        false,
    ) {
        Ok(r) => Json(r).into_response(),
        Err(e) => fail(e.to_string()),
    }
}

#[derive(Debug, Deserialize)]
struct RemovePackageBody {
    project: Option<String>,
    package: String,
    #[serde(default)]
    dry_run: bool,
}

async fn remove_package(
    State(state): State<AppState>,
    Json(body): Json<RemovePackageBody>,
) -> Response {
    let p = match resolve_project(&state, body.project.as_deref()) {
        Ok(p) => p,
        Err(r) => return r,
    };
    match p.remove_package(&body.package, body.dry_run) {
        Ok(r) => Json(r).into_response(),
        Err(e) => fail(e.to_string()),
    }
}

#[derive(Debug, Deserialize)]
struct RevealBody {
    project: Option<String>,
    package: String,
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    path: Option<String>,
    #[serde(default)]
    dry_run: bool,
}

#[cfg(windows)]
fn spawn_reveal(path: &std::path::Path, is_file: bool) -> Result<(), String> {
    let mut cmd = std::process::Command::new("explorer");
    if is_file {
        cmd.arg("/select,").arg(path);
    } else {
        cmd.arg(path);
    }
    cmd.spawn()
        .map(|_| ())
        .map_err(|e| format!("打开资源管理器失败：{e}"))
}

#[cfg(not(windows))]
fn spawn_reveal(path: &std::path::Path, is_file: bool) -> Result<(), String> {
    let target = if is_file {
        path.parent().unwrap_or(path)
    } else {
        path
    };
    std::process::Command::new("xdg-open")
        .arg(target)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("打开文件管理器失败：{e}"))
}

async fn reveal(State(state): State<AppState>, Json(body): Json<RevealBody>) -> Response {
    let p = match resolve_project(&state, body.project.as_deref()) {
        Ok(p) => p,
        Err(r) => return r,
    };
    let pkg = match p.package(&body.package) {
        Ok(pkg) => pkg,
        Err(e) => return fail(e.to_string()),
    };
    let (target, is_file) = if let Some(id) = body.id.as_deref().filter(|s| !s.trim().is_empty()) {
        match pkg.resource_by_id(id).or_else(|| pkg.resource_by_name(id)) {
            Some(res) => {
                let path = pkg.resource_file(res);
                let is_file = res.file.is_some();
                (path, is_file)
            }
            None => return fail(format!("资源 {id} 不存在")),
        }
    } else if let Some(path) = body.path.as_deref().filter(|s| !s.trim().is_empty()) {
        if path.split('/').any(|seg| seg == "..") {
            return fail(format!("包内路径不能包含 ..：{path}"));
        }
        (pkg.dir().join(path.trim_start_matches('/')), false)
    } else {
        (pkg.dir().to_path_buf(), false)
    };
    let exists = target.exists();
    let canonical = match target.canonicalize() {
        Ok(v) => v,
        Err(e) => return fail(format!("路径不存在：{}（{e}）", target.display())),
    };
    let root = match p.root.canonicalize() {
        Ok(v) => v,
        Err(e) => return fail(format!("工程根目录无法解析：{e}")),
    };
    if !canonical.starts_with(&root) {
        return fail("拒绝打开工程目录之外的路径".into());
    }
    let spawned = if body.dry_run {
        false
    } else {
        match spawn_reveal(&canonical, is_file) {
            Ok(()) => true,
            Err(e) => return fail(e),
        }
    };
    Json(serde_json::json!({
        "path": canonical.display().to_string(),
        "exists": exists,
        "dry_run": body.dry_run,
        "spawned": spawned,
    }))
    .into_response()
}

#[derive(Debug, Deserialize)]
struct OpenBody {
    project: Option<String>,
    package: String,
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    path: Option<String>,
    #[serde(default)]
    dry_run: bool,
}

/// 用系统默认程序打开资源文件（`Open with Default`）。目录则退回资源管理器。
#[cfg(windows)]
fn spawn_open_file(path: &std::path::Path) -> Result<(), String> {
    std::process::Command::new("cmd")
        .arg("/c")
        .arg("start")
        .arg("")
        .arg(path)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("调用默认程序失败：{e}"))
}

#[cfg(not(windows))]
fn spawn_open_file(path: &std::path::Path) -> Result<(), String> {
    std::process::Command::new("xdg-open")
        .arg(path)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("调用默认程序失败：{e}"))
}

async fn open_external(State(state): State<AppState>, Json(body): Json<OpenBody>) -> Response {
    let p = match resolve_project(&state, body.project.as_deref()) {
        Ok(p) => p,
        Err(r) => return r,
    };
    let pkg = match p.package(&body.package) {
        Ok(pkg) => pkg,
        Err(e) => return fail(e.to_string()),
    };
    let target = if let Some(id) = body.id.as_deref().filter(|s| !s.trim().is_empty()) {
        match pkg.resource_by_id(id).or_else(|| pkg.resource_by_name(id)) {
            Some(res) => pkg.resource_file(res),
            None => return fail(format!("资源 {id} 不存在")),
        }
    } else if let Some(path) = body.path.as_deref().filter(|s| !s.trim().is_empty()) {
        if path.split('/').any(|seg| seg == "..") {
            return fail(format!("包内路径不能包含 ..：{path}"));
        }
        pkg.dir().join(path.trim_start_matches('/'))
    } else {
        pkg.dir().to_path_buf()
    };
    let canonical = match target.canonicalize() {
        Ok(v) => v,
        Err(e) => return fail(format!("路径不存在：{}（{e}）", target.display())),
    };
    let root = match p.root.canonicalize() {
        Ok(v) => v,
        Err(e) => return fail(format!("工程根目录无法解析：{e}")),
    };
    if !canonical.starts_with(&root) {
        return fail("拒绝打开工程目录之外的路径".into());
    }
    let is_dir = canonical.is_dir();
    let spawned = if body.dry_run {
        false
    } else {
        let opened = if is_dir {
            spawn_reveal(&canonical, false)
        } else {
            spawn_open_file(&canonical)
        };
        match opened {
            Ok(()) => true,
            Err(e) => return fail(e),
        }
    };
    Json(serde_json::json!({
        "path": canonical.display().to_string(),
        "is_dir": is_dir,
        "kind": if is_dir { "folder" } else { "file" },
        "dry_run": body.dry_run,
        "spawned": spawned,
    }))
    .into_response()
}

#[derive(Debug, Deserialize)]
struct NodeEditBody {
    project: Option<String>,
    package: String,
    component: String,
    parent: String,
    kind: String,
    #[serde(default)]
    index: Option<usize>,
    action: String,
    #[serde(default)]
    attrs: BTreeMap<String, String>,
}

/// 元件子节点（relation / gear*）编辑。
async fn edit_node(State(state): State<AppState>, Json(body): Json<NodeEditBody>) -> Response {
    let p = match resolve_project(&state, body.project.as_deref()) {
        Ok(p) => p,
        Err(r) => return r,
    };
    match p.edit_node(
        &body.package,
        &body.component,
        &body.parent,
        &body.kind,
        body.index,
        &body.action,
        &body.attrs,
    ) {
        Ok(()) => Json(serde_json::json!({ "written": true })).into_response(),
        Err(e) => fail(e.to_string()),
    }
}

#[derive(Debug, Deserialize)]
struct ControllerBody {
    project: Option<String>,
    package: String,
    component: String,
    /// add / remove / rename / set
    action: String,
    name: String,
    #[serde(default)]
    new_name: Option<String>,
    #[serde(default)]
    pages: Option<String>,
    #[serde(default)]
    selected: Option<String>,
}

/// 控制器新建/删除/重命名/改页。重命名会同步 controller/selectionController/
/// controllers 引用。
async fn edit_controller(
    State(state): State<AppState>,
    Json(body): Json<ControllerBody>,
) -> Response {
    let p = match resolve_project(&state, body.project.as_deref()) {
        Ok(p) => p,
        Err(r) => return r,
    };
    match p.edit_controller(
        &body.package,
        &body.component,
        &body.action,
        &body.name,
        body.new_name.as_deref(),
        body.pages.as_deref(),
        body.selected.as_deref(),
    ) {
        Ok(r) => Json(r).into_response(),
        Err(e) => fail(e.to_string()),
    }
}

#[derive(Debug, Deserialize)]
struct CreateProjectBody {
    /// 父目录（不存在时自动创建）
    dir: String,
    name: String,
    #[serde(default)]
    project_type: Option<String>,
}

/// 新建工程：目标目录必须不存在或为空；成功后返回默认包/组件。
async fn create_project(
    State(_state): State<AppState>,
    Json(body): Json<CreateProjectBody>,
) -> Response {
    let parent = std::path::PathBuf::from(body.dir.trim());
    if let Err(e) = std::fs::create_dir_all(&parent) {
        return fail(format!("无法创建父目录 {}：{e}", parent.display()));
    }
    match createproject::create_project(
        &parent,
        &body.name,
        body.project_type.as_deref().unwrap_or("Unity"),
    ) {
        Ok(r) => Json(r).into_response(),
        Err(e) => fail(e.to_string()),
    }
}

#[derive(Debug, Deserialize)]
struct ProjectMetaBody {
    project: Option<String>,
    #[serde(rename = "type")]
    project_type: Option<String>,
}

async fn branches(State(state): State<AppState>, Query(q): Query<BaseQuery>) -> Response {
    let p = match resolve_project(&state, q.project.as_deref()) {
        Ok(p) => p,
        Err(r) => return r,
    };
    match fgui_model::branchedit::list_branches(&p.root) {
        Ok(out) => Json(serde_json::json!({ "branches": out })).into_response(),
        Err(e) => fail(e.to_string()),
    }
}

#[derive(Debug, Deserialize)]
struct PackageBranchQuery {
    project: Option<String>,
    package: String,
}

#[derive(Debug, Deserialize)]
struct PackageBranchBody {
    project: Option<String>,
    branch: String,
    package: String,
    #[serde(default)]
    dry_run: bool,
}

#[derive(Debug, Deserialize)]
struct BranchBody {
    project: Option<String>,
    action: String,
    name: String,
    #[serde(default)]
    new_name: Option<String>,
}

async fn edit_branch(State(state): State<AppState>, Json(body): Json<BranchBody>) -> Response {
    let p = match resolve_project(&state, body.project.as_deref()) {
        Ok(p) => p,
        Err(r) => return r,
    };
    match p.edit_branch(&body.action, &body.name, body.new_name.as_deref()) {
        Ok(r) => Json(r).into_response(),
        Err(e) => fail(e.to_string()),
    }
}

/// 某个包在各分支下的副本清单。
async fn package_branches(
    State(state): State<AppState>,
    Query(q): Query<PackageBranchQuery>,
) -> Response {
    let p = match resolve_project(&state, q.project.as_deref()) {
        Ok(p) => p,
        Err(r) => return r,
    };
    match p.list_package_branches(&q.package) {
        Ok(items) => Json(serde_json::json!({
            "package": q.package,
            "count": items.len(),
            "branches": items,
        }))
        .into_response(),
        Err(e) => fail(e.to_string()),
    }
}

/// 给包创建分支副本（`assets_<branch>/<pkg>/package_branch.xml`）。
async fn create_package_branch(
    State(state): State<AppState>,
    Json(body): Json<PackageBranchBody>,
) -> Response {
    let p = match resolve_project(&state, body.project.as_deref()) {
        Ok(p) => p,
        Err(r) => return r,
    };
    match p.create_package_branch(&body.branch, &body.package, body.dry_run) {
        Ok(r) => Json(r).into_response(),
        Err(e) => fail(e.to_string()),
    }
}

#[derive(Debug, Deserialize)]
struct ActiveBranchBody {
    project: Option<String>,
    #[serde(default)]
    branch: Option<String>,
}

/// 当前活跃分支 + 可选分支名。分支切换是进程内状态（本地编辑器单用户）。
async fn branch_active(State(state): State<AppState>, Query(q): Query<BaseQuery>) -> Response {
    let root = match project_root(&state, q.project.as_deref()) {
        Ok(root) => root,
        Err(r) => return r,
    };
    let key = branch_key(&root);
    let branches = fgui_model::branchedit::list_branches(&root).unwrap_or_default();
    let active = state
        .active_branches
        .lock()
        .ok()
        .and_then(|map| map.get(&key).cloned())
        .filter(|b| branches.contains(b))
        .unwrap_or_default();
    Json(serde_json::json!({ "branch": active, "branches": branches })).into_response()
}

async fn set_active_branch(
    State(state): State<AppState>,
    Json(body): Json<ActiveBranchBody>,
) -> Response {
    let root = match project_root(&state, body.project.as_deref()) {
        Ok(root) => root,
        Err(r) => return r,
    };
    let branch = body
        .branch
        .as_deref()
        .map(str::trim)
        .unwrap_or("")
        .to_string();
    let branches = fgui_model::branchedit::list_branches(&root).unwrap_or_default();
    if !branch.is_empty() && !branches.contains(&branch) {
        return fail(format!("分支不存在：{branch}"));
    }
    let key = branch_key(&root);
    if let Ok(mut map) = state.active_branches.lock() {
        if branch.is_empty() {
            map.remove(&key);
        } else {
            map.insert(key, branch.clone());
        }
    }
    Json(serde_json::json!({ "branch": branch, "branches": branches })).into_response()
}

#[derive(Debug, Deserialize)]
struct BranchResourceBody {
    project: Option<String>,
    branch: String,
    package: String,
    id: String,
    #[serde(default)]
    dry_run: bool,
}

/// 把主干资源复制到分支（copy-on-write 入口）。
async fn copy_branch_resource(
    State(state): State<AppState>,
    Json(body): Json<BranchResourceBody>,
) -> Response {
    let p = match resolve_project(&state, body.project.as_deref()) {
        Ok(p) => p,
        Err(r) => return r,
    };
    match p.copy_resource_to_branch(&body.branch, &body.package, &body.id, body.dry_run) {
        Ok(r) => Json(r).into_response(),
        Err(e) => fail(e.to_string()),
    }
}

async fn project_meta(State(state): State<AppState>, Query(q): Query<BaseQuery>) -> Response {
    let p = match resolve_project(&state, q.project.as_deref()) {
        Ok(p) => p,
        Err(r) => return r,
    };
    match createproject::read_project_meta(&p.root) {
        Ok(r) => Json(r).into_response(),
        Err(e) => fail(e.to_string()),
    }
}

async fn set_project_meta(
    State(state): State<AppState>,
    Json(body): Json<ProjectMetaBody>,
) -> Response {
    let p = match resolve_project(&state, body.project.as_deref()) {
        Ok(p) => p,
        Err(r) => return r,
    };
    let ty = body.project_type.as_deref().unwrap_or("");
    match createproject::write_project_type(&p.root, ty) {
        Ok(r) => Json(r).into_response(),
        Err(e) => fail(e.to_string()),
    }
}

#[derive(Debug, Deserialize)]
struct TransitionsBody {
    project: Option<String>,
    package: String,
    component: String,
    transitions: Vec<Value>,
}

/// 动效时间轴保存：整体替换组件的 `<transition>` 节点。
async fn set_transitions(
    State(state): State<AppState>,
    Json(body): Json<TransitionsBody>,
) -> Response {
    let p = match resolve_project(&state, body.project.as_deref()) {
        Ok(p) => p,
        Err(r) => return r,
    };
    match p.save_transitions(&body.package, &body.component, &body.transitions) {
        Ok(()) => Json(serde_json::json!({ "written": true, "count": body.transitions.len() }))
            .into_response(),
        Err(e) => fail(e.to_string()),
    }
}

#[derive(Debug, Deserialize)]
struct UndoBody {
    project: Option<String>,
}

#[derive(Debug, Deserialize)]
struct CreatePackageBody {
    project: Option<String>,
    name: String,
}

#[derive(Debug, Deserialize)]
struct CreateComponentBody {
    project: Option<String>,
    package: String,
    name: String,
    #[serde(default)]
    path: Option<String>,
    #[serde(default)]
    width: Option<i32>,
    #[serde(default)]
    height: Option<i32>,
    /// Button / Label / ComboBox / ProgressBar / Slider / ScrollBar
    #[serde(default)]
    extension: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ImportBody {
    project: Option<String>,
    package: String,
    kind: String,
    /// 服务器本地源文件路径（与 data_base64 二选一）
    #[serde(default)]
    source: Option<String>,
    /// 浏览器上传：源文件内容（与 source 二选一）
    #[serde(default)]
    data_base64: Option<String>,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    path: Option<String>,
    #[serde(default)]
    exported: bool,
    #[serde(default)]
    attrs: Option<BTreeMap<String, String>>,
}

async fn create_package(
    State(state): State<AppState>,
    Json(body): Json<CreatePackageBody>,
) -> Response {
    let p = match resolve_project(&state, body.project.as_deref()) {
        Ok(p) => p,
        Err(r) => return r,
    };
    match p.create_package(&body.name) {
        Ok(report) => match serde_json::to_value(&report) {
            Ok(v) => Json(v).into_response(),
            Err(e) => fail(e.to_string()),
        },
        Err(e) => fail(e.to_string()),
    }
}

async fn create_component(
    State(state): State<AppState>,
    Json(body): Json<CreateComponentBody>,
) -> Response {
    let p = match resolve_project(&state, body.project.as_deref()) {
        Ok(p) => p,
        Err(r) => return r,
    };
    match p.create_component(
        &body.package,
        &body.name,
        body.path.as_deref().unwrap_or("/"),
        body.width.unwrap_or(100),
        body.height.unwrap_or(100),
        body.extension.as_deref(),
    ) {
        Ok(report) => match serde_json::to_value(&report) {
            Ok(v) => Json(v).into_response(),
            Err(e) => fail(e.to_string()),
        },
        Err(e) => fail(e.to_string()),
    }
}

async fn import_asset(State(state): State<AppState>, Json(body): Json<ImportBody>) -> Response {
    let p = match resolve_project(&state, body.project.as_deref()) {
        Ok(p) => p,
        Err(r) => return r,
    };
    let kind = match AssetKind::from_str(&body.kind) {
        Ok(k) => k,
        Err(e) => return fail(e.to_string()),
    };
    let mut temp: Option<PathBuf> = None;
    let source = if let Some(path) = body
        .source
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        PathBuf::from(path)
    } else if let Some(data) = body
        .data_base64
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        use base64::Engine;
        let bytes = match base64::engine::general_purpose::STANDARD.decode(data) {
            Ok(b) => b,
            Err(e) => return fail(format!("上传内容不是合法 base64：{e}")),
        };
        let name = body
            .name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("upload.bin");
        let safe = std::path::Path::new(name)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("upload.bin");
        let path = std::env::temp_dir().join(format!(
            "rea-import-{}-{}-{safe}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        if let Err(e) = std::fs::write(&path, &bytes) {
            return fail(format!("写临时上传文件失败：{e}"));
        }
        temp = Some(path.clone());
        path
    } else {
        return fail("导入需要 source 或 data_base64".into());
    };
    let req = ImportRequest {
        project: p.root.clone(),
        package: body.package,
        kind,
        source,
        path: body.path.unwrap_or_else(|| "/".into()),
        name: body.name,
        exported: body.exported,
        attrs: body.attrs.unwrap_or_default().into_iter().collect(),
    };
    let report = import_checked(&req);
    if let Some(path) = temp {
        let _ = std::fs::remove_file(path);
    }
    match report {
        Ok(report) => match serde_json::to_value(&report) {
            Ok(v) => Json(v).into_response(),
            Err(e) => fail(e.to_string()),
        },
        Err(e) => fail(e.to_string()),
    }
}

#[derive(Debug, Deserialize)]
struct SettingsQuery {
    project: Option<String>,
    name: String,
}

#[derive(Debug, Deserialize)]
struct SettingsBody {
    project: Option<String>,
    name: String,
    value: Value,
}

#[allow(clippy::result_large_err)]
fn settings_path(project: &std::path::Path, name: &str) -> Result<PathBuf, Response> {
    const ALLOWED: &[&str] = &[
        "Adaptation",
        "Common",
        "CustomProperties",
        "Publish",
        "i18n",
        "PreviewData",
        "Library",
        "Recent",
    ];
    if !ALLOWED.contains(&name) {
        return Err(fail(format!("不支持的 settings 文件：{name}")));
    }
    Ok(project.join("settings").join(format!("{name}.json")))
}

/// 读取工程 settings/*.json（白名单）。
async fn get_settings(State(state): State<AppState>, Query(q): Query<SettingsQuery>) -> Response {
    let p = match resolve_project(&state, q.project.as_deref()) {
        Ok(p) => p,
        Err(r) => return r,
    };
    let path = match settings_path(&p.root, &q.name) {
        Ok(v) => v,
        Err(r) => return r,
    };
    match tokio::fs::read_to_string(&path).await {
        Ok(text) => match serde_json::from_str::<Value>(&text) {
            Ok(value) => Json(serde_json::json!({
                "name": q.name,
                "value": value,
                "path": path.display().to_string(),
            }))
            .into_response(),
            Err(e) => fail(format!("settings JSON 解析失败：{e}")),
        },
        Err(e)
            if e.kind() == std::io::ErrorKind::NotFound
                && (q.name == "PreviewData" || q.name == "Library" || q.name == "Recent") =>
        {
            let value = if q.name == "Recent" {
                serde_json::json!([])
            } else {
                serde_json::json!({})
            };
            Json(serde_json::json!({
                "name": q.name,
                "value": value,
                "path": path.display().to_string(),
            }))
            .into_response()
        }
        Err(e) => fail(format!("读 settings 失败：{e}")),
    }
}

/// 写回工程 settings/*.json（白名单 + pretty JSON + LF）。
async fn set_settings(State(state): State<AppState>, Json(body): Json<SettingsBody>) -> Response {
    let p = match resolve_project(&state, body.project.as_deref()) {
        Ok(p) => p,
        Err(r) => return r,
    };
    let path = match settings_path(&p.root, &body.name) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let text = match serde_json::to_string_pretty(&body.value) {
        Ok(t) => {
            t + "
"
        }
        Err(e) => return fail(format!("settings 序列化失败：{e}")),
    };
    if let Some(parent) = path.parent() {
        if let Err(e) = tokio::fs::create_dir_all(parent).await {
            return fail(format!("创建 settings 目录失败：{e}"));
        }
    }
    match tokio::fs::write(&path, text.as_bytes()).await {
        Ok(()) => Json(serde_json::json!({
            "written": true,
            "name": body.name,
            "bytes": text.len(),
            "path": path.display().to_string(),
        }))
        .into_response(),
        Err(e) => fail(format!("写 settings 失败：{e}")),
    }
}

/// 撤销最近一次编辑（返回的 inverse 就是重做命令）。
async fn undo(State(state): State<AppState>, Json(body): Json<UndoBody>) -> Response {
    let p = match resolve_project(&state, body.project.as_deref()) {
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
struct PublishBody {
    project: String,
    package: String,
    /// 缺省 `<project>/ui_dist/<package>.bytes`；显式路径必须在工程目录内
    #[serde(default)]
    out: Option<String>,
    #[serde(default)]
    baseline: Option<String>,
    #[serde(default)]
    from_scratch: Option<bool>,
    #[serde(default)]
    atlas_png: Option<String>,
    #[serde(default)]
    branches: Option<Vec<String>>,
    /// merged / separate；合并/分离分支发布
    #[serde(default)]
    branch_mode: Option<String>,
    /// merged 模式的活跃分支
    #[serde(default)]
    branch: Option<String>,
    /// 显式资源 id 重映射：{"old00001":"new00001"}
    #[serde(default)]
    id_map: Option<HashMap<String, String>>,
    #[serde(default)]
    rotated_wh: Option<bool>,
}

/// 从工程 XML 发布一个包（与 MCP `fgui_publish` 同一套 fgui-publish 逻辑）。
/// 输出路径限定在工程目录内，避免 HTTP 写入口被用来写任意文件。
async fn publish(Json(body): Json<PublishBody>) -> Response {
    let project = PathBuf::from(&body.project);
    let out =
        match fgui_publish::publish::http_out_path(&project, &body.package, body.out.as_deref()) {
            Ok(p) => p,
            Err(e) => return fail(e.to_string()),
        };
    let atlas_png = match body.atlas_png.as_deref() {
        None => None,
        Some(p) => match fgui_publish::publish::http_out_path(&project, &body.package, Some(p)) {
            Ok(p) => Some(p),
            Err(e) => return fail(e.to_string()),
        },
    };
    let baseline = match body.baseline.as_deref() {
        None => None,
        Some(path) => match tokio::fs::read(path).await {
            Ok(b) => Some(b),
            Err(e) => return fail(format!("读 baseline {path} 失败：{e}")),
        },
    };
    let from_scratch = body.from_scratch.unwrap_or(baseline.is_none());
    let branch_mode = match body.branch_mode.as_deref() {
        None => None,
        Some(s) => match fgui_publish::branch::BranchMode::parse(s) {
            Some(m) => Some(m),
            None => return fail(format!("branch_mode 只支持 merged/separate：{s}")),
        },
    };
    let req = fgui_publish::publish::Request {
        project: &project,
        package: &body.package,
        baseline: baseline.as_deref(),
        from_scratch,
        out: &out,
        atlas_png: atlas_png.as_deref(),
        branches: body.branches.as_deref(),
        branch_mode,
        branch: body.branch.as_deref(),
        id_map: body.id_map.as_ref(),
        rotated_wh: body.rotated_wh.unwrap_or(false),
    };
    match fgui_publish::publish::from_xml(&req) {
        Ok(o) => Json(serde_json::json!({
            "out": out.display().to_string(),
            "package": body.package,
            "bytes": o.bytes,
            "from_scratch": o.from_scratch,
        }))
        .into_response(),
        Err(e) => fail(e.to_string()),
    }
}

#[derive(Debug, Deserialize)]
struct StructBody {
    project: Option<String>,
    ops: Vec<StructOp>,
    #[serde(default)]
    dry_run: bool,
}

/// 结构编辑（增删/复制/移动）：与 MCP 的 fgui_struct 走同一套 fgui-model 事务，
/// 校验失败会回滚；`dry_run` 只报告不落盘。
async fn struct_edit(State(state): State<AppState>, Json(body): Json<StructBody>) -> Response {
    let p = match resolve_project(&state, body.project.as_deref()) {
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

/// 关掉本实例（本地启动脚本用它给新版本腾位置；只监听 127.0.0.1）。
async fn shutdown(State(state): State<AppState>) -> Json<Value> {
    state.shutdown.notify_one();
    Json(serde_json::json!({ "ok": true, "stopping": true }))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut port: u16 = 7878;
    let mut static_dir: Option<String> = None;
    let mut bound: Option<PathBuf> = None;
    let mut token = std::env::var("REA_HTTP_TOKEN")
        .ok()
        .filter(|t| !t.trim().is_empty());
    let mut dev = false;
    let mut open_browser = false;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--port" => port = args.next().and_then(|v| v.parse().ok()).unwrap_or(7878),
            "--static" => static_dir = args.next(),
            "--project" => bound = args.next().map(PathBuf::from),
            "--token" => token = args.next().filter(|t| !t.trim().is_empty()),
            "--dev" => dev = true,
            "--open" => open_browser = true,
            other => eprintln!("unknown arg: {other}"),
        }
    }

    let bound = match bound {
        Some(path) => {
            let path = path.canonicalize()?;
            Project::open(&path)?;
            eprintln!("bound project: {}", path.display());
            Some(path)
        }
        None => None,
    };
    match &token {
        Some(_) => eprintln!("token: required for /api/*"),
        None => eprintln!("token: disabled（仅同源保护；外部客户端建议 --token）"),
    }
    if dev {
        eprintln!("dev: permissive CORS enabled");
    }

    let state = AppState {
        bound,
        token,
        dev,
        port,
        shutdown: std::sync::Arc::new(tokio::sync::Notify::new()),
        active_branches: std::sync::Arc::new(std::sync::Mutex::new(HashMap::new())),
    };
    let api = Router::new()
        .route("/api/health", get(health))
        .route("/api/shutdown", post(shutdown))
        .route("/api/info", get(info))
        .route("/api/resources", get(resources))
        .route("/api/component", get(component))
        .route("/api/validate", get(validate))
        .route("/api/asset", get(asset))
        .route("/api/movieclip", get(movieclip))
        .route("/api/movieclip/state", get(movieclip_state))
        .route("/api/movieclip/save", post(save_movieclip))
        .route("/api/font/state", get(font_state))
        .route("/api/font/save", post(save_font))
        .route("/api/set", post(set_props))
        .route("/api/struct", post(struct_edit))
        .route("/api/commands", post(apply_commands))
        .route("/api/undo", post(undo))
        .route("/api/settings", get(get_settings).post(set_settings))
        .route("/api/transitions", post(set_transitions))
        .route("/api/node", post(edit_node))
        .route("/api/controller", post(edit_controller))
        .route("/api/project", get(project_meta).post(set_project_meta))
        .route("/api/branches", get(branches).post(edit_branch))
        .route(
            "/api/branch/active",
            get(branch_active).post(set_active_branch),
        )
        .route("/api/branch/resource", post(copy_branch_resource))
        .route(
            "/api/branch/package",
            get(package_branches).post(create_package_branch),
        )
        .route("/api/create-project", post(create_project))
        .route("/api/resource/rename", post(rename_resource))
        .route("/api/resource/move", post(move_resource))
        .route("/api/resource/delete", post(delete_resource))
        .route("/api/resource/copy", post(copy_resource))
        .route("/api/resource/folder", post(create_folder))
        .route("/api/resource/folder/rename", post(rename_folder))
        .route("/api/resource/folder/duplicate", post(duplicate_folder))
        .route("/api/resource/folder/delete", post(delete_folder))
        .route("/api/resource/paste", post(paste_resources))
        .route("/api/open", post(open_external))
        .route("/api/resource/exported", post(set_resource_exported))
        .route("/api/resource/scale9", post(set_resource_scale9))
        .route("/api/resource/replace", post(replace_resource))
        .route("/api/package", get(package_meta))
        .route("/api/package/settings", post(set_package_settings))
        .route("/api/package/export", post(export_package_bundle))
        .route("/api/package/import", post(import_package_bundle))
        .route("/api/package/remove", post(remove_package))
        .route("/api/reveal", post(reveal))
        .route("/api/create-package", post(create_package))
        .route("/api/create-component", post(create_component))
        .route("/api/import", post(import_asset))
        .route("/api/publish", post(publish))
        .layer(middleware::from_fn_with_state(state.clone(), guard))
        .with_state(state.clone());

    let mut app = if dev {
        api.layer(CorsLayer::permissive())
    } else {
        api
    };
    if let Some(dir) = static_dir {
        app = app.fallback_service(ServeDir::new(dir).append_index_html_on_directories(true));
        eprintln!("static: serving viewer from given dir");
    }

    // 先真正绑定再打印地址：以前是先打印后 bind，端口被占用时会先报 “listening”，
    // 用户看到的是一个假的成功行 + 一条原始报错，等于“启动不了”。
    let (listener, addr) = match bind_with_fallback(port).await {
        Ok(v) => v,
        Err(e) => {
            // 端口被占：如果占着它的已经是一个 fgui-http，就别再起第二个，
            // 直接把可用地址告诉用户（这是“无法启动”最常见的原因）。
            if let Some(existing) = probe_existing_instance(port) {
                println!("already running on http://{existing}");
                println!("即已有一个 rea 编辑器实例在 {existing}，直接打开它；");
                println!(
                    "如果要跑当前这份新程序，先关掉那个窗口（或结束旧的 fgui-http 进程）再启动。"
                );
                if open_browser {
                    let url = format!("http://{existing}/");
                    match open_in_browser(&url) {
                        Ok(()) => println!("opened {url}"),
                        Err(e) => println!("打不开浏览器（{e}），请手动访问 {url}"),
                    }
                }
                return Ok(());
            }
            return Err(e);
        }
    };
    println!("fgui-http listening on http://{addr}");
    if addr.port() != port {
        println!("（端口 {port} 已被其它程序占用，改用 {0}）", addr.port());
    }
    if open_browser {
        let url = format!("http://{addr}/");
        match open_in_browser(&url) {
            Ok(()) => println!("opened {url}"),
            Err(e) => println!("打不开浏览器（{e}），请手动访问 {url}"),
        }
    }
    let note = state.shutdown.clone();
    axum::serve(listener, app)
        .with_graceful_shutdown(async move { note.notified().await })
        .await?;
    println!("fgui-http stopped");
    Ok(())
}

/// 用系统默认浏览器打开地址（`--open`，给双击启动的 .cmd 用：端口回退后地址才是对的）。
#[cfg(windows)]
fn open_in_browser(url: &str) -> Result<(), String> {
    std::process::Command::new("cmd")
        .arg("/c")
        .arg("start")
        .arg("")
        .arg(url)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[cfg(not(windows))]
fn open_in_browser(url: &str) -> Result<(), String> {
    std::process::Command::new("xdg-open")
        .arg(url)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// 绑定 `port`；被占用时依次尝试 `port+1…port+20`，全都不行才把错误抛出去。
async fn bind_with_fallback(
    port: u16,
) -> Result<(tokio::net::TcpListener, std::net::SocketAddr), Box<dyn std::error::Error>> {
    let mut last: Option<Box<dyn std::error::Error>> = None;
    for offset in 0u16..=20 {
        let Some(candidate) = port.checked_add(offset) else {
            break;
        };
        let addr = std::net::SocketAddr::from(([127, 0, 0, 1], candidate));
        match tokio::net::TcpListener::bind(addr).await {
            Ok(listener) => {
                let addr = listener.local_addr().unwrap_or(addr);
                return Ok((listener, addr));
            }
            Err(e) => last = Some(Box::new(e)),
        }
    }
    Err(last.unwrap_or_else(|| "没有可用端口".into()))
}

/// 端口上是否已经是一个 fgui-http：探 `/api/health` 里的 `service` 字段。
fn probe_existing_instance(port: u16) -> Option<String> {
    use std::io::{Read, Write};
    let mut stream = std::net::TcpStream::connect_timeout(
        &std::net::SocketAddr::from(([127, 0, 0, 1], port)),
        std::time::Duration::from_millis(400),
    )
    .ok()?;
    stream
        .set_read_timeout(Some(std::time::Duration::from_millis(1200)))
        .ok()?;
    let req =
        format!("GET /api/health HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n");
    stream.write_all(req.as_bytes()).ok()?;
    let mut buf = String::new();
    stream.read_to_string(&mut buf).ok()?;
    if buf.contains("\"service\"") && buf.contains("fgui-http") {
        Some(format!("127.0.0.1:{port}"))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn bind_falls_back_when_port_is_busy() {
        // 先占住一个端口，再请求它：应当自动落到后面的端口，而不是直接失败。
        let busy = tokio::net::TcpListener::bind(("127.0.0.1", 0))
            .await
            .unwrap();
        let port = busy.local_addr().unwrap().port();
        let (_listener, addr) = bind_with_fallback(port).await.unwrap();
        assert_ne!(addr.port(), port, "端口被占用时应当换一个");
        assert!(addr.port() > port);
        // 端口上不是 fgui-http 时不能误判成“已在运行”
        assert!(probe_existing_instance(port).is_none());
    }

    #[tokio::test]
    async fn bind_uses_requested_port_when_free() {
        let probe = tokio::net::TcpListener::bind(("127.0.0.1", 0))
            .await
            .unwrap();
        let port = probe.local_addr().unwrap().port();
        drop(probe);
        // 并行跑测试时刚释放的端口也可能被别的用例抢走，所以只要求“不倒退”。
        let (_listener, addr) = bind_with_fallback(port).await.unwrap();
        assert!(addr.port() >= port, "应当从请求端口往后找");
        assert!(addr.port() <= port + 20, "最多往后 20 个端口");
    }

    #[test]
    fn component_prop_dialog_fields_exist() {
        // 组件根属性（Com 剩余字段）必须同时出现在前端常量与命令层可写集合里。
        let src = include_str!("../../../apps/viewer/src/Shell.vue");
        for key in ["mask", "hitTest", "reversedMask", "fitSize", "extentionId"] {
            assert!(src.contains(key), "Shell.vue 缺少组件属性字段 {key}");
        }
    }

    #[test]
    fn token_header_bearer_and_query() {
        let header = Request::builder()
            .header("x-rea-token", "abc")
            .body(axum::body::Body::empty())
            .unwrap();
        assert_eq!(request_token(&header).as_deref(), Some("abc"));

        let bearer = Request::builder()
            .header(header::AUTHORIZATION, "Bearer def")
            .body(axum::body::Body::empty())
            .unwrap();
        assert_eq!(request_token(&bearer).as_deref(), Some("def"));

        let query = Request::builder()
            .uri("/api/info?project=x&token=ghi")
            .body(axum::body::Body::empty())
            .unwrap();
        assert_eq!(request_token(&query).as_deref(), Some("ghi"));

        let none = Request::builder()
            .uri("/api/info")
            .body(axum::body::Body::empty())
            .unwrap();
        assert_eq!(request_token(&none), None);
    }

    #[test]
    fn origin_check_is_port_scoped() {
        assert!(origin_allowed("http://127.0.0.1:7878", 7878));
        assert!(origin_allowed("http://localhost:7878", 7878));
        assert!(origin_allowed("http://[::1]:7878", 7878));
        assert!(!origin_allowed("http://127.0.0.1:5178", 7878));
        assert!(!origin_allowed("https://evil.example", 7878));
        assert!(!origin_allowed("null", 7878));
    }

    #[test]
    fn image_editor_is_wired_to_the_scale9_endpoint() {
        // 前端“图片编辑”对话框必须真的打这个端点，不能只画个对话框。
        let api = include_str!("../../../apps/viewer/src/api.ts");
        assert!(api.contains("/api/resource/scale9"), "api.ts 缺少端点");
        let shell = include_str!("../../../apps/viewer/src/Shell.vue");
        assert!(shell.contains("openImageEditor"), "Shell 缺少入口");
        assert!(shell.contains("applyImageEditor"), "Shell 缺少保存");
        // 四个输入框 + 三种模式都要有
        for key in [
            "imageEditorDraft.x",
            "imageEditorDraft.y",
            "imageEditorDraft.w",
            "imageEditorDraft.h",
        ] {
            assert!(shell.contains(key), "缺字段 {key}");
        }
        for mode in ["'normal'", "'9grid'", "'tile'"] {
            assert!(shell.contains(mode), "缺模式 {mode}");
        }
        assert!(shell.contains("setImageEditorField"), "缺字段写入方法");
        assert!(shell.contains("imageEditorLineDown"), "缺拖线处理");
    }

    #[test]
    fn font_editor_is_wired_to_the_font_endpoints() {
        // 字体编辑对话框必须真的打这两个端点，并暴露字形表编辑所需的方法。
        let api = include_str!("../../../apps/viewer/src/api.ts");
        assert!(api.contains("font/state"), "api.ts 缺少字体状态端点");
        assert!(api.contains("/api/font/save"), "api.ts 缺少字体保存端点");
        let shell = include_str!("../../../apps/viewer/src/Shell.vue");
        assert!(shell.contains("openFontEditor"), "Shell 缺少字体编辑入口");
        assert!(shell.contains("applyFontEditor"), "Shell 缺少字体保存");
        assert!(shell.contains("FontEditDialog.xml"), "没有用官方字体对话框");
        for key in [
            "fontEditor.glyphs",
            "setFontGlyphField",
            "onFontGlyphField",
            "fontEditorPick",
            "fontEditorAddGlyph",
            "fontEditorDeleteGlyph",
        ] {
            assert!(shell.contains(key), "缺字段 {key}");
        }
    }

    #[test]
    fn branch_package_is_wired_to_the_branch_endpoints() {
        let api = include_str!("../../../apps/viewer/src/api.ts");
        assert!(api.contains("branch/package"), "api.ts 缺少分支包端点");
        assert!(api.contains("createPackageBranch"), "api.ts 缺少分支包创建");
        let shell = include_str!("../../../apps/viewer/src/Shell.vue");
        assert!(shell.contains("openBranchPackage"), "Shell 缺少分支包入口");
        assert!(
            shell.contains("createBranchPackage"),
            "Shell 缺少分支包创建"
        );
        assert!(
            shell.contains("Create Branch..."),
            "包右键菜单缺少 Create Branch"
        );
        assert!(
            shell.contains("package_branch.xml"),
            "没有写 package_branch.xml"
        );
    }

    #[test]
    fn branch_switch_is_wired_to_active_and_copy_endpoints() {
        let api = include_str!("../../../apps/viewer/src/api.ts");
        assert!(api.contains("branch/active"), "api.ts 缺少活跃分支端点");
        assert!(api.contains("setActiveBranch"), "api.ts 缺少分支切换");
        assert!(
            api.contains("branch/resource"),
            "api.ts 缺少分支资源复制端点"
        );
        assert!(
            api.contains("copyResourceToBranch"),
            "api.ts 缺少 Copy to Branch"
        );
        let shell = include_str!("../../../apps/viewer/src/Shell.vue");
        assert!(shell.contains("shell-branchbar"), "Shell 缺少分支选择器");
        assert!(shell.contains("initBranch"), "Shell 没有初始化活跃分支");
        assert!(shell.contains("setActiveBranch"), "Shell 缺少分支切换");
        assert!(
            shell.contains("Copy to Branch"),
            "Library 缺少 Copy to Branch"
        );
        assert!(shell.contains("branchOwned"), "Library 行没有分支标记");
        assert!(shell.contains("shell-branchmanager"), "缺少分支管理弹窗");
    }

    #[test]
    fn grid4_parser_rejects_junk() {
        assert_eq!(parse_grid4(None).unwrap(), None);
        assert_eq!(parse_grid4(Some("  ")).unwrap(), None);
        assert_eq!(parse_grid4(Some("1,2,3,4")).unwrap(), Some([1, 2, 3, 4]));
        assert!(parse_grid4(Some("1,2,3")).is_err());
        assert!(parse_grid4(Some("1,2,3,x")).is_err());
    }
}
