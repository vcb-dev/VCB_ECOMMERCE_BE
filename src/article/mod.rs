pub mod handlers;
pub mod mappers;
pub mod service;

use crate::state::AppState;
use axum::routing::get;
use axum::Router;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/articles", get(handlers::list_articles))
        .route("/articles/{slug}", get(handlers::get_article))
}
