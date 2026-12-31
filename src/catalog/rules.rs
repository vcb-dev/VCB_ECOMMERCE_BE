use crate::error::AppError;
use crate::media::rules::is_storefront_image;
use validator::ValidationError;

const MAX_SLUG_LEN: usize = 100;
/// File này dùng để kiểm tra các quy tắc cho danh mục sản phẩm

/**
 * Function để kiểm tra xem slug có hợp lệ không
 * - slug là một chuỗi con trong URL
 * - slug chỉ chứa các ký tự thường và số
 * - slug không được quá 100 ký tự
 */
/// Public URL segment: lowercase ASCII words joined by single hyphens.
pub fn check_slug(slug: &str) -> Result<(), ValidationError> {
    let valid = slug.len() <= MAX_SLUG_LEN
        && slug.split('-').all(|word| {
            !word.is_empty()
                && word
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        });
    if valid {
        Ok(())
    } else {
        Err(ValidationError::new("slug"))
    }
}

pub fn check_not_blank(value: &str) -> Result<(), ValidationError> {
    if value.trim().is_empty() {
        Err(ValidationError::new("blank"))
    } else {
        Ok(())
    }
}

/// An image needs alt text, and a home page tile needs an image.
pub fn check_category_image(
    image_url: Option<&str>,
    image_alt: Option<&str>,
    home_position: Option<i32>,
    r2_base: &str,
) -> Result<(), AppError> {
    let message = match image_url {
        Some(url) if !is_storefront_image(url, r2_base) => {
            "Ảnh không hợp lệ. Hãy tải ảnh lên từ trang quản trị"
        }
        Some(_) if image_alt.unwrap_or("").trim().is_empty() => "Vui lòng nhập mô tả ảnh",
        None if home_position.is_some() => "Danh mục hiện trên trang chủ phải có ảnh",
        _ => return Ok(()),
    };
    Err(AppError::BadRequest(message.into()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::dto::CreateCategoryDto;
    use validator::Validate;

    #[test]
    fn slug_is_a_clean_url_segment() {
        for slug in ["nhan", "nhan-vang-18k", "2026"] {
            assert!(check_slug(slug).is_ok(), "{slug}");
        }
        let long = "a".repeat(101);
        for slug in ["", "Nhan", "nhẫn", "a b", "-a", "a-", "a--b", "a/b", "a_b", &long] {
            assert!(check_slug(slug).is_err(), "{slug}");
        }
    }

    #[test]
    fn home_tile_needs_image_and_alt() {
        let r2 = "https://cdn.example.com";
        let url = Some("https://cdn.example.com/misc/a.jpg");
        let check = |url, alt, pos| check_category_image(url, alt, pos, r2).is_ok();
        assert!(check(None, None, None));
        assert!(check(url, Some("Nhẫn vàng"), Some(1)));
        assert!(check(url, Some("Nhẫn vàng"), None));
        assert!(!check(None, None, Some(1)));
        assert!(!check(url, Some(" "), None));
        assert!(!check(Some("https://evil.com/a.jpg"), Some("a"), None));
    }

    #[test]
    fn create_requires_text() {
        let dto = |name: &str, description: &str| CreateCategoryDto {
            slug: "nhan".into(),
            name: name.into(),
            description: description.into(),
            image_url: None,
            image_alt: None,
            home_position: None,
        };
        assert!(dto("Nhẫn", "Nhẫn vàng").validate().is_ok());
        assert!(dto("  ", "Nhẫn vàng").validate().is_err());
        assert!(dto("Nhẫn", "\n").validate().is_err());
        assert!(dto(&"ẫ".repeat(120), "a").validate().is_ok());
        assert!(dto(&"ẫ".repeat(121), "a").validate().is_err());
    }
}
