pub mod article;
pub mod auth;
pub mod catalog;
pub mod common;
pub mod config;
pub mod db;
pub mod entity;
pub mod error;
pub mod media;
pub mod medicine;
pub mod navigation;
pub mod role;
pub mod seed;
pub mod state;

use crate::auth::csrf::csrf_guard;
use crate::config::AppConfig;
use crate::state::AppState;
use axum::extract::Request;
use axum::http::{header, HeaderName, HeaderValue, Method};
use axum::middleware::{from_fn, Next};
use axum::response::Response;
use axum::routing::get;
use axum::{Json, Router};
use tower_http::compression::CompressionLayer;
use tower_http::cors::{AllowOrigin, CorsLayer};
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::trace::TraceLayer;

/**
 * Function để tạo app
 */
pub fn create_app(state: AppState) -> Router {
    let cors = cors_layer(&state.config);
    let public = Router::new()
        .merge(auth::public_routes())
        .merge(catalog::routes())
        .merge(article::routes())
        .merge(navigation::routes())
        .route("/", get(health))
        .route("/health", get(health));
    let protected = Router::new()
        .merge(auth::protected_routes())
        .merge(role::routes())
        .merge(medicine::routes())
        .merge(media::routes());

    Router::new()
        .merge(public)
        .merge(protected)
        .layer(from_fn(csrf_guard))
        .layer(from_fn(security_headers))
        .layer(cors)
        .layer(CompressionLayer::new())
        .layer(TraceLayer::new_for_http())
        .layer(RequestBodyLimitLayer::new(10 * 1024 * 1024))
        .with_state(state)
}
/**
 * Function để tạo cors layer
 */
fn cors_layer(config: &AppConfig) -> CorsLayer {
    let origins: Vec<HeaderValue> = config
        .cors_origins
        .iter()
        .filter_map(|origin| origin.parse().ok())
        .collect();
    CorsLayer::new()
        .allow_origin(AllowOrigin::list(origins))
        .allow_credentials(true)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
            Method::HEAD,
        ])
        .allow_headers([
            header::CONTENT_TYPE,
            HeaderName::from_static("x-csrf-token"),
            header::AUTHORIZATION,
        ])
}

/**
 * Function để tạo security headers
 * Security headers là các headers để bảo mật cho app
 */
async fn security_headers(req: Request, next: Next) -> Response {
    let mut res = next.run(req).await;
    let headers = res.headers_mut();
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    headers.insert(
        HeaderName::from_static("referrer-policy"),
        HeaderValue::from_static("strict-origin-when-cross-origin"),
    );
    res
}

/**
 * Function để kiểm tra health của app
 */
async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "status": "ok" }))
}
