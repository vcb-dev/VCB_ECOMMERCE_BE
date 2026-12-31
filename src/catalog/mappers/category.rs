/**
 * File này dùng để định nghĩa các mapper cho danh mục
 */
use crate::entity::category;
use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryRecord {
    pub slug: String,
    pub name: String,
    pub description: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_alt: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub home_position: Option<i32>,
}

pub fn map_category(row: category::Model) -> CategoryRecord {
    CategoryRecord {
        slug: row.slug,
        name: row.name,
        description: row.description,
        image_url: row.image_url,
        image_alt: row.image_alt,
        home_position: row.home_position,
    }
}
