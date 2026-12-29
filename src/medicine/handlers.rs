use super::dto::{CreateMedicineDto, ImportMedicinesDto, QueryMedicineDto, UpdateMedicineDto};
use super::mappers::{ImportMedicinesResponse, MedicineResponse};
use super::service;
use crate::auth::extract::AuthUser;
use crate::auth::permissions::{MEDICINES_READ, MEDICINES_WRITE};
use crate::common::extract::ValidatedJson;
use crate::common::pagination::PaginatedResponse;
use crate::error::AppError;
use crate::state::AppState;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use uuid::Uuid;

pub async fn find_all(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<QueryMedicineDto>,
) -> Result<Json<PaginatedResponse<MedicineResponse>>, AppError> {
    user.require_permission(MEDICINES_READ)?;
    Ok(Json(service::find_all(&state, query).await?))
}

pub async fn find_one(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<Json<MedicineResponse>, AppError> {
    user.require_permission(MEDICINES_READ)?;
    Ok(Json(service::find_one(&state, id).await?))
}

pub async fn create(
    State(state): State<AppState>,
    user: AuthUser,
    ValidatedJson(dto): ValidatedJson<CreateMedicineDto>,
) -> Result<Json<MedicineResponse>, AppError> {
    user.require_permission(MEDICINES_WRITE)?;
    Ok(Json(service::create(&state, dto).await?))
}

pub async fn update(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    ValidatedJson(dto): ValidatedJson<UpdateMedicineDto>,
) -> Result<Json<MedicineResponse>, AppError> {
    user.require_permission(MEDICINES_WRITE)?;
    Ok(Json(service::update(&state, id, dto).await?))
}

pub async fn import_many(
    State(state): State<AppState>,
    user: AuthUser,
    ValidatedJson(dto): ValidatedJson<ImportMedicinesDto>,
) -> Result<Json<ImportMedicinesResponse>, AppError> {
    user.require_permission(MEDICINES_WRITE)?;
    Ok(Json(service::import_many(&state, dto).await?))
}

pub async fn remove(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    user.require_permission(MEDICINES_WRITE)?;
    service::remove(&state, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
