use super::dto::DeleteMediaDto;
use super::mappers::MediaObject;
use super::service;
use crate::auth::extract::AuthUser;
use crate::auth::permissions::MEDIA_WRITE;
use crate::common::extract::ValidatedJson;
use crate::error::AppError;
use crate::state::AppState;
use axum::extract::{Multipart, State};
use axum::http::StatusCode;
use axum::Json;

pub async fn upload(
    State(state): State<AppState>,
    user: AuthUser,
    mut multipart: Multipart,
) -> Result<Json<MediaObject>, AppError> {
    user.require_permission(MEDIA_WRITE)?;

    let mut file: Option<(String, Vec<u8>)> = None;
    let mut folder: Option<String> = None;

    while let Some(field) = multipart.next_field().await.map_err(|err| {
        AppError::BadRequest(format!("Không đọc được file: {err}"))
    })? {
        let name = field.name().unwrap_or("").to_string();
        match name.as_str() {
            "file" => {
                let content_type = field
                    .content_type()
                    .unwrap_or("application/octet-stream")
                    .to_string();
                let bytes = field.bytes().await.map_err(|err| {
                    AppError::BadRequest(format!("Không đọc được file: {err}"))
                })?;
                file = Some((content_type, bytes.to_vec()));
            }
            "folder" => {
                let text = field.text().await.map_err(|_| {
                    AppError::BadRequest("Thư mục upload không hợp lệ".into())
                })?;
                folder = Some(text);
            }
            _ => {}
        }
    }

    let Some((content_type, bytes)) = file else {
        return Err(AppError::BadRequest("Thiếu file".into()));
    };
    Ok(Json(
        service::upload(&state, bytes, &content_type, folder.as_deref()).await?,
    ))
}

pub async fn remove(
    State(state): State<AppState>,
    user: AuthUser,
    ValidatedJson(dto): ValidatedJson<DeleteMediaDto>,
) -> Result<StatusCode, AppError> {
    user.require_permission(MEDIA_WRITE)?;
    service::remove(&state, &dto.key).await?;
    Ok(StatusCode::NO_CONTENT)
}
