pub const AUTH_COOKIE: &str = "access_token";
pub const REFRESH_COOKIE: &str = "refresh_token";
pub const CSRF_COOKIE: &str = "tyv_csrf";
pub const CSRF_HEADER: &str = "x-csrf-token";
pub const REFRESH_COOKIE_CLEAR_PATHS: &[&str] = &["/api/auth", "/auth", "/api", "/"];
