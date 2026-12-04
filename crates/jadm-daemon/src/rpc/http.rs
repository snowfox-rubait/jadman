use crate::queue::manager::{AddDownloadParams, QueueManager};
use axum::extract::FromRequest;
use axum::{
    Json, Router,
    extract::Multipart,
    extract::State,
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::IntoResponse,
    routing::{get, post},
};
use jadm_common::types::DownloadStatus;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use uuid::Uuid;

#[derive(Clone)]
pub struct HttpRpcServer {
    queue_manager: Arc<QueueManager>,
    token: String,
    session_id: String,
}

fn constant_time_eq(left: &str, right: &str) -> bool {
    let left = left.as_bytes();
    let right = right.as_bytes();
    if left.len() != right.len() {
        return false;
    }
    let mut diff = 0u8;
    for (a, b) in left.iter().zip(right.iter()) {
        diff |= a ^ b;
    }
    diff == 0
}

fn host_origin_allowed(headers: &HeaderMap) -> bool {
    let host_allowed = headers
        .get(header::HOST)
        .and_then(|value| value.to_str().ok())
        .map(|host| matches!(host, "127.0.0.1:6246" | "localhost:6246" | "[::1]:6246"))
        .unwrap_or(false);
    if !host_allowed {
        return false;
    }
    match headers
        .get(header::ORIGIN)
        .and_then(|value| value.to_str().ok())
    {
        Some(origin) => matches!(origin, "http://127.0.0.1:6246" | "http://localhost:6246"),
        None => true,
    }
}

fn is_authorized(headers: &HeaderMap, state: &HttpRpcServer) -> bool {
    if !host_origin_allowed(headers) {
        return false;
    }
    if let Some(auth) = headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        && let Some(token) = auth.strip_prefix("Bearer ")
    {
        return constant_time_eq(token, &state.token);
    }
    if let Some(cookie) = headers
        .get(header::COOKIE)
        .and_then(|value| value.to_str().ok())
    {
        for pair in cookie.split(';') {
            if let Some(session) = pair.trim().strip_prefix("SID=") {
                return constant_time_eq(session, &state.session_id);
            }
        }
    }
    false
}

fn password_matches(body: &[u8], token: &str) -> bool {
    for (key, value) in url::form_urlencoded::parse(body) {
        if key == "password" {
            return constant_time_eq(&value, token);
        }
    }
    false
}

pub async fn run_http_server(
    queue_manager: Arc<QueueManager>,
    _config: Arc<crate::config::Config>,
    token: String,
) -> anyhow::Result<()> {
    let state = HttpRpcServer {
        queue_manager,
        token,
        session_id: Uuid::new_v4().to_string().replace("-", ""),
    };

    let app = Router::new()
        .route("/api/v2/auth/login", post(login_handler))
        .route("/api/v2/app/webapiVersion", get(webapi_version_handler))
        .route("/api/v2/torrents/info", get(torrents_info_handler))
        .route("/api/v2/torrents/add", post(torrents_add_handler))
        .route("/api/v2/torrents/delete", post(torrents_delete_handler))
        .route("/stream/:id", get(stream_media_handler))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:6246").await?;
    println!("Mock qBittorrent HTTP server listening on http://127.0.0.1:6246...");
    axum::serve(listener, app).await?;
    Ok(())
}

async fn login_handler(
    State(state): State<HttpRpcServer>,
    headers: HeaderMap,
    body: axum::body::Bytes,
) -> impl IntoResponse {
    if !host_origin_allowed(&headers) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let bearer_ok = headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|auth| auth.strip_prefix("Bearer "))
        .map(|token| constant_time_eq(token, &state.token))
        .unwrap_or(false);
    if !bearer_ok && !password_matches(&body, &state.token) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let cookie = format!(
        "SID={}; Path=/; HttpOnly; SameSite=Strict",
        state.session_id
    );
    let mut response_headers = HeaderMap::new();
    if let Ok(value) = HeaderValue::from_str(&cookie) {
        response_headers.insert(header::SET_COOKIE, value);
    }
    (StatusCode::OK, response_headers, "Ok.").into_response()
}

async fn webapi_version_handler(
    State(state): State<HttpRpcServer>,
    headers: HeaderMap,
) -> impl IntoResponse {
    if !is_authorized(&headers, &state) {
        return StatusCode::FORBIDDEN.into_response();
    }
    "2.0".into_response()
}

#[derive(Serialize)]
struct QbittorrentInfo {
    hash: String,
    name: String,
    size: i64,
    progress: f64,
    dlspeed: i64,
    state: String,
    save_path: String,
    category: String,
}

async fn torrents_info_handler(
    State(state): State<HttpRpcServer>,
    headers: HeaderMap,
) -> impl IntoResponse {
    if !is_authorized(&headers, &state) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let downloads = state.queue_manager.get_queue();
    let mut list = Vec::new();
    for dl in downloads {
        let hash = format!("00000000{}", dl.download.id.simple());
        let size = dl.download.size.unwrap_or(0) as i64;
        let progress = dl.percent as f64 / 100.0;

        let state_str = match dl.download.status {
            DownloadStatus::Downloading => "downloading",
            DownloadStatus::Paused => "paused",
            DownloadStatus::Queued => "stalledDL",
            DownloadStatus::Done => "completed",
            DownloadStatus::Failed => "error",
            DownloadStatus::Cancelled => "paused",
            DownloadStatus::Scheduled => "paused",
        }
        .to_string();

        list.push(QbittorrentInfo {
            hash,
            name: dl
                .download
                .filename
                .clone()
                .unwrap_or_else(|| "Unknown".to_string()),
            size,
            progress,
            dlspeed: dl.rate_bytes as i64,
            state: state_str,
            save_path: dl.download.folder.clone(),
            category: dl.download.category.clone().unwrap_or_default(),
        });
    }
    Json(list).into_response()
}

#[derive(Deserialize)]
#[allow(dead_code)]
struct TorrentsAddForm {
    urls: Option<String>,
    savepath: Option<String>,
    category: Option<String>,
}

async fn torrents_add_handler(
    State(state): State<HttpRpcServer>,
    headers: HeaderMap,
    body: axum::body::Body,
) -> impl IntoResponse {
    if !is_authorized(&headers, &state) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let content_type = headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    let default_folder =
        std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string()) + "/Downloads";
    let mut savepath = default_folder;
    let mut category = None;
    let mut urls = Vec::new();

    if content_type.contains("multipart/form-data") {
        let req = axum::http::Request::builder()
            .header(header::CONTENT_TYPE, content_type)
            .body(body)
            .unwrap();
        if let Ok(mut multipart) = Multipart::from_request(req, &state).await {
            while let Ok(Some(field)) = multipart.next_field().await {
                let name = field.name().unwrap_or("").to_string();
                if name == "savepath" {
                    if let Ok(val) = field.text().await {
                        savepath = val;
                    }
                } else if name == "category" {
                    if let Ok(val) = field.text().await {
                        category = Some(val);
                    }
                } else if name == "urls" {
                    if let Ok(val) = field.text().await {
                        urls.extend(val.lines().map(|s| s.trim().to_string()));
                    }
                } else if name == "torrents"
                    && let Ok(bytes) = field.bytes().await
                    && !bytes.is_empty()
                {
                    let temp_dir = std::env::temp_dir();
                    let torrent_path = temp_dir.join(format!("jadman_{}.torrent", Uuid::new_v4()));
                    if std::fs::write(&torrent_path, &bytes).is_ok() {
                        urls.push(torrent_path.to_string_lossy().to_string());
                    }
                }
            }
        }
    } else {
        use http_body_util::BodyExt;
        if let Ok(bytes) = body.collect().await.map(|c| c.to_bytes()) {
            for (k, v) in url::form_urlencoded::parse(&bytes) {
                if k == "urls" {
                    urls.extend(v.lines().map(|s| s.trim().to_string()));
                } else if k == "savepath" {
                    savepath = v.into_owned();
                } else if k == "category" {
                    category = Some(v.into_owned());
                }
            }
        }
    }

    for url in urls {
        if url.is_empty() {
            continue;
        }
        let params = AddDownloadParams {
            url,
            folder: savepath.clone(),
            category: category.clone(),
            format: None,
            mime_type: None,
            cookies: None,
            write_subs: false,
            embed_thumbnail: false,
            embed_chapters: false,
            netscape_cookies: None,
            user_agent: None,
            ghost_mode: false,
            engine: Some("aria2".to_string()),
            live_support: false,
            live_from_start: false,
            compress_video: false,
            download_playlist: false,
            referer: None,
            write_description: false,
            schedule_at: None,
        };
        let _ = state.queue_manager.add_download(params).await;
    }

    StatusCode::OK.into_response()
}

async fn torrents_delete_handler(
    State(state): State<HttpRpcServer>,
    headers: HeaderMap,
    body: axum::body::Bytes,
) -> impl IntoResponse {
    if !is_authorized(&headers, &state) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let mut hashes_str = String::new();
    let mut delete_files = false;

    for (k, v) in url::form_urlencoded::parse(&body) {
        if k == "hashes" {
            hashes_str = v.into_owned();
        } else if k == "deleteFiles" {
            delete_files = v == "true";
        }
    }

    let hashes: Vec<&str> = hashes_str.split(',').collect();
    let downloads = state.queue_manager.get_queue();

    for hash in hashes {
        let hash = hash.trim().to_lowercase();
        if hash.is_empty() {
            continue;
        }

        for dl in &downloads {
            let dl_hash = format!("00000000{}", dl.download.id.simple());
            if dl_hash.to_lowercase() == hash {
                println!(
                    "[JADMan HTTP] Deleting download '{}' (hash: {})",
                    dl.download.id, hash
                );
                let _ = state
                    .queue_manager
                    .delete_download(dl.download.id, delete_files)
                    .await;
                break;
            }
        }
    }

    StatusCode::OK.into_response()
}

async fn stream_media_handler(
    State(state): State<HttpRpcServer>,
    axum::extract::Path(id_str): axum::extract::Path<String>,
    req: axum::http::Request<axum::body::Body>,
) -> impl IntoResponse {
    // The unguessable download UUID is the stream capability for media
    // players that cannot send session cookies; the Host/Origin guard still applies.
    if !host_origin_allowed(req.headers()) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let id = match Uuid::parse_str(&id_str) {
        Ok(u) => u,
        Err(_) => return StatusCode::BAD_REQUEST.into_response(),
    };

    let downloads = state.queue_manager.get_queue();
    let dl_view = match downloads.into_iter().find(|d| d.download.id == id) {
        Some(v) => v,
        None => return StatusCode::NOT_FOUND.into_response(),
    };

    let filename = match dl_view.download.filename {
        Some(name) => name,
        None => return StatusCode::NOT_FOUND.into_response(),
    };

    let filepath =
        match crate::queue::manager::contained_file_path(&dl_view.download.folder, &filename) {
            Some(path) => path,
            None => return StatusCode::NOT_FOUND.into_response(),
        };
    if !filepath.exists() {
        return StatusCode::NOT_FOUND.into_response();
    }

    use tower::Service;
    let mut service = tower_http::services::ServeFile::new(filepath);
    match service.call(req).await {
        Ok(res) => res.into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn headers_with(host: &str, origin: Option<&str>) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert(header::HOST, HeaderValue::from_str(host).unwrap());
        if let Some(origin) = origin {
            headers.insert(header::ORIGIN, HeaderValue::from_str(origin).unwrap());
        }
        headers
    }

    #[test]
    fn host_origin_guard_rejects_foreign_host_and_origin() {
        assert!(host_origin_allowed(&headers_with("127.0.0.1:6246", None)));
        assert!(host_origin_allowed(&headers_with(
            "localhost:6246",
            Some("http://localhost:6246")
        )));
        assert!(!host_origin_allowed(&headers_with(
            "evil.example:6246",
            None
        )));
        assert!(!host_origin_allowed(&headers_with(
            "127.0.0.1:6246",
            Some("https://evil.example")
        )));
        assert!(!host_origin_allowed(&HeaderMap::new()));
    }

    #[test]
    fn password_matches_only_exact_token() {
        assert!(password_matches(
            b"username=jadm&password=test-token",
            "test-token"
        ));
        assert!(!password_matches(
            b"username=jadm&password=wrong",
            "test-token"
        ));
        assert!(!password_matches(b"username=jadm", "test-token"));
    }
}
