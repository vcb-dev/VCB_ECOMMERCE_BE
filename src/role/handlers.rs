use super::dto::{CreateRoleDto, UpdateRoleDto};
use super::mappers::{RoleOptionResponse, RoleResponse};
use super::service;
use crate::auth::extract::AuthUser;
use crate::auth::permissions::SETTINGS_ROLES;
use crate::common::extract::ValidatedJson;
use crate::error::AppError;
use crate::state::AppState;
use axum::extract::{Path, State};
use axum::Json;
use uuid::Uuid;

pub async fn find_options(
    State(state): State<AppState>,
    _user: AuthUser,
) -> Result<Json<Vec<RoleOptionResponse>>, AppError> {
    Ok(Json(service::find_options(&state).await?))
}

pub async fn find_all(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Vec<RoleResponse>>, AppError> {
    user.require_permission(SETTINGS_ROLES)?;
    Ok(Json(service::find_all(&state).await?))
}

pub async fn create(
    State(state): State<AppState>,
    user: AuthUser,
    ValidatedJson(dto): ValidatedJson<CreateRoleDto>,
) -> Result<Json<RoleResponse>, AppError> {
    user.require_permission(SETTINGS_ROLES)?;
    Ok(Json(service::create(&state, dto).await?))
}

pub async fn update(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    ValidatedJson(dto): ValidatedJson<UpdateRoleDto>,
) -> Result<Json<RoleResponse>, AppError> {
    user.require_permission(SETTINGS_ROLES)?;
    Ok(Json(service::update(&state, id, dto).await?))
}

pub async fn remove(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    user.require_permission(SETTINGS_ROLES)?;
    Ok(Json(service::remove(&state, id).await?))
}
