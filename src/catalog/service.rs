use super::mappers::{
    map_card, map_category, map_detail, CategoryRecord, ProductCard, ProductDetail,
};
use crate::entity::{category, product};
use crate::error::AppError;
use crate::state::AppState;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, QueryOrder};

pub async fn list_categories(state: &AppState) -> Result<Vec<CategoryRecord>, AppError> {
    let rows = category::Entity::find()
        .order_by_asc(category::Column::Name)
        .all(&state.db)
        .await?;
    Ok(rows.into_iter().map(map_category).collect())
}

pub async fn get_category(state: &AppState, slug: &str) -> Result<CategoryRecord, AppError> {
    let row = category::Entity::find()
        .filter(category::Column::Slug.eq(slug))
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound("Không tìm thấy danh mục".into()))?;
    Ok(map_category(row))
}

pub async fn list_products(
    state: &AppState,
    category_slug: Option<&str>,
) -> Result<Vec<ProductCard>, AppError> {
    let mut finder = product::Entity::find();
    if let Some(slug) = category_slug.filter(|s| !s.is_empty()) {
        let category = category::Entity::find()
            .filter(category::Column::Slug.eq(slug))
            .one(&state.db)
            .await?
            .ok_or_else(|| AppError::NotFound("Không tìm thấy danh mục".into()))?;
        finder = finder.filter(product::Column::CategoryId.eq(category.id));
    }

    let rows = finder
        .find_also_related(category::Entity)
        .order_by_asc(product::Column::Name)
        .all(&state.db)
        .await?;
    Ok(rows
        .into_iter()
        .filter_map(|(product, category)| category.map(|cat| map_card(&product, &cat)))
        .collect())
}

pub async fn get_product(state: &AppState, slug: &str) -> Result<ProductDetail, AppError> {
    let (product, category) = product::Entity::find()
        .filter(product::Column::Slug.eq(slug))
        .find_also_related(category::Entity)
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound("Không tìm thấy sản phẩm".into()))?;
    let category = category.ok_or_else(|| AppError::NotFound("Không tìm thấy sản phẩm".into()))?;
    Ok(map_detail(product, category))
}
