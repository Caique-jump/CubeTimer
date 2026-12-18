//! 路由层：解析请求、校验参数、映射响应，并托管前端构建产物。

use crate::scramble::{self, CubeKind};
use crate::stats;
use crate::store::Store;
use axum::body::Body;
use axum::extract::{Path, Query, State};
use axum::http::{header, Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::json;
use std::collections::HashMap;
use std::sync::Arc;

pub struct AppState {
    pub store: Arc<Store>,
}

pub fn build_router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/api/scramble", get(get_scramble))
        .route("/api/solves", get(list_solves).post(create_solve).delete(clear_solves))
        .route("/api/solves/{id}", delete(delete_solve))
        .route("/api/stats", get(get_stats))
        .fallback(serve_static)
        .with_state(state)
}

fn error_response(status: StatusCode, message: impl Into<String>) -> Response {
    (status, Json(json!({ "error": message.into() }))).into_response()
}

/// 从查询串取 cube（缺省为 3x3），非法返回 400。
fn parse_cube_param(params: &HashMap<String, String>) -> Result<CubeKind, Response> {
    match params.get("cube") {
        None => Ok(CubeKind::Three),
        Some(raw) => CubeKind::parse(raw)
            .ok_or_else(|| error_response(StatusCode::BAD_REQUEST, format!("不支持的魔方类型: {raw}"))),
    }
}

fn parse_optional_cube(params: &HashMap<String, String>) -> Result<Option<String>, Response> {
    match params.get("cube") {
        None => Ok(None),
        Some(raw) => match CubeKind::parse(raw) {
            Some(kind) => Ok(Some(kind.as_str().to_string())),
            None => Err(error_response(
                StatusCode::BAD_REQUEST,
                format!("不支持的魔方类型: {raw}"),
            )),
        },
    }
}

async fn get_scramble(Query(params): Query<HashMap<String, String>>) -> Response {
    let kind = match parse_cube_param(&params) {
        Ok(k) => k,
        Err(resp) => return resp,
    };
    let scramble = match scramble::generate(kind) {
        Ok(s) => s,
        Err(e) => return error_response(StatusCode::INTERNAL_SERVER_ERROR, e),
    };
    let state_colors = match scramble::simulate(kind, &scramble) {
        Ok(s) => s,
        Err(e) => return error_response(StatusCode::INTERNAL_SERVER_ERROR, e),
    };
    Json(json!({ "scramble": scramble, "state": state_colors })).into_response()
}

async fn list_solves(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    let cube = match parse_optional_cube(&params) {
        Ok(c) => c,
        Err(resp) => return resp,
    };
    let store = state.store.clone();
    let result = tokio::task::spawn_blocking(move || {
        let mut list = store.list(cube.as_deref())?;
        list.reverse(); // 最新在前
        Ok::<_, String>(list)
    })
    .await;

    match result {
        Ok(Ok(list)) => Json(list).into_response(),
        Ok(Err(e)) => error_response(StatusCode::INTERNAL_SERVER_ERROR, e),
        Err(e) => error_response(StatusCode::INTERNAL_SERVER_ERROR, format!("读取任务失败: {e}")),
    }
}

#[derive(Deserialize)]
struct CreateSolveReq {
    cube: String,
    time_ms: u64,
    scramble: String,
}

async fn create_solve(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateSolveReq>,
) -> Response {
    let kind = match CubeKind::parse(&payload.cube) {
        Some(k) => k,
        None => {
            return error_response(
                StatusCode::BAD_REQUEST,
                format!("不支持的魔方类型: {}", payload.cube),
            )
        }
    };
    if payload.time_ms == 0 || payload.time_ms > 24 * 60 * 60 * 1000 {
        return error_response(StatusCode::BAD_REQUEST, "time_ms 超出合法范围");
    }
    if let Err(e) = scramble::validate(&payload.scramble, kind) {
        return error_response(StatusCode::BAD_REQUEST, format!("打乱公式不合法: {e}"));
    }
    let cube_str = kind.as_str().to_string();
    let store = state.store.clone();
    let result = tokio::task::spawn_blocking(move || {
        store.add(&cube_str, payload.time_ms, &payload.scramble)
    })
    .await;

    match result {
        Ok(Ok(solve)) => (StatusCode::CREATED, Json(solve)).into_response(),
        Ok(Err(e)) => error_response(StatusCode::INTERNAL_SERVER_ERROR, e),
        Err(e) => error_response(StatusCode::INTERNAL_SERVER_ERROR, format!("写入任务失败: {e}")),
    }
}

async fn delete_solve(State(state): State<Arc<AppState>>, Path(id): Path<u64>) -> Response {
    let store = state.store.clone();
    let result = tokio::task::spawn_blocking(move || store.delete(id)).await;
    match result {
        Ok(Ok(true)) => StatusCode::NO_CONTENT.into_response(),
        Ok(Ok(false)) => error_response(StatusCode::NOT_FOUND, format!("成绩 {id} 不存在")),
        Ok(Err(e)) => error_response(StatusCode::INTERNAL_SERVER_ERROR, e),
        Err(e) => error_response(StatusCode::INTERNAL_SERVER_ERROR, format!("删除任务失败: {e}")),
    }
}

async fn clear_solves(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    let cube = match parse_optional_cube(&params) {
        Ok(c) => c,
        Err(resp) => return resp,
    };
    let store = state.store.clone();
    let result = tokio::task::spawn_blocking(move || store.clear(cube.as_deref())).await;
    match result {
        Ok(Ok(deleted)) => Json(json!({ "deleted": deleted })).into_response(),
        Ok(Err(e)) => error_response(StatusCode::INTERNAL_SERVER_ERROR, e),
        Err(e) => error_response(StatusCode::INTERNAL_SERVER_ERROR, format!("清空任务失败: {e}")),
    }
}

async fn get_stats(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    let kind = match parse_cube_param(&params) {
        Ok(k) => k,
        Err(resp) => return resp,
    };
    let store = state.store.clone();
    let cube_str = kind.as_str().to_string();
    let result = tokio::task::spawn_blocking(move || {
        let solves = store.list(Some(&cube_str))?;
        Ok::<_, String>(stats::compute(&solves))
    })
    .await;

    match result {
        Ok(Ok(stats)) => Json(stats).into_response(),
        Ok(Err(e)) => error_response(StatusCode::INTERNAL_SERVER_ERROR, e),
        Err(e) => error_response(StatusCode::INTERNAL_SERVER_ERROR, format!("统计任务失败: {e}")),
    }
}

// 前端构建产物已由 build.rs 打包进 exe（见 OUT_DIR/embedded_assets.rs）。
include!(concat!(env!("OUT_DIR"), "/embedded_assets.rs"));

fn embedded_file(relative: &str) -> Option<&'static [u8]> {
    EMBEDDED_FILES
        .iter()
        .find(|(path, _)| *path == relative)
        .map(|(_, data)| *data)
}

/// 静态资源托管：直接从 exe 内嵌的前端产物返回。
async fn serve_static(method: Method, uri: Uri) -> Response {
    let path = uri.path();
    if path.starts_with("/api/") || path == "/api" {
        return error_response(StatusCode::NOT_FOUND, "接口不存在");
    }
    if method != Method::GET && method != Method::HEAD {
        return error_response(StatusCode::METHOD_NOT_ALLOWED, "不支持的请求方法");
    }

    let relative = path.trim_start_matches('/');
    let relative = if relative.is_empty() { "index.html" } else { relative };
    if relative.split('/').any(|seg| seg == ".." || seg == "." || seg.is_empty() || seg.contains('\\'))
    {
        return (StatusCode::BAD_REQUEST, "非法路径").into_response();
    }

    let Some(content) = embedded_file(relative) else {
        return (StatusCode::NOT_FOUND, "Not Found").into_response();
    };
    let mime = mime_for(relative);
    let cache = if relative == "index.html" {
        "no-cache"
    } else {
        "public, max-age=3600"
    };
    (
        [
            (header::CONTENT_TYPE, mime),
            (header::CACHE_CONTROL, cache),
        ],
        Body::from(content),
    )
        .into_response()
}

fn mime_for(path: &str) -> &'static str {
    let ext = path
        .rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "html" | "htm" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" | "map" => "application/json; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "ico" => "image/x-icon",
        "woff2" => "font/woff2",
        "woff" => "font/woff",
        "ttf" => "font/ttf",
        "txt" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}
