use super::dto::{HeaderNavContent, SaveHeaderNavDto};
use super::mappers::{map_header_nav, HeaderNavResponse};
use super::rules;
use crate::entity::{category, navigation_menu};
use crate::error::AppError;
use crate::state::AppState;
use chrono::Utc;
use sea_orm::sea_query::Expr;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};

pub const HEADER_KEY: &str = "header";
pub const HEADER_SEED: &str = include_str!("header_seed.json");
/**
 * Function để lấy header navigation
 */
pub async fn get_header(state: &AppState) -> Result<HeaderNavResponse, AppError> {
    navigation_menu::Entity::find()
        .filter(navigation_menu::Column::Key.eq(HEADER_KEY))
        .one(&state.db)
        .await?
        .map(map_header_nav)
        .ok_or_else(|| AppError::NotFound("Không tìm thấy menu".into()))
}

/**
 * Function để kiểm tra xem các danh mục có tồn tại không
 */
async fn ensure_categories_exist(
    state: &AppState,
    content: &HeaderNavContent,
) -> Result<(), AppError> {
    let slugs = rules::category_slugs(content);
    if slugs.is_empty() {
        return Ok(());
    }
    let found = category::Entity::find()
        .filter(category::Column::Slug.is_in(slugs.iter().copied()))
        .all(&state.db)
        .await?;
    match slugs
        .into_iter()
        .find(|slug| !found.iter().any(|row| row.slug == *slug))
    {
        Some(slug) => Err(AppError::BadRequest(format!(
            "Danh mục \"{slug}\" không tồn tại"
        ))),
        None => Ok(()),
    }
}

/**
 * Function để lưu header navigation
 */
pub async fn save_header(
    state: &AppState,
    dto: SaveHeaderNavDto,
) -> Result<HeaderNavResponse, AppError> {
    let content = HeaderNavContent {
        utility: dto.utility,
        items: dto.items,
    };
    rules::validate_header(&content, &state.config.r2.public_base_url)?;
    ensure_categories_exist(state, &content).await?;
    let json = serde_json::to_value(&content).map_err(anyhow::Error::from)?;

    // Kiểm tra version và lưu header navigation
    let updated = navigation_menu::Entity::update_many()
        .col_expr(navigation_menu::Column::Content, Expr::value(json))
        .col_expr(
            navigation_menu::Column::Version,
            Expr::col(navigation_menu::Column::Version).add(1),
        )
        .col_expr(
            navigation_menu::Column::UpdatedAt,
            Expr::value(Utc::now().fixed_offset()),
        )
        .filter(navigation_menu::Column::Key.eq(HEADER_KEY))
        .filter(navigation_menu::Column::Version.eq(dto.version))
        .exec_with_returning(&state.db)
        .await?;
    updated
        .into_iter()
        .next()
        .map(map_header_nav)
        .ok_or_else(|| {
            AppError::Conflict(
                "Menu đã được người khác cập nhật. Tải bản mới nhất rồi sửa lại.".into(),
            )
        })
}
/**
 * Function để kiểm tra xem menu có link tới danh mục không
 */
pub async fn header_links_to_category(state: &AppState, slug: &str) -> Result<bool, AppError> {
    let Some(menu) = navigation_menu::Entity::find()
        .filter(navigation_menu::Column::Key.eq(HEADER_KEY))
        .one(&state.db)
        .await?
    else {
        return Ok(false);
    };
    let content: HeaderNavContent =
        serde_json::from_value(menu.content).map_err(anyhow::Error::from)?;
    Ok(rules::category_slugs(&content).contains(slug))
}
