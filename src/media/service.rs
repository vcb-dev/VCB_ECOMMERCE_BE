use super::mappers::MediaObject;
use super::rules::{self, MAX_BYTES};
use crate::error::AppError;
use crate::state::AppState;
use aws_sdk_s3::primitives::ByteStream;
use chrono::{Datelike, Utc};
use tracing::info;
use uuid::Uuid;

pub async fn upload(
    state: &AppState,
    bytes: Vec<u8>,
    content_type: &str,
    folder: Option<&str>,
) -> Result<MediaObject, AppError> {
    if bytes.is_empty() {
        return Err(AppError::BadRequest("File trống".into()));
    }
    if bytes.len() > MAX_BYTES {
        return Err(AppError::BadRequest(
            "File vượt quá 10MB. Nén ảnh hoặc chia nhỏ trước khi tải lên.".into(),
        ));
    }
    let ext = rules::extension_for(content_type)?;
    let folder = rules::normalize_folder(folder)?;
    let now = Utc::now();
    let key = format!(
        "{folder}/{}/{:02}/{}{ext}",
        now.year(),
        now.month(),
        Uuid::new_v4()
    );
    let size = bytes.len();

    state
        .r2
        .put_object()
        .bucket(&state.config.r2.bucket)
        .key(&key)
        .body(ByteStream::from(bytes))
        .content_type(content_type)
        .cache_control("public, max-age=31536000, immutable")
        .send()
        .await
        .map_err(|err| {
            tracing::error!(?err, key, "r2 put_object failed");
            AppError::Internal(anyhow::anyhow!("r2 put_object failed"))
        })?;

    info!(key, size, content_type, "uploaded to r2");
    Ok(MediaObject {
        public_url: rules::public_url(&state.config.r2.public_base_url, &key),
        key,
        content_type: content_type.to_string(),
        size,
    })
}

pub async fn remove(state: &AppState, key: &str) -> Result<(), AppError> {
    rules::assert_object_key(key)?;
    state
        .r2
        .delete_object()
        .bucket(&state.config.r2.bucket)
        .key(key)
        .send()
        .await
        .map_err(|err| {
            tracing::error!(?err, key, "r2 delete_object failed");
            AppError::Internal(anyhow::anyhow!("r2 delete_object failed"))
        })?;
    info!(key, "deleted from r2");
    Ok(())
}
