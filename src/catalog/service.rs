use super::dto::{CreateCategoryDto, UpdateCategoryDto};
use super::rules::check_category_image;
use super::mappers::{
    map_card, map_category, map_detail, CategoryRecord, ProductCard, ProductDetail,
};
use crate::entity::{category, product};
use crate::error::AppError;
use crate::navigation;
use crate::state::AppState;
use chrono::Utc;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, QueryOrder, Set, SqlErr,
};
use uuid::Uuid;

/**
 * Function để lấy danh sách danh mục
 */
pub async fn list_categories(state: &AppState) -> Result<Vec<CategoryRecord>, AppError> {
    let rows = category::Entity::find()
        .order_by_asc(category::Column::Name)
        .all(&state.db)
        .await?;
    Ok(rows.into_iter().map(map_category).collect())
}

/**
 * Function để tìm kiếm danh mục theo slug
 */
async fn find_category(state: &AppState, slug: &str) -> Result<category::Model, AppError> {
    category::Entity::find()
        .filter(category::Column::Slug.eq(slug))
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound("Không tìm thấy danh mục".into()))
}
/**
 * Function để lấy chi tiết danh mục theo slug
 */
pub async fn get_category(state: &AppState, slug: &str) -> Result<CategoryRecord, AppError> {
    Ok(map_category(find_category(state, slug).await?))
}

/**
 * Function để tạo danh mục mới
 */
pub async fn create_category(
    state: &AppState,
    dto: CreateCategoryDto,
) -> Result<CategoryRecord, AppError> {
    check_category_image(
        dto.image_url.as_deref(),
        dto.image_alt.as_deref(),
        dto.home_position,
        &state.config.r2.public_base_url,
    )?;
    let now = Utc::now().fixed_offset();
    let row = category::ActiveModel {
        id: Set(Uuid::new_v4()),
        slug: Set(dto.slug),
        name: Set(dto.name.trim().into()),
        description: Set(dto.description.trim().into()),
        image_url: Set(dto.image_url),
        image_alt: Set(dto.image_alt.map(|alt| alt.trim().into())),
        home_position: Set(dto.home_position),
        created_at: Set(now),
        updated_at: Set(now),
    }
    .insert(&state.db)
    .await
    .map_err(|err| match err.sql_err() {
        Some(SqlErr::UniqueConstraintViolation(_)) => {
            AppError::Conflict("Slug này đã được danh mục khác dùng".into())
        }
        _ => err.into(),
    })?;
    Ok(map_category(row))
}
/**
 * Function để cập nhật danh mục
 */
pub async fn update_category(
    state: &AppState,
    slug: &str,
    dto: UpdateCategoryDto,
) -> Result<CategoryRecord, AppError> {
    check_category_image(
        dto.image_url.as_deref(),
        dto.image_alt.as_deref(),
        dto.home_position,
        &state.config.r2.public_base_url,
    )?;
    let mut row: category::ActiveModel = find_category(state, slug).await?.into();
    row.name = Set(dto.name.trim().into());
    row.description = Set(dto.description.trim().into());
    row.image_url = Set(dto.image_url);
    row.image_alt = Set(dto.image_alt.map(|alt| alt.trim().into()));
    row.home_position = Set(dto.home_position);
    row.updated_at = Set(Utc::now().fixed_offset());
    Ok(map_category(row.update(&state.db).await?))
}
/**
 * Function để xóa danh mục
 */
pub async fn remove_category(state: &AppState, slug: &str) -> Result<(), AppError> {
    let row = find_category(state, slug).await?;
    // The menu stores slugs in JSON, so no foreign key protects these links.
    if navigation::service::header_links_to_category(state, slug).await? {
        return Err(AppError::Conflict(
            "Menu đang có link tới danh mục này. Gỡ link trong Quản lý menu rồi xóa lại.".into(),
        ));
    }
    category::Entity::delete_by_id(row.id)
        .exec(&state.db)
        .await
        .map_err(|err| match err.sql_err() {
            Some(SqlErr::ForeignKeyConstraintViolation(_)) => {
                AppError::Conflict("Danh mục đang có sản phẩm nên không xóa được".into())
            }
            _ => err.into(),
        })?;
    Ok(())
}

/**
 * Function để lấy danh sách sản phẩm
 */
pub async fn list_products(
    state: &AppState,
    category_slug: Option<&str>,
) -> Result<Vec<ProductCard>, AppError> {
    let mut finder = product::Entity::find();
    if let Some(slug) = category_slug.filter(|s| !s.is_empty()) {
        let category = find_category(state, slug).await?;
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
