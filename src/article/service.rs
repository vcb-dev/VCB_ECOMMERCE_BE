use super::mappers::{map_card, map_record, ArticleCard, ArticleRecord};
use crate::entity::article;
use crate::error::AppError;
use crate::state::AppState;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, QueryOrder};

pub async fn list_articles(state: &AppState) -> Result<Vec<ArticleCard>, AppError> {
    let rows = article::Entity::find()
        .order_by_desc(article::Column::DatePublished)
        .all(&state.db)
        .await?;
    Ok(rows.into_iter().map(map_card).collect())
}

pub async fn get_article(state: &AppState, slug: &str) -> Result<ArticleRecord, AppError> {
    let row = article::Entity::find()
        .filter(article::Column::Slug.eq(slug))
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound("Không tìm thấy bài viết".into()))?;
    Ok(map_record(row))
}
