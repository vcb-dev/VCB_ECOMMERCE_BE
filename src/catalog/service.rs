use super::dto::{CreateCategoryDto, CreateProductDto, SaveProductDto, UpdateCategoryDto};
use super::rules::{check_category_image, check_product};
use super::mappers::{
    map_card, map_category, map_detail, CategoryRecord, ProductCard, ProductDetail,
};
use crate::entity::{category, product};
use crate::error::AppError;
use crate::navigation;
use crate::state::AppState;
use chrono::Utc;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DbErr, EntityTrait, QueryFilter, QueryOrder, Set, SqlErr,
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

fn product_conflict(err: DbErr) -> AppError {
    match err.sql_err() {
        Some(SqlErr::UniqueConstraintViolation(detail)) if detail.contains("sku") => {
            AppError::Conflict("Mã SKU này đã được sản phẩm khác dùng".into())
        }
        Some(SqlErr::UniqueConstraintViolation(_)) => {
            AppError::Conflict("Slug này đã được sản phẩm khác dùng".into())
        }
        _ => err.into(),
    }
}

/// Checks the input and sets every column staff can edit.
async fn fill_product(
    state: &AppState,
    row: &mut product::ActiveModel,
    dto: SaveProductDto,
) -> Result<category::Model, AppError> {
    check_product(&dto, &state.config.r2.public_base_url)?;
    let category = category::Entity::find()
        .filter(category::Column::Slug.eq(&dto.category_slug))
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::BadRequest("Danh mục đã chọn không còn tồn tại".into()))?;
    row.name = Set(dto.name.trim().into());
    row.short_description = Set(dto.short_description.trim().into());
    row.description = Set(dto.description.trim().into());
    row.price = Set(dto.price);
    row.compare_at_price = Set(dto.compare_at_price);
    row.sku = Set(dto.sku.trim().into());
    row.brand = Set(dto.brand.trim().into());
    row.availability = Set(dto.availability);
    row.category_id = Set(category.id);
    row.images = Set(serde_json::json!(dto.images));
    row.specs = Set(serde_json::json!(dto.specs));
    row.benefits = Set(serde_json::json!(dto.benefits));
    row.usage = Set(serde_json::json!(dto.usage));
    row.faqs = Set(serde_json::json!(dto.faqs));
    row.updated_at = Set(Utc::now().fixed_offset());
    Ok(category)
}

pub async fn create_product(
    state: &AppState,
    dto: CreateProductDto,
) -> Result<ProductDetail, AppError> {
    let mut row = product::ActiveModel {
        id: Set(Uuid::new_v4()),
        slug: Set(dto.slug),
        currency: Set("VND".into()),
        created_at: Set(Utc::now().fixed_offset()),
        ..Default::default()
    };
    let category = fill_product(state, &mut row, dto.product).await?;
    let row = row.insert(&state.db).await.map_err(product_conflict)?;
    Ok(map_detail(row, category))
}

async fn find_product(state: &AppState, slug: &str) -> Result<product::Model, AppError> {
    product::Entity::find()
        .filter(product::Column::Slug.eq(slug))
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound("Không tìm thấy sản phẩm".into()))
}

pub async fn update_product(
    state: &AppState,
    slug: &str,
    dto: SaveProductDto,
) -> Result<ProductDetail, AppError> {
    let mut row: product::ActiveModel = find_product(state, slug).await?.into();
    let category = fill_product(state, &mut row, dto).await?;
    let row = row.update(&state.db).await.map_err(product_conflict)?;
    Ok(map_detail(row, category))
}

pub async fn remove_product(state: &AppState, slug: &str) -> Result<(), AppError> {
    let row = find_product(state, slug).await?;
    product::Entity::delete_by_id(row.id).exec(&state.db).await?;
    Ok(())
}
