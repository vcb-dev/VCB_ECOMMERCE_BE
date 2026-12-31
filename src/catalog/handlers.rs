use super::dto::{
    CreateCategoryDto, CreateProductDto, ProductQuery, SaveProductDto, UpdateCategoryDto,
};
use super::mappers::{CategoryRecord, ProductCard, ProductDetail};
use super::service;
use crate::auth::extract::AuthUser;
use crate::auth::permissions::CATALOG_WRITE;
use crate::common::extract::ValidatedJson;
use crate::error::AppError;
use crate::state::AppState;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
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
// Function để tạo danh mục
pub async fn create_category(
    State(state): State<AppState>,
    user: AuthUser,
    ValidatedJson(dto): ValidatedJson<CreateCategoryDto>,
) -> Result<Json<CategoryRecord>, AppError> {
    user.require_permission(CATALOG_WRITE)?;
    Ok(Json(service::create_category(&state, dto).await?))
}

// Function để cập nhật danh mục
pub async fn update_category(
    State(state): State<AppState>,
    user: AuthUser,
    Path(slug): Path<String>,
    ValidatedJson(dto): ValidatedJson<UpdateCategoryDto>,
) -> Result<Json<CategoryRecord>, AppError> {
    user.require_permission(CATALOG_WRITE)?;
    Ok(Json(service::update_category(&state, &slug, dto).await?))
}
/**
 * Function để xóa danh mục
 */
pub async fn remove_category(
    State(state): State<AppState>,
    user: AuthUser,
    Path(slug): Path<String>,
) -> Result<StatusCode, AppError> {
    user.require_permission(CATALOG_WRITE)?;
    service::remove_category(&state, &slug).await?;
    Ok(StatusCode::NO_CONTENT)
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

pub async fn create_product(
    State(state): State<AppState>,
    user: AuthUser,
    ValidatedJson(dto): ValidatedJson<CreateProductDto>,
) -> Result<Json<ProductDetail>, AppError> {
    user.require_permission(CATALOG_WRITE)?;
    Ok(Json(service::create_product(&state, dto).await?))
}

pub async fn update_product(
    State(state): State<AppState>,
    user: AuthUser,
    Path(slug): Path<String>,
    ValidatedJson(dto): ValidatedJson<SaveProductDto>,
) -> Result<Json<ProductDetail>, AppError> {
    user.require_permission(CATALOG_WRITE)?;
    Ok(Json(service::update_product(&state, &slug, dto).await?))
}

pub async fn remove_product(
    State(state): State<AppState>,
    user: AuthUser,
    Path(slug): Path<String>,
) -> Result<StatusCode, AppError> {
    user.require_permission(CATALOG_WRITE)?;
    service::remove_product(&state, &slug).await?;
    Ok(StatusCode::NO_CONTENT)
}
