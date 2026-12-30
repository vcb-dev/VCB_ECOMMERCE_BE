use serde::{Deserialize, Serialize};
use validator::Validate;

#[derive(Debug, Deserialize, Validate)]
/**
 * DTO để lưu header navigation
 */
pub struct SaveHeaderNavDto {
    /// Version the editor loaded; a stale one is rejected with 409.
    #[validate(range(min = 1, message = "Phiên bản menu không hợp lệ"))]
    pub version: i32,
    pub utility: NavUtilityBar,
    pub items: Vec<NavItem>,
}

/**
 * Content của header navigation
 */
#[derive(Debug, Serialize, Deserialize)]
pub struct HeaderNavContent {
    pub utility: NavUtilityBar,
    pub items: Vec<NavItem>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NavUtilityBar {
    pub promo: String,
    pub promo_href: String,
    pub left: Vec<NavTextLink>,
    pub right: Vec<NavTextLink>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NavTextLink {
    pub label: String,
    pub href: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NavItem {
    pub id: String,
    pub label: String,
    #[serde(flatten)]
    pub body: NavItemBody,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum NavItemBody {
    Mega { panel: NavPanel },
    Link { link: NavLeafLink },
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NavPanel {
    pub footer_links: Vec<NavTextLink>,
    pub columns: Vec<NavColumn>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum NavColumn {
    Groups {
        title: String,
        groups: Vec<NavLinkGroup>,
    },
    Links {
        title: String,
        links: Vec<NavLeafLink>,
    },
    Promos {
        promos: Vec<NavPromoTile>,
    },
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NavLinkGroup {
    pub heading: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub view_all_href: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub view_all_label: Option<String>,
    pub links: Vec<NavLeafLink>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NavLinkTarget {
    Path,
    Category,
    External,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NavLeafLink {
    pub label: String,
    pub target: NavLinkTarget,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub href: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category_slug: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NavPromoTile {
    pub title: String,
    pub href: String,
    pub image_src: String,
    pub image_alt: String,
}
