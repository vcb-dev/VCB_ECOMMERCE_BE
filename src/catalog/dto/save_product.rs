use crate::catalog::mappers::{ProductFaq, ProductImage, ProductSpec};
use crate::entity::ProductAvailability;
use serde::Deserialize;
use validator::Validate;

/// Everything staff can edit; checked by `rules::check_product`.
#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct SaveProductDto {
    pub name: String,
    pub short_description: String,
    pub description: String,
    pub price: i64,
    pub compare_at_price: Option<i64>,
    pub sku: String,
    pub brand: String,
    pub availability: ProductAvailability,
    pub category_slug: String,
    pub images: Vec<ProductImage>,
    pub specs: Vec<ProductSpec>,
    pub benefits: Vec<String>,
    pub usage: Vec<String>,
    pub faqs: Vec<ProductFaq>,
}
