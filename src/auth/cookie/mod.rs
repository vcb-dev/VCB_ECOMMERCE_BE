mod constants;

pub use constants::{
    AUTH_COOKIE, CSRF_COOKIE, CSRF_HEADER, REFRESH_COOKIE, REFRESH_COOKIE_CLEAR_PATHS,
};

use crate::config::{parse_duration_secs, AppConfig};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use cookie::time::Duration;
use rand::RngCore;

pub fn set_auth_cookies(
    jar: CookieJar,
    config: &AppConfig,
    access_token: &str,
    refresh_token: &str,
) -> CookieJar {
    let access_secs = parse_duration_secs(&config.jwt_access_expires) as i64;
    let refresh_secs = parse_duration_secs(&config.jwt_refresh_expires) as i64;
    let csrf = random_hex(32);

    let jar = jar.add(
        Cookie::build((AUTH_COOKIE, access_token.to_string()))
            .path("/")
            .http_only(true)
            .secure(config.cookie_secure)
            .same_site(SameSite::Lax)
            .max_age(Duration::seconds(access_secs))
            .build(),
    );
    let jar = jar.add(
        Cookie::build((REFRESH_COOKIE, refresh_token.to_string()))
            .path(config.cookie_refresh_path.clone())
            .http_only(true)
            .secure(config.cookie_secure)
            .same_site(SameSite::Lax)
            .max_age(Duration::seconds(refresh_secs))
            .build(),
    );
    jar.add(
        Cookie::build((CSRF_COOKIE, csrf))
            .path("/")
            .http_only(false)
            .secure(config.cookie_secure)
            .same_site(SameSite::Lax)
            .max_age(Duration::seconds(refresh_secs))
            .build(),
    )
}

pub fn clear_auth_cookies(mut jar: CookieJar, config: &AppConfig) -> CookieJar {
    jar = jar.add(cleared(AUTH_COOKIE, "/", config.cookie_secure));
    jar = jar.add(cleared(CSRF_COOKIE, "/", config.cookie_secure));
    for path in REFRESH_COOKIE_CLEAR_PATHS {
        jar = jar.add(cleared(REFRESH_COOKIE, path, config.cookie_secure));
    }
    jar
}

fn cleared(name: &'static str, path: &'static str, secure: bool) -> Cookie<'static> {
    Cookie::build((name, ""))
        .path(path)
        .http_only(true)
        .secure(secure)
        .same_site(SameSite::Lax)
        .max_age(Duration::seconds(0))
        .build()
}

pub fn random_hex(bytes: usize) -> String {
    let mut buf = vec![0u8; bytes];
    rand::rng().fill_bytes(&mut buf);
    hex::encode(buf)
}
