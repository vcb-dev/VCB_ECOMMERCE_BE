use crate::entity::navigation_menu;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct HeaderNavResponse {
    pub version: i32,
    /// `{ utility, items }`, validated on write.
    #[serde(flatten)]
    pub content: serde_json::Value,
}

pub fn map_header_nav(row: navigation_menu::Model) -> HeaderNavResponse {
    HeaderNavResponse {
        version: row.version,
        content: row.content,
    }
}
