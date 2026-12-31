use crate::error::AppError;

pub const ALLOWED_FOLDERS: &[&str] = &["products", "articles", "files", "misc"];
pub const MAX_BYTES: usize = 10 * 1024 * 1024;

/**
 * Function để lấy định dạng file từ content type
 */
pub fn extension_for(content_type: &str) -> Result<&'static str, AppError> {
    match content_type {
        "image/jpeg" | "image/jpg" => Ok(".jpg"),
        "image/png" => Ok(".png"),
        "image/webp" => Ok(".webp"),
        "image/gif" => Ok(".gif"),
        "video/mp4" => Ok(".mp4"),
        "video/webm" => Ok(".webm"),
        "application/pdf" => Ok(".pdf"),
        _ => Err(AppError::BadRequest(
            "Định dạng file không được hỗ trợ".into(),
        )),
    }
}

/**
 * Function để chuẩn hóa thư mục
 */
pub fn normalize_folder(raw: Option<&str>) -> Result<&'static str, AppError> {
    let folder = raw.unwrap_or("misc").trim();
    ALLOWED_FOLDERS
        .iter()
        .copied()
        .find(|name| *name == folder)
        .ok_or_else(|| AppError::BadRequest("Thư mục upload không hợp lệ".into()))
}

/**
 * Function để lấy URL công khai
 */
pub fn public_url(base: &str, key: &str) -> Option<String> {
    let base = base.trim().trim_end_matches('/');
    if base.is_empty() {
        None
    } else {
        Some(format!("{base}/{key}"))
    }
}

// Hosts must stay in sync with `remotePatterns` in the frontend: next/image
// throws on an unknown host and takes the whole page down.
const UNSPLASH_BASE: &str = "https://images.unsplash.com/";

/// Whether the storefront can render this image URL.
pub fn is_storefront_image(src: &str, r2_base: &str) -> bool {
    let r2_base = r2_base.trim().trim_end_matches('/');
    // The trailing slash stops `https://cdn.example.com.evil.com`.
    let allowed = src.starts_with(UNSPLASH_BASE)
        || (!r2_base.is_empty() && src.starts_with(&format!("{r2_base}/")));
    allowed && !src.contains('\\') && !src.chars().any(|c| c.is_whitespace() || c.is_control())
}

/**
 * Function để kiểm tra xem key có hợp lệ không
 */
pub fn assert_object_key(key: &str) -> Result<(), AppError> {
    if key.is_empty()
        || key.len() > 512
        || key.starts_with('/')
        || key.contains("..")
        || key.contains('\\')
        || key.contains('\0')
    {
        return Err(AppError::BadRequest("Key không hợp lệ".into()));
    }
    let folder = key.split('/').next().unwrap_or("");
    if !ALLOWED_FOLDERS.contains(&folder) {
        return Err(AppError::BadRequest("Key không hợp lệ".into()));
    }
    Ok(())
}

/**
 * Module để test các function trong file
 */
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn public_url_none_when_base_empty() {
        assert_eq!(public_url("", "products/a.jpg"), None);
        assert_eq!(public_url("   ", "products/a.jpg"), None);
        assert_eq!(
            public_url("https://cdn.example.com/", "products/a.jpg").as_deref(),
            Some("https://cdn.example.com/products/a.jpg")
        );
    }

    #[test]
    fn folder_whitelist() {
        assert_eq!(normalize_folder(Some("products")).unwrap(), "products");
        assert_eq!(normalize_folder(None).unwrap(), "misc");
        assert!(normalize_folder(Some("../etc")).is_err());
        assert!(normalize_folder(Some("products/../x")).is_err());
    }

    #[test]
    fn rejects_path_traversal_keys() {
        assert!(assert_object_key("../secret").is_err());
        assert!(assert_object_key("/products/a.jpg").is_err());
        assert!(assert_object_key("products/../a.jpg").is_err());
        assert!(assert_object_key("products/a.jpg").is_ok());
    }

    #[test]
    fn mime_whitelist() {
        assert_eq!(extension_for("image/webp").unwrap(), ".webp");
        assert!(extension_for("application/x-msdownload").is_err());
    }
}
