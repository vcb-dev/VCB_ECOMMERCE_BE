pub use sea_orm_migration::prelude::*;

pub mod pg_url;
mod m20251225_000001_init;
mod m20261230_000001_navigation_menus;
mod m20261230_000002_category_home_tiles;
mod m20261231_000001_product_images;

pub struct Migrator;

/**
 * đây là file chính của migration, tạo ra các bảng trong database
 */
#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20251225_000001_init::Migration),
            Box::new(m20261230_000001_navigation_menus::Migration),
            Box::new(m20261230_000002_category_home_tiles::Migration),
            Box::new(m20261231_000001_product_images::Migration),
        ]
    }
}
