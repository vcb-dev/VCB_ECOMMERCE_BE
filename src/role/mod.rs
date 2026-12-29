pub mod dto;
pub mod handlers;
pub mod mappers;
pub mod rules;
pub mod service;

use crate::state::AppState;
use axum::routing::{get, patch};
use axum::Router;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/roles/options", get(handlers::find_options))
        .route("/roles", get(handlers::find_all).post(handlers::create))
        .route(
            "/roles/{id}",
            patch(handlers::update).delete(handlers::remove),
        )
}
