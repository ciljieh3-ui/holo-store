use std::net::SocketAddr;

use axum::{
    extract::Request,
    http::{header, HeaderValue, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::get,
    Router,
};
use tower_http::{
    compression::CompressionLayer,
    services::ServeDir,
    set_header::SetResponseHeaderLayer,
    trace::TraceLayer,
};

async fn health() -> impl IntoResponse {
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "application/json")],
        r#"{"status":"ok"}"#,
    )
}

async fn cache_control(req: Request, next: Next) -> Response {
    let path = req.uri().path().to_owned();
    let mut res = next.run(req).await;

    let value = if path == "/" || path.ends_with(".html") {
        HeaderValue::from_static("no-cache")
    } else if path.starts_with("/css/") || path.starts_with("/js/") || path.starts_with("/assets/") {
        HeaderValue::from_static("public, max-age=604800")
    } else {
        HeaderValue::from_static("public, max-age=3600")
    };

    res.headers_mut().insert(header::CACHE_CONTROL, value);
    res
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,tower_http=info".into()),
        )
        .init();

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(3000);
    let web_dir = std::env::var("WEB_DIR").unwrap_or_else(|_| "web".to_string());

    let static_files = ServeDir::new(&web_dir).append_index_html_on_directories(true);

    let app = Router::new()
        .route("/api/health", get(health))
        .fallback_service(static_files)
        .layer(middleware::from_fn(cache_control))
        .layer(CompressionLayer::new())
        .layer(SetResponseHeaderLayer::overriding(
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::REFERRER_POLICY,
            HeaderValue::from_static("strict-origin-when-cross-origin"),
        ))
        .layer(TraceLayer::new_for_http());

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .unwrap_or_else(|e| panic!("gagal bind {addr}: {e}"));

    tracing::info!("server jalan di http://{addr} (folder: {web_dir})");
    axum::serve(listener, app).await.expect("server error");
}
