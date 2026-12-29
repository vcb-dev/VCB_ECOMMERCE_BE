use migration::pg_url;
use sea_orm_migration::prelude::*;
use sea_orm_migration::sea_orm::{ConnectOptions, Database, DatabaseConnection};

/**
 * Main function của migration
 */
#[tokio::main]
async fn main() {
    cli::run_cli_with_connection(migration::Migrator, connect).await;
}

/**
 * Function để kết nối đến database
 */
async fn connect(opt: ConnectOptions) -> Result<DatabaseConnection, DbErr> {
    let (url, from_query) = pg_url::split_database_url(opt.get_url());
    let schema = pg_url::resolve_schema(
        std::env::var("DATABASE_SCHEMA").ok().as_deref(),
        from_query.as_deref(),
    );
    let mut opt = ConnectOptions::new(url);
    opt.set_schema_search_path(&schema);
    let db = Database::connect(opt).await?;
    if let Some(sql) = pg_url::create_schema_sql(&schema).map_err(DbErr::Custom)? {
        db.execute_unprepared(&sql).await?;
    }
    Ok(db)
}
