use axum::{
    Json, Router,
    extract::DefaultBodyLimit,
    http::{Method, StatusCode, header},
    response::IntoResponse,
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use std::{path::PathBuf, process::Stdio, time::Duration};
use tokio::{process::Command, time::timeout};
use tower_http::cors::{Any, CorsLayer};

const MAX_CODE_BYTES: usize = 16 * 1024;
const MAX_OUTPUT_BYTES: usize = 32 * 1024;
const RUN_TIMEOUT: Duration = Duration::from_secs(3);

#[derive(Deserialize)]
struct RunReq {
    codigo: String,
}

#[derive(Serialize)]
struct RunOk {
    stdout: String,
    stderr: String,
    code: i32,
}

async fn health() -> impl IntoResponse {
    (StatusCode::OK, Json(serde_json::json!({"ok": true})))
}

fn truncate(s: String, max: usize) -> String {
    if s.len() <= max {
        return s;
    }
    let mut end = max;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    let mut out = s[..end].to_string();
    out.push_str("\n...[salida truncada]");
    out
}

fn find_bsk() -> PathBuf {
    if let Ok(p) = std::env::var("BSK_BIN") {
        return PathBuf::from(p);
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        let candidate = dir.join("bsk");
        if candidate.exists() {
            return candidate;
        }
    }
    PathBuf::from("bsk")
}

async fn ejecutar(Json(req): Json<RunReq>) -> impl IntoResponse {
    if req.codigo.len() > MAX_CODE_BYTES {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": format!("Código demasiado grande (máx {} bytes)", MAX_CODE_BYTES)})),
        )
            .into_response();
    }

    let tmp = std::env::temp_dir().join(format!("bsk-play-{}", uuid::Uuid::new_v4()));
    if let Err(e) = tokio::fs::create_dir_all(&tmp).await {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": format!("tmpdir: {e}")})),
        )
            .into_response();
    }
    let file = tmp.join("main.bsk");
    if let Err(e) = tokio::fs::write(&file, req.codigo.as_bytes()).await {
        let _ = tokio::fs::remove_dir_all(&tmp).await;
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": format!("write: {e}")})),
        )
            .into_response();
    }

    let bsk = find_bsk();
    // Best-effort sandbox: timeout, cleared env, temp cwd, output cap.
    // Not a hardened multi-tenant boundary. Public preview only.
    let has_prlimit = std::path::Path::new("/usr/bin/prlimit").exists()
        || std::path::Path::new("/bin/prlimit").exists();
    let mut child_cmd = if has_prlimit {
        let mut c = Command::new("prlimit");
        c.args([
            "--cpu=3",
            "--as=268435456",
            "--nofile=64",
            "--fsize=1048576",
            "--nproc=32",
            "--",
        ]);
        c.arg(&bsk);
        c.arg("run");
        c.arg(&file);
        c
    } else {
        let mut c = Command::new(&bsk);
        c.arg("run");
        c.arg(&file);
        c
    };
    child_cmd
        .current_dir(&tmp)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .env_clear()
        .env("PATH", "/usr/local/bin:/usr/bin:/bin")
        .env("HOME", "/tmp")
        .env("LANG", "C.UTF-8");

    let result = timeout(RUN_TIMEOUT, child_cmd.output()).await;
    let _ = tokio::fs::remove_dir_all(&tmp).await;

    match result {
        Err(_) => (
            StatusCode::OK,
            Json(serde_json::json!({"stdout":"","stderr":"Error: tiempo límite excedido (3s)","code":124})),
        )
            .into_response(),
        Ok(Err(e)) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": format!("No se pudo ejecutar bsk: {e}")})),
        )
            .into_response(),
        Ok(Ok(out)) => {
            let stdout = truncate(String::from_utf8_lossy(&out.stdout).into_owned(), MAX_OUTPUT_BYTES);
            let stderr = truncate(String::from_utf8_lossy(&out.stderr).into_owned(), MAX_OUTPUT_BYTES);
            let code = out.status.code().unwrap_or(-1);
            (StatusCode::OK, Json(RunOk { stdout, stderr, code })).into_response()
        }
    }
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8787);
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET, Method::POST, Method::OPTIONS])
        .allow_headers([header::CONTENT_TYPE]);

    let app = Router::new()
        .route("/health", get(health))
        .route("/ejecutar", post(ejecutar))
        .layer(DefaultBodyLimit::max(MAX_CODE_BYTES + 1024))
        .layer(cors);

    let addr = std::net::SocketAddr::from(([0, 0, 0, 0], port));
    tracing::info!("playground api listening on {addr}");
    let listener = tokio::net::TcpListener::bind(addr).await.expect("bind");
    axum::serve(listener, app).await.expect("serve");
}
