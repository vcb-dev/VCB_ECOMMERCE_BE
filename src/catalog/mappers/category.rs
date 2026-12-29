use crate::entity::category;
use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryRecord {
    pub slug: String,
    pub name: String,
    pub description: String,
}

pub fn map_category(row: category::Model) -> CategoryRecord {
    CategoryRecord {
        slug: row.slug,
        name: row.name,
        description: row.description,
    }
}
