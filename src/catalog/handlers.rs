use super::dto::ProductQuery;
use super::mappers::{CategoryRecord, ProductCard, ProductDetail};
use super::service;
use crate::error::AppError;
use crate::state::AppState;
use axum::extract::{Path, Query, State};
use axum::Json;

pub async fn list_categories(
    State(state): State<AppState>,
) -> Result<Json<Vec<CategoryRecord>>, AppError> {
    Ok(Json(service::list_categories(&state).await?))
}

pub async fn get_category(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Result<Json<CategoryRecord>, AppError> {
    Ok(Json(service::get_category(&state, &slug).await?))
}

pub async fn list_products(
    State(state): State<AppState>,
    Query(query): Query<ProductQuery>,
) -> Result<Json<Vec<ProductCard>>, AppError> {
    Ok(Json(
        service::list_products(&state, query.category.as_deref()).await?,
    ))
}

pub async fn get_product(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Result<Json<ProductDetail>, AppError> {
    Ok(Json(service::get_product(&state, &slug).await?))
}
