pub mod dto;
pub mod handlers;
pub mod mappers;
pub mod service;

use crate::state::AppState;
use axum::routing::get;
use axum::Router;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/catalog/categories", get(handlers::list_categories))
        .route("/catalog/categories/{slug}", get(handlers::get_category))
        .route("/catalog/products", get(handlers::list_products))
        .route("/catalog/products/{slug}", get(handlers::get_product))
}
