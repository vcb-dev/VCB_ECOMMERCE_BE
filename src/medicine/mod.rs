pub mod dto;
pub mod handlers;
pub mod mappers;
pub mod service;

use crate::state::AppState;
use axum::routing::{get, post};
use axum::Router;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/medicines", get(handlers::find_all).post(handlers::create))
        .route("/medicines/import", post(handlers::import_many))
        .route(
            "/medicines/{id}",
            get(handlers::find_one)
                .patch(handlers::update)
                .delete(handlers::remove),
        )
}
