use crate::config::parse_duration_secs;
use crate::error::AppError;
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub email: String,
    pub role: String,
    #[serde(rename = "fullName")]
    pub full_name: String,
    pub permissions: Vec<String>,
    pub iat: usize,
    pub exp: usize,
}

pub fn sign_access_token(
    secret: &str,
    expires: &str,
    sub: &str,
    email: &str,
    role: &str,
    full_name: &str,
    permissions: Vec<String>,
) -> Result<String, AppError> {
    let now = chrono::Utc::now().timestamp() as usize;
    let exp = now + parse_duration_secs(expires) as usize;
    let claims = Claims {
        sub: sub.to_string(),
        email: email.to_string(),
        role: role.to_string(),
        full_name: full_name.to_string(),
        permissions,
        iat: now,
        exp,
    };
    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|err| AppError::Internal(err.into()))
}

pub fn decode_access_token(token: &str, secret: &str) -> Result<Claims, AppError> {
    decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::default(),
    )
    .map(|data| data.claims)
    .map_err(|_| AppError::Unauthorized("Phiên đăng nhập không hợp lệ hoặc đã hết hạn".into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let token = sign_access_token(
            "secret",
            "15m",
            "11111111-1111-1111-1111-111111111111",
            "a@b.c",
            "ADMIN",
            "Admin",
            vec!["catalog:read".into()],
        )
        .unwrap();
        let claims = decode_access_token(&token, "secret").unwrap();
        assert_eq!(claims.email, "a@b.c");
        assert_eq!(claims.role, "ADMIN");
    }
}
