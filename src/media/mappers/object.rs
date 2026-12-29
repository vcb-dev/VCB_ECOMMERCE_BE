use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaObject {
    pub key: String,
    pub content_type: String,
    pub size: usize,
    pub public_url: Option<String>,
}
