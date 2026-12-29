pub mod client;
pub mod dto;
pub mod handlers;
pub mod mappers;
pub mod rules;
pub mod service;

use crate::state::AppState;
use axum::routing::post;
use axum::Router;

pub fn routes() -> Router<AppState> {
    Router::new().route("/media", post(handlers::upload).delete(handlers::remove))
}
