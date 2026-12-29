pub mod cookie;
pub mod csrf;
pub mod dto;
pub mod extract;
pub mod handlers;
pub mod jwt;
pub mod mappers;
pub mod permissions;
pub mod service;

use crate::state::AppState;
use axum::routing::{get, post};
use axum::Router;

pub fn public_routes() -> Router<AppState> {
    Router::new()
        .route("/auth/login", post(handlers::login))
        .route("/auth/refresh", post(handlers::refresh))
        .route("/auth/logout", post(handlers::logout))
}

pub fn protected_routes() -> Router<AppState> {
    Router::new().route("/auth/me", get(handlers::me))
}
