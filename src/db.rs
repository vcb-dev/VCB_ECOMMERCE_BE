use crate::config::AppConfig;
use migration::pg_url;
use sea_orm::{ConnectOptions, ConnectionTrait, Database, DatabaseConnection};

/**
 * Function để kết nối đến database
 */
pub async fn connect(config: &AppConfig) -> anyhow::Result<DatabaseConnection> {
    let mut opt = ConnectOptions::new(config.database_url.clone());
    opt.max_connections(10)
        .min_connections(1)
        .sqlx_logging(false)
        .set_schema_search_path(&config.database_schema);
    let db = Database::connect(opt).await?;
    if let Some(sql) = pg_url::create_schema_sql(&config.database_schema)
        .map_err(|e| anyhow::anyhow!("{e}"))?
    {
        db.execute_unprepared(&sql).await?;
    }
    Ok(db)
}
