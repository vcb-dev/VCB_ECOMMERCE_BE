/**
 * File này dùng để định nghĩa các routes cho catalog
 */

pub mod dto;
pub mod handlers;
pub mod mappers;
pub mod rules;
pub mod service;

use crate::state::AppState;
use axum::routing::get;
use axum::Router;
/**
 * Function để định nghĩa các routes cho catalog
 * - /catalog/categories: route để lấy danh sách danh mục
 * - /catalog/categories/{slug}: route để lấy chi tiết danh mục
 * - /catalog/products: route để lấy danh sách sản phẩm
 * - /catalog/products/{slug}: route để lấy chi tiết sản phẩm
 */
pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/catalog/categories",
            get(handlers::list_categories).post(handlers::create_category),
        )
        .route(
            "/catalog/categories/{slug}",
            get(handlers::get_category)
                .put(handlers::update_category)
                .delete(handlers::remove_category),
        )
        .route(
            "/catalog/products",
            get(handlers::list_products).post(handlers::create_product),
        )
        .route(
            "/catalog/products/{slug}",
            get(handlers::get_product)
                .put(handlers::update_product)
                .delete(handlers::remove_product),
        )
}
