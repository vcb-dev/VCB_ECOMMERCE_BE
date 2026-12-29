pub use sea_orm_migration::prelude::*;

pub mod pg_url;
mod m20251225_000001_init;

pub struct Migrator;

/**
 * đây là file chính của migration, tạo ra các bảng trong database
 */
#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![Box::new(m20251225_000001_init::Migration)]
    }
}
