use serde::Deserialize;
use validator::Validate;

#[derive(Debug, Deserialize, Validate)]
pub struct DeleteMediaDto {
    #[validate(length(min = 1, max = 512, message = "Key không hợp lệ"))]
    pub key: String,
}
