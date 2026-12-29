use super::cookie::{clear_auth_cookies, set_auth_cookies, REFRESH_COOKIE};
use super::dto::LoginDto;
use super::extract::AuthUser;
use super::mappers::LoginResponse;
use super::service;
use crate::common::extract::ValidatedJson;
use crate::error::AppError;
use crate::state::AppState;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::Json;
use axum_extra::extract::cookie::CookieJar;

pub async fn login(
    State(state): State<AppState>,
    jar: CookieJar,
    ValidatedJson(dto): ValidatedJson<LoginDto>,
) -> Result<impl IntoResponse, AppError> {
    let issued = service::login(&state, &dto.email, &dto.password).await?;
    let jar = set_auth_cookies(jar, &state.config, &issued.access_token, &issued.refresh_token);
    Ok((jar, Json(LoginResponse { user: issued.user })))
}

pub async fn refresh(
    State(state): State<AppState>,
    jar: CookieJar,
) -> Result<impl IntoResponse, AppError> {
    let refresh_token = jar.get(REFRESH_COOKIE).map(|c| c.value().to_string()).unwrap_or_default();
    let issued = service::refresh(&state, &refresh_token).await?;
    let jar = set_auth_cookies(jar, &state.config, &issued.access_token, &issued.refresh_token);
    Ok((jar, Json(LoginResponse { user: issued.user })))
}

pub async fn logout(
    State(state): State<AppState>,
    jar: CookieJar,
) -> Result<impl IntoResponse, AppError> {
    let refresh_token = jar.get(REFRESH_COOKIE).map(|c| c.value().to_string());
    service::logout(&state, refresh_token.as_deref()).await?;
    let jar = clear_auth_cookies(jar, &state.config);
    Ok((jar, StatusCode::NO_CONTENT))
}

pub async fn me(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<impl IntoResponse, AppError> {
    let dto = service::me(&state, user.id).await?;
    Ok(Json(dto))
}
