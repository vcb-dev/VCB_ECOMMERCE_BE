use crate::config::AppConfig;
use aws_sdk_s3::Client as S3Client;
use sea_orm::DatabaseConnection;
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub db: DatabaseConnection,
    pub config: Arc<AppConfig>,
    pub r2: S3Client,
}
