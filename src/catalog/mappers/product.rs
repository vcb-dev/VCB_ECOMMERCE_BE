use crate::entity::{category, product, ProductAvailability};
use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductSpec {
    pub label: String,
    pub value: String,
}

#[derive(Debug, Serialize)]
pub struct ProductFaq {
    pub question: String,
    pub answer: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductCard {
    pub slug: String,
    pub name: String,
    pub short_description: String,
    pub price: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compare_at_price: Option<i64>,
    pub currency: String,
    pub category_slug: String,
    pub category_name: String,
    pub availability: ProductAvailability,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Breadcrumb {
    pub name: String,
    pub path: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductDetail {
    pub slug: String,
    pub name: String,
    pub short_description: String,
    pub price: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compare_at_price: Option<i64>,
    pub currency: String,
    pub category_slug: String,
    pub category_name: String,
    pub availability: ProductAvailability,
    pub sku: String,
    pub brand: String,
    pub description: String,
    pub specs: Vec<ProductSpec>,
    pub benefits: Vec<String>,
    pub usage: Vec<String>,
    pub faqs: Vec<ProductFaq>,
    pub breadcrumbs: Vec<Breadcrumb>,
}

fn json_specs(value: &serde_json::Value) -> Vec<ProductSpec> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| {
            Some(ProductSpec {
                label: item.get("label")?.as_str()?.to_string(),
                value: item.get("value")?.as_str()?.to_string(),
            })
        })
        .collect()
}

fn json_strings(value: &serde_json::Value) -> Vec<String> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| item.as_str().map(str::to_string))
        .collect()
}

fn json_faqs(value: &serde_json::Value) -> Vec<ProductFaq> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| {
            Some(ProductFaq {
                question: item.get("question")?.as_str()?.to_string(),
                answer: item.get("answer")?.as_str()?.to_string(),
            })
        })
        .collect()
}

pub fn map_card(product: &product::Model, category: &category::Model) -> ProductCard {
    ProductCard {
        slug: product.slug.clone(),
        name: product.name.clone(),
        short_description: product.short_description.clone(),
        price: product.price,
        compare_at_price: product.compare_at_price,
        currency: product.currency.clone(),
        category_slug: category.slug.clone(),
        category_name: category.name.clone(),
        availability: product.availability,
    }
}

pub fn map_detail(product: product::Model, category: category::Model) -> ProductDetail {
    let card = map_card(&product, &category);
    ProductDetail {
        slug: card.slug,
        name: card.name.clone(),
        short_description: card.short_description,
        price: card.price,
        compare_at_price: card.compare_at_price,
        currency: card.currency,
        category_slug: card.category_slug.clone(),
        category_name: card.category_name.clone(),
        availability: card.availability,
        sku: product.sku,
        brand: product.brand,
        description: product.description,
        specs: json_specs(&product.specs),
        benefits: json_strings(&product.benefits),
        usage: json_strings(&product.usage),
        faqs: json_faqs(&product.faqs),
        breadcrumbs: vec![
            Breadcrumb {
                name: "Trang chủ".into(),
                path: "/".into(),
            },
            Breadcrumb {
                name: "Sản phẩm".into(),
                path: "/san-pham".into(),
            },
            Breadcrumb {
                name: card.category_name,
                path: format!("/danh-muc/{}", card.category_slug),
            },
            Breadcrumb {
                name: card.name,
                path: format!("/san-pham/{}", product.slug),
            },
        ],
    }
}
