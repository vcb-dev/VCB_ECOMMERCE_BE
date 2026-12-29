use super::jwt::decode_access_token;
use super::cookie::AUTH_COOKIE;
use crate::entity::StaffRole;
use crate::error::AppError;
use crate::state::AppState;
use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum_extra::extract::cookie::CookieJar;
use uuid::Uuid;

#[derive(Clone, Debug)]
pub struct AuthUser {
    pub id: Uuid,
    pub email: String,
    pub role: StaffRole,
    pub full_name: String,
    pub permissions: Vec<String>,
}

impl AuthUser {
    pub fn require_permission(&self, code: &str) -> Result<(), AppError> {
        if self.role == StaffRole::Admin || self.permissions.iter().any(|p| p == code) {
            Ok(())
        } else {
            Err(AppError::Forbidden(
                "Không có quyền thực hiện thao tác này".into(),
            ))
        }
    }
}

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let jar = CookieJar::from_headers(&parts.headers);
        let token = jar
            .get(AUTH_COOKIE)
            .map(|c| c.value())
            .filter(|v| !v.is_empty())
            .ok_or_else(|| AppError::Unauthorized("Chưa đăng nhập".into()))?;

        let claims = decode_access_token(token, &state.config.jwt_secret)?;
        let role = StaffRole::parse(&claims.role).ok_or_else(|| {
            AppError::Unauthorized("Phiên đăng nhập không hợp lệ hoặc đã hết hạn".into())
        })?;
        let id = Uuid::parse_str(&claims.sub).map_err(|_| {
            AppError::Unauthorized("Phiên đăng nhập không hợp lệ hoặc đã hết hạn".into())
        })?;

        Ok(Self {
            id,
            email: claims.email,
            role,
            full_name: claims.full_name,
            permissions: claims.permissions,
        })
    }
}
