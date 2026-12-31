use crate::catalog::rules::{check_not_blank, check_slug};
use serde::Deserialize;
use validator::Validate;

#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
/**
 * DTO để tạo danh mục mới
 */
pub struct CreateCategoryDto {
    #[validate(custom(
        function = "check_slug",
        message = "Slug chỉ gồm chữ thường không dấu, số và dấu gạch ngang, tối đa 100 ký tự"
    ))]
    pub slug: String,
    #[validate(
        custom(function = "check_not_blank", message = "Vui lòng nhập tên danh mục"),
        length(max = 120, message = "Tên danh mục tối đa 120 ký tự")
    )]
    pub name: String,
    #[validate(
        custom(function = "check_not_blank", message = "Vui lòng nhập mô tả danh mục"),
        length(max = 1000, message = "Mô tả danh mục tối đa 1000 ký tự")
    )]
    pub description: String,
    pub image_url: Option<String>,
    #[validate(length(max = 120, message = "Mô tả ảnh tối đa 120 ký tự"))]
    pub image_alt: Option<String>,
    #[validate(range(min = 1, max = 99, message = "Vị trí trên trang chủ từ 1 đến 99"))]
    pub home_position: Option<i32>,
}
