use super::SaveProductDto;
use crate::catalog::rules::check_slug;
use serde::Deserialize;
use validator::Validate;

#[derive(Debug, Deserialize, Validate)]
pub struct CreateProductDto {
    #[validate(custom(
        function = "check_slug",
        message = "Slug chỉ gồm chữ thường không dấu, số và dấu gạch ngang, tối đa 100 ký tự"
    ))]
    pub slug: String,
    #[serde(flatten)]
    pub product: SaveProductDto,
}
