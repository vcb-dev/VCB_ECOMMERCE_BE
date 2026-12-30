use super::dto::{
    HeaderNavContent, NavColumn, NavItemBody, NavLeafLink, NavLinkTarget, NavPromoTile, NavTextLink,
};
use crate::error::AppError;
use std::collections::BTreeSet;

const MAX_TEXT_CHARS: usize = 120;
const MAX_ITEMS: usize = 10;
const MAX_COLUMNS: usize = 6;
const MAX_GROUPS: usize = 12;
const MAX_LINKS: usize = 20;
const MAX_PROMOS: usize = 4;
const MAX_UTILITY_LINKS: usize = 2;
// Hosts must stay in sync with `remotePatterns` in the frontend: next/image
// throws on an unknown host, and the menu is on every storefront page.
const UNSPLASH_BASE: &str = "https://images.unsplash.com/";

fn bad(message: String) -> AppError {
    AppError::BadRequest(message)
}

fn check_text(name: &str, value: &str) -> Result<(), AppError> {
    if value.trim().is_empty() {
        return Err(bad(format!("{name} không được để trống")));
    }
    if value.chars().count() > MAX_TEXT_CHARS {
        return Err(bad(format!("{name} tối đa {MAX_TEXT_CHARS} ký tự")));
    }
    Ok(())
}

/**
 * Function để kiểm tra số lượng tối đa của một giá trị
 */
fn check_max(name: &str, len: usize, max: usize) -> Result<(), AppError> {
    if len > max {
        return Err(bad(format!("{name}: tối đa {max}")));
    }
    Ok(())
}

/**
 * Function để kiểm tra xem có các ký tự không an toàn không
 */
fn has_unsafe_chars(value: &str) -> bool {
    value.contains('\\') || value.chars().any(|c| c.is_whitespace() || c.is_control())
}

/**
 * Function để kiểm tra xem có phải là đường dẫn không
 */
fn is_path(href: &str) -> bool {
    href.starts_with('/') && !href.starts_with("//") && !has_unsafe_chars(href)
}

/**
 * Function để kiểm tra xem có phải là đường dẫn ngoài không
 */
fn is_external(href: &str) -> bool {
    href.strip_prefix("https://")
        .is_some_and(|rest| !rest.is_empty() && !rest.starts_with('/'))
        && !has_unsafe_chars(href)
}


fn check_href(label: &str, href: &str) -> Result<(), AppError> {
    if is_path(href) || is_external(href) {
        Ok(())
    } else {
        Err(bad(format!(
            "Link của \"{label}\" phải bắt đầu bằng / hoặc https://"
        )))
    }
}


fn check_text_links(name: &str, links: &[NavTextLink], max: usize) -> Result<(), AppError> {
    check_max(name, links.len(), max)?;
    for link in links {
        check_text("Nhãn link", &link.label)?;
        check_href(&link.label, &link.href)?;
    }
    Ok(())
}


fn check_leaf(link: &NavLeafLink) -> Result<(), AppError> {
    let label = &link.label;
    check_text("Nhãn link", label)?;
    let href = link.href.as_deref().unwrap_or("");
    match link.target {
        NavLinkTarget::Path if !is_path(href) => {
            Err(bad(format!("Đường dẫn của \"{label}\" phải bắt đầu bằng /")))
        }
        NavLinkTarget::External if !is_external(href) => Err(bad(format!(
            "Link ngoài của \"{label}\" phải bắt đầu bằng https://"
        ))),
        NavLinkTarget::Category if link.category_slug.as_deref().unwrap_or("").is_empty() => {
            Err(bad(format!("Chọn danh mục cho \"{label}\"")))
        }
        _ => Ok(()),
    }
}


fn check_leaf_links(links: &[NavLeafLink]) -> Result<(), AppError> {
    check_max("Số link trong một danh sách", links.len(), MAX_LINKS)?;
    links.iter().try_for_each(check_leaf)
}

fn check_promo(promo: &NavPromoTile, r2_base: &str) -> Result<(), AppError> {
    check_text("Tiêu đề quảng cáo", &promo.title)?;
    check_text("Mô tả ảnh", &promo.image_alt)?;
    check_href(&promo.title, &promo.href)?;
    let r2_base = r2_base.trim().trim_end_matches('/');
    let src = &promo.image_src;
    // The trailing slash stops `https://cdn.example.com.evil.com`.
    let allowed = src.starts_with(UNSPLASH_BASE)
        || (!r2_base.is_empty() && src.starts_with(&format!("{r2_base}/")));
    if !allowed || has_unsafe_chars(src) {
        return Err(bad(format!(
            "Ảnh của \"{}\" không hợp lệ. Hãy tải ảnh lên từ trang quản trị",
            promo.title
        )));
    }
    Ok(())
}

fn check_column(column: &NavColumn, r2_base: &str) -> Result<(), AppError> {
    match column {
        NavColumn::Groups { title, groups } => {
            check_text("Tiêu đề cột", title)?;
            check_max("Số nhóm trong một cột", groups.len(), MAX_GROUPS)?;
            for group in groups {
                check_text("Tên nhóm", &group.heading)?;
                if let Some(href) = &group.view_all_href {
                    check_href(&group.heading, href)?;
                }
                if let Some(label) = &group.view_all_label {
                    check_text("Nhãn xem tất cả", label)?;
                }
                check_leaf_links(&group.links)?;
            }
            Ok(())
        }
        NavColumn::Links { title, links } => {
            check_text("Tiêu đề cột", title)?;
            check_leaf_links(links)
        }
        NavColumn::Promos { promos } => {
            check_max("Số quảng cáo trong một cột", promos.len(), MAX_PROMOS)?;
            promos.iter().try_for_each(|p| check_promo(p, r2_base))
        }
    }
}

pub fn validate_header(nav: &HeaderNavContent, r2_base: &str) -> Result<(), AppError> {
    check_text("Thông báo", &nav.utility.promo)?;
    check_href(&nav.utility.promo, &nav.utility.promo_href)?;
    check_text_links("Số link trái", &nav.utility.left, MAX_UTILITY_LINKS)?;
    check_text_links("Số link phải", &nav.utility.right, MAX_UTILITY_LINKS)?;

    check_max("Số mục menu", nav.items.len(), MAX_ITEMS)?;
    let mut ids = BTreeSet::new();
    for item in &nav.items {
        check_text("Tên mục menu", &item.label)?;
        // The id becomes an HTML id (`nav-panel-{id}`).
        let valid_id = !item.id.is_empty()
            && item.id.len() <= 64
            && item
                .id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
        if !valid_id || !ids.insert(&item.id) {
            return Err(bad(format!(
                "Mã của mục \"{}\" không hợp lệ hoặc bị trùng",
                item.label
            )));
        }
        match &item.body {
            NavItemBody::Link { link } => check_leaf(link)?,
            NavItemBody::Mega { panel } => {
                check_text_links("Số link chân menu", &panel.footer_links, MAX_LINKS)?;
                check_max("Số cột trong một mục", panel.columns.len(), MAX_COLUMNS)?;
                for column in &panel.columns {
                    check_column(column, r2_base)?;
                }
            }
        }
    }
    Ok(())
}

pub fn category_slugs(nav: &HeaderNavContent) -> BTreeSet<&str> {
    let mut links: Vec<&NavLeafLink> = Vec::new();
    for item in &nav.items {
        match &item.body {
            NavItemBody::Link { link } => links.push(link),
            NavItemBody::Mega { panel } => {
                for column in &panel.columns {
                    match column {
                        NavColumn::Groups { groups, .. } => {
                            links.extend(groups.iter().flat_map(|g| &g.links));
                        }
                        NavColumn::Links { links: items, .. } => links.extend(items),
                        NavColumn::Promos { .. } => {}
                    }
                }
            }
        }
    }
    links
        .into_iter()
        .filter(|link| link.target == NavLinkTarget::Category)
        .filter_map(|link| link.category_slug.as_deref())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::navigation::service::HEADER_SEED;
    use serde_json::{json, Value};

    const R2: &str = "https://cdn.example.com";

 
    fn check(value: Value) -> Result<(), AppError> {
        validate_header(&serde_json::from_value(value).unwrap(), R2)
    }


    fn with_items(items: Value) -> Value {
        json!({
            "utility": { "promo": "Ưu đãi", "promoHref": "/", "left": [], "right": [] },
            "items": items
        })
    }


    fn with_link(link: Value) -> Value {
        with_items(json!([{ "id": "a", "label": "A", "kind": "link", "link": link }]))
    }

    fn with_image(src: &str) -> Value {
        with_items(json!([{ "id": "a", "label": "A", "kind": "mega", "panel": {
            "footerLinks": [],
            "columns": [{ "kind": "promos", "promos": [
                { "title": "T", "href": "/", "imageSrc": src, "imageAlt": "Nhẫn vàng" }
            ]}]
        }}]))
    }

    #[test]
    fn seed_is_valid_and_round_trips() {
        let raw: Value = serde_json::from_str(HEADER_SEED).unwrap();
        let nav: HeaderNavContent = serde_json::from_value(raw.clone()).unwrap();
        validate_header(&nav, "").unwrap();
        assert!(category_slugs(&nav).is_empty());
        assert_eq!(serde_json::to_value(&nav).unwrap(), raw);
    }

    #[test]
    fn rejects_unsafe_links() {
        for href in ["javascript:alert(1)", "//evil.com", "/\\evil.com", "/a b", "", "san-pham"] {
            assert!(!is_path(href) && !is_external(href), "{href}");
        }
        assert!(!is_external("http://a.vn") && !is_external("https://"));
        assert!(check(with_link(json!({"label":"A","target":"path","href":"/san-pham"}))).is_ok());
        assert!(check(with_link(json!({"label":"A","target":"path","href":"https://a.vn"}))).is_err());
        assert!(check(with_link(json!({"label":"A","target":"external","href":"/a"}))).is_err());
        assert!(check(with_link(json!({"label":"A","target":"category"}))).is_err());
        assert!(check(with_link(json!({"label":" ","target":"path","href":"/a"}))).is_err());
    }

    #[test]
    fn images_only_from_known_hosts() {
        assert!(check(with_image("https://cdn.example.com/misc/a.jpg")).is_ok());
        assert!(check(with_image("https://images.unsplash.com/a")).is_ok());
        assert!(check(with_image("https://cdn.example.com.evil.com/a.jpg")).is_err());
        assert!(check(with_image("https://evil.com/a.jpg")).is_err());
    }

    #[test]
    fn item_ids_unique_and_html_safe() {
        let item = |id: &str| {
            json!({ "id": id, "label": "A", "kind": "link",
                "link": { "label": "A", "target": "path", "href": "/" } })
        };
        assert!(check(with_items(json!([item("a"), item("b")]))).is_ok());
        assert!(check(with_items(json!([item("a"), item("a")]))).is_err());
        assert!(check(with_items(json!([item("A b")]))).is_err());
        let many: Vec<Value> = (0..11).map(|i| item(&format!("i{i}"))).collect();
        assert!(check(with_items(json!(many))).is_err());
    }

    #[test]
    fn collects_category_slugs() {
        let nav = serde_json::from_value(with_link(
            json!({"label":"A","target":"category","categorySlug":"nhan"}),
        ))
        .unwrap();
        assert_eq!(category_slugs(&nav).into_iter().collect::<Vec<_>>(), ["nhan"]);
    }
}
