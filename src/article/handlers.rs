use super::mappers::{ArticleCard, ArticleRecord};
use super::service;
use crate::error::AppError;
use crate::state::AppState;
use axum::extract::{Path, State};
use axum::Json;

pub async fn list_articles(
    State(state): State<AppState>,
) -> Result<Json<Vec<ArticleCard>>, AppError> {
    Ok(Json(service::list_articles(&state).await?))
}

pub async fn get_article(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Result<Json<ArticleRecord>, AppError> {
    Ok(Json(service::get_article(&state, &slug).await?))
}
