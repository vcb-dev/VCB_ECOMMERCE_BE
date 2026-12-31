use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                r#"
ALTER TABLE categories
  ADD COLUMN image_url TEXT,
  ADD COLUMN image_alt TEXT,
  ADD COLUMN home_position INTEGER;
"#,
            )
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                r#"
ALTER TABLE categories
  DROP COLUMN IF EXISTS image_url,
  DROP COLUMN IF EXISTS image_alt,
  DROP COLUMN IF EXISTS home_position;
"#,
            )
            .await?;
        Ok(())
    }
}
