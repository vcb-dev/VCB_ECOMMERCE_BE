use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct ProductQuery {
    pub category: Option<String>,
}
