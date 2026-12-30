use super::dto::SaveHeaderNavDto;
use super::mappers::HeaderNavResponse;
use super::service;
use crate::auth::extract::AuthUser;
use crate::auth::permissions::CATALOG_WRITE;
use crate::common::extract::ValidatedJson;
use crate::error::AppError;
use crate::state::AppState;
use axum::extract::State;
use axum::Json;
/**
 * Function để lấy header navigation
 */
pub async fn get_header(
    State(state): State<AppState>,
) -> Result<Json<HeaderNavResponse>, AppError> {
    Ok(Json(service::get_header(&state).await?))
}

/**
 * Function để lưu header navigation
 */
pub async fn save_header(
    State(state): State<AppState>,
    user: AuthUser,
    ValidatedJson(dto): ValidatedJson<SaveHeaderNavDto>,
) -> Result<Json<HeaderNavResponse>, AppError> {
    user.require_permission(CATALOG_WRITE)?;
    Ok(Json(service::save_header(&state, dto).await?))
}
