#[cfg(not(target_arch = "wasm32"))]
mod native {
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
        out.push_str("\n... (truncado)\n");
        out
    }

    async fn run(Json(req): Json<RunReq>) -> impl IntoResponse {
        if req.codigo.len() > MAX_CODE_BYTES {
            return (
                StatusCode::PAYLOAD_TOO_LARGE,
                Json(serde_json::json!({"error":"código demasiado grande (máx 16KB)"})),
            )
                .into_response();
        }
        let mut tmp = std::env::temp_dir();
        let name = format!(
            "bsk_play_{}_{}.bsk",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis()
        );
        tmp.push(name);
        if std::fs::write(&tmp, req.codigo.as_bytes()).is_err() {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({"error":"no se pudo escribir archivo temporal"})),
            )
                .into_response();
        }
        let bin: PathBuf = std::env::var_os("BASILISCO_BIN")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("basilisco"));
        let mut cmd = Command::new(bin);
        cmd.arg("ejecutar")
            .arg(&tmp)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        let out = match timeout(RUN_TIMEOUT, cmd.output()).await {
            Ok(Ok(o)) => o,
            Ok(Err(_)) => {
                let _ = std::fs::remove_file(&tmp);
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(serde_json::json!({"error":"no se pudo ejecutar basilisco"})),
                )
                    .into_response();
            }
            Err(_) => {
                let _ = std::fs::remove_file(&tmp);
                return (
                    StatusCode::GATEWAY_TIMEOUT,
                    Json(serde_json::json!({"error":"timeout (3s)"})),
                )
                    .into_response();
            }
        };
        let _ = std::fs::remove_file(&tmp);
        let stdout = truncate(
            String::from_utf8_lossy(&out.stdout).to_string(),
            MAX_OUTPUT_BYTES,
        );
        let stderr = truncate(
            String::from_utf8_lossy(&out.stderr).to_string(),
            MAX_OUTPUT_BYTES,
        );
        let code = out.status.code().unwrap_or(-1);
        (
            StatusCode::OK,
            Json(serde_json::json!(RunOk {
                stdout,
                stderr,
                code
            })),
        )
            .into_response()
    }

    pub async fn main() {
        let port: u16 = std::env::var("PORT")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(8787);
        let cors = CorsLayer::new()
            .allow_origin(Any)
            .allow_methods([Method::GET, Method::POST])
            .allow_headers([header::CONTENT_TYPE]);
        let mut app = Router::new()
            .route("/health", get(health))
            .route("/run", post(run))
            .layer(DefaultBodyLimit::max(MAX_CODE_BYTES + 1024))
            .layer(cors);
        if let Ok(web_dir) = std::env::var("PLAYGROUND_WEB_DIR") {
            let svc =
                tower_http::services::ServeDir::new(web_dir).append_index_html_on_directories(true);
            app = app.fallback_service(svc);
        }
        let addr = std::net::SocketAddr::from(([0, 0, 0, 0], port));
        let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
        axum::serve(listener, app).await.unwrap();
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[tokio::main]
async fn main() {
    native::main().await;
}

#[cfg(target_arch = "wasm32")]
fn main() {}
