pub mod dto;
pub mod handlers;
pub mod mappers;
pub mod rules;
pub mod service;

use crate::state::AppState;
use axum::routing::get;
use axum::Router;

/**
 * Function để tạo routes cho navigation
 */
pub fn routes() -> Router<AppState> {
    Router::new().route(
        "/navigation/header",
        get(handlers::get_header).put(handlers::save_header),
    )
}
