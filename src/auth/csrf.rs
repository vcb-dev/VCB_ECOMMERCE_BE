use super::cookie::{CSRF_COOKIE, CSRF_HEADER};
use crate::error::AppError;
use axum::extract::Request;
use axum::http::{header, Method};
use axum::middleware::Next;
use axum::response::Response;

pub async fn csrf_guard(req: Request, next: Next) -> Result<Response, AppError> {
    if matches!(
        *req.method(),
        Method::GET | Method::HEAD | Method::OPTIONS
    ) {
        return Ok(next.run(req).await);
    }

    let path = req.uri().path();
    if path.ends_with("/auth/login") || path.ends_with("/auth/logout") {
        return Ok(next.run(req).await);
    }

    let cookie_token = cookie_value(req.headers().get(header::COOKIE).and_then(|v| v.to_str().ok()));
    let header_token = req
        .headers()
        .get(CSRF_HEADER)
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|s| !s.is_empty());

    match (cookie_token.as_deref(), header_token) {
        (Some(cookie), Some(header)) if cookie == header => Ok(next.run(req).await),
        _ => Err(AppError::Forbidden("CSRF token không hợp lệ".into())),
    }
}

fn cookie_value(header: Option<&str>) -> Option<String> {
    let header = header?;
    for part in header.split(';') {
        let part = part.trim();
        let Some((name, value)) = part.split_once('=') else {
            continue;
        };
        if name == CSRF_COOKIE {
            return Some(value.to_string());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_csrf_cookie() {
        let raw = "access_token=abc; tyv_csrf=deadbeef; other=1";
        assert_eq!(cookie_value(Some(raw)).as_deref(), Some("deadbeef"));
    }
}
