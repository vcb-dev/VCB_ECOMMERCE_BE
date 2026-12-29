use std::env;
use std::fmt;

#[derive(Clone)]
pub struct R2Config {
    pub account_id: String,
    pub access_key_id: String,
    pub secret_access_key: String,
    pub bucket: String,
    pub public_base_url: String,
}
/**
 * Implement Debug cho R2Config
 */
impl fmt::Debug for R2Config {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("R2Config")
            .field("account_id", &self.account_id)
            .field("bucket", &self.bucket)
            .field("public_base_url", &self.public_base_url)
            .finish_non_exhaustive()
    }
}

/**
 * Config của app
 */
#[derive(Clone, Debug)]
pub struct AppConfig {
    pub port: u16,
    pub database_url: String,
    pub database_schema: String,
    pub jwt_secret: String,
    pub jwt_access_expires: String,
    pub jwt_refresh_expires: String,
    pub cookie_secure: bool,
    pub cookie_refresh_path: String,
    pub cors_origins: Vec<String>,
    pub admin_email: String,
    pub admin_password: String,
    pub r2: R2Config,
}

/**
 * Implement AppConfig từ env
 */
impl AppConfig {
    pub fn from_env() -> anyhow::Result<Self> {
        let cors = env::var("CORS_ORIGIN").unwrap_or_else(|_| "http://localhost:3000".into());
        let cors_origins = cors
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();

        let cookie_secure = match env::var("COOKIE_SECURE") {
            Ok(v) => v == "true" || v == "1",
            Err(_) => env::var("NODE_ENV").ok().as_deref() == Some("production"),
        };

        let raw_db = env::var("DATABASE_URL")
            .or_else(|_| env::var("DIRECT_URL"))
            .map_err(|_| anyhow::anyhow!("DATABASE_URL or DIRECT_URL must be set"))?;
        let (database_url, schema_from_url) = migration::pg_url::split_database_url(&raw_db);
        let database_schema = migration::pg_url::resolve_schema(
            env::var("DATABASE_SCHEMA").ok().as_deref(),
            schema_from_url.as_deref(),
        );
        migration::pg_url::quote_ident(&database_schema).map_err(|e| anyhow::anyhow!("{e}"))?;

        Ok(Self {
            port: env::var("PORT")
                .ok()
                .and_then(|p| p.parse().ok())
                .unwrap_or(3003),
            database_url,
            database_schema,
            jwt_secret: env::var("JWT_SECRET").unwrap_or_else(|_| "dev-secret-change-me".into()),
            jwt_access_expires: env::var("JWT_ACCESS_EXPIRES").unwrap_or_else(|_| "15m".into()),
            jwt_refresh_expires: env::var("JWT_REFRESH_EXPIRES").unwrap_or_else(|_| "7d".into()),
            cookie_secure,
            cookie_refresh_path: env::var("COOKIE_REFRESH_PATH")
                .unwrap_or_else(|_| "/api/auth".into()),
            cors_origins,
            admin_email: env::var("ADMIN_EMAIL")
                .unwrap_or_else(|_| "admin@vcbecom.vn".into()),
            admin_password: env::var("ADMIN_PASSWORD").unwrap_or_else(|_| "changeme".into()),
            r2: R2Config {
                account_id: required_env("R2_ACCOUNT_ID")?,
                access_key_id: required_env("R2_ACCESS_KEY_ID")?,
                secret_access_key: required_env("R2_SECRET_ACCESS_KEY")?,
                bucket: env::var("R2_BUCKET").unwrap_or_else(|_| "vcb-ecommerce".into()),
                public_base_url: env::var("R2_PUBLIC_BASE_URL").unwrap_or_default(),
            },
        })
    }
}

fn required_env(name: &str) -> anyhow::Result<String> {
    env::var(name).map_err(|_| anyhow::anyhow!("{name} must be set"))
}

pub fn parse_duration_secs(value: &str) -> u64 {
    let v = value.trim().to_ascii_lowercase();
    let Some((n, unit)) = v
        .as_bytes()
        .split_last()
        .and_then(|(u, rest)| {
            let n: u64 = std::str::from_utf8(rest).ok()?.parse().ok()?;
            Some((n, *u as char))
        })
    else {
        return 15 * 60;
    };
    match unit {
        's' => n,
        'm' => n * 60,
        'h' => n * 3600,
        'd' => n * 86_400,
        _ => 15 * 60,
    }
}

pub fn parse_duration_ms(value: &str) -> u64 {
    parse_duration_secs(value) * 1000
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_units() {
        assert_eq!(parse_duration_secs("15m"), 900);
        assert_eq!(parse_duration_secs("7d"), 604_800);
        assert_eq!(parse_duration_ms("15m"), 900_000);
    }

    #[test]
    fn prisma_schema_query_is_stripped() {
        let (url, schema) = migration::pg_url::split_database_url(
            "postgresql://u:p@h:5432/db?sslmode=require&schema=vcb-ecommerce",
        );
        assert_eq!(schema.as_deref(), Some("vcb-ecommerce"));
        assert_eq!(url, "postgresql://u:p@h:5432/db?sslmode=require");
        assert_eq!(
            migration::pg_url::resolve_schema(Some("shop"), schema.as_deref()),
            "shop"
        );
    }
}
