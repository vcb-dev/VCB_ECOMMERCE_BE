use super::dto::SaveProductDto;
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

const MAX_IMAGES: usize = 8;
const MAX_ROWS: usize = 30;

fn check_text(name: &str, value: &str, max: usize) -> Result<(), AppError> {
    if value.trim().is_empty() {
        return Err(AppError::BadRequest(format!("{name} không được để trống")));
    }
    if value.chars().count() > max {
        return Err(AppError::BadRequest(format!("{name} tối đa {max} ký tự")));
    }
    Ok(())
}

pub fn check_product(dto: &SaveProductDto, r2_base: &str) -> Result<(), AppError> {
    let bad = |message: &str| Err(AppError::BadRequest(message.into()));
    check_text("Tên sản phẩm", &dto.name, 150)?;
    check_text("Mô tả ngắn", &dto.short_description, 300)?;
    check_text("Mô tả chi tiết", &dto.description, 10_000)?;
    check_text("Mã SKU", &dto.sku, 64)?;
    check_text("Thương hiệu", &dto.brand, 120)?;
    if dto.price <= 0 {
        return bad("Giá bán phải lớn hơn 0");
    }
    if dto.compare_at_price.is_some_and(|old| old <= dto.price) {
        return bad("Giá cũ phải cao hơn giá bán");
    }
    if dto.images.is_empty() || dto.images.len() > MAX_IMAGES {
        return bad("Sản phẩm phải có từ 1 đến 8 ảnh");
    }
    for image in &dto.images {
        check_text("Mô tả ảnh", &image.alt, 120)?;
        if !is_storefront_image(&image.url, r2_base) {
            return bad("Ảnh không hợp lệ. Hãy tải ảnh lên từ trang quản trị");
        }
    }
    let rows = [
        dto.specs.len(),
        dto.benefits.len(),
        dto.usage.len(),
        dto.faqs.len(),
    ];
    if rows.into_iter().any(|len| len > MAX_ROWS) {
        return bad("Thông số, điểm nổi bật, cách dùng và câu hỏi: mỗi phần tối đa 30 dòng");
    }
    for spec in &dto.specs {
        check_text("Tên thông số", &spec.label, 120)?;
        check_text("Giá trị thông số", &spec.value, 500)?;
    }
    for line in &dto.benefits {
        check_text("Điểm nổi bật", line, 500)?;
    }
    for line in &dto.usage {
        check_text("Cách dùng", line, 500)?;
    }
    for faq in &dto.faqs {
        check_text("Câu hỏi", &faq.question, 300)?;
        check_text("Câu trả lời", &faq.answer, 2_000)?;
    }
    Ok(())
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
    fn product_rules() {
        let valid = serde_json::json!({
            "name": "Nhẫn bạc", "shortDescription": "Bạc 925", "description": "Nhẫn bạc 925",
            "price": 500_000, "compareAtPrice": 600_000, "sku": "N-01", "brand": "VCBECOM",
            "availability": "InStock", "categorySlug": "nhan",
            "images": [{"url": "https://cdn.example.com/products/a.jpg", "alt": "Nhẫn bạc"}],
            "specs": [{"label": "Chất liệu", "value": "Bạc 925"}],
            "benefits": ["Bền màu"], "usage": [], "faqs": [{"question": "a", "answer": "b"}]
        });
        let check = |key: &str, value: serde_json::Value| {
            let mut json = valid.clone();
            json[key] = value;
            let dto: SaveProductDto = serde_json::from_value(json).unwrap();
            check_product(&dto, "https://cdn.example.com").is_ok()
        };
        let image = &valid["images"][0];
        assert!(check("name", "Nhẫn".into()));
        assert!(check("compareAtPrice", serde_json::Value::Null));
        for (key, value) in [
            ("name", serde_json::json!(" ")),
            ("sku", serde_json::json!("")),
            ("price", serde_json::json!(0)),
            ("compareAtPrice", serde_json::json!(500_000)),
            ("images", serde_json::json!([])),
            ("images", serde_json::json!(vec![image; 9])),
            ("images", serde_json::json!([{"url": image["url"], "alt": ""}])),
            ("images", serde_json::json!([{"url": "https://evil.com/a.jpg", "alt": "a"}])),
            ("specs", serde_json::json!([{"label": "Đá", "value": ""}])),
            ("benefits", serde_json::json!([""])),
            ("usage", serde_json::json!(vec!["a"; 31])),
            ("faqs", serde_json::json!([{"question": "", "answer": "b"}])),
        ] {
            assert!(!check(key, value.clone()), "{key} = {value}");
        }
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
