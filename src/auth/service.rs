use super::cookie::random_hex;
use super::mappers::AuthUserDto;
use super::jwt::sign_access_token;
use super::permissions::resolve_effective_permissions;
use crate::entity::{
    refresh_token, role, role_permission, staff, staff_clinic, staff_permission, StaffRole,
};
use crate::error::AppError;
use crate::state::AppState;
use chrono::{Duration, Utc};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, Condition, EntityTrait, QueryFilter, Set, TransactionTrait,
};
use sha2::{Digest, Sha256};
use uuid::Uuid;

const BCRYPT_COST: u32 = 12;

pub struct IssuedTokens {
    pub access_token: String,
    pub refresh_token: String,
    pub user: AuthUserDto,
}

pub async fn login(state: &AppState, email: &str, password: &str) -> Result<IssuedTokens, AppError> {
    let email = email.to_lowercase();
    let email = email.trim();
    let row = staff::Entity::find()
        .filter(staff::Column::Email.eq(email))
        .find_also_related(role::Entity)
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::Unauthorized("Email hoặc mật khẩu không đúng".into()))?;

    let (staff_row, role_row) = row;
    let role_row =
        role_row.ok_or_else(|| AppError::Unauthorized("Email hoặc mật khẩu không đúng".into()))?;
    if !staff_row.is_active {
        return Err(AppError::Unauthorized(
            "Email hoặc mật khẩu không đúng".into(),
        ));
    }

    let valid = bcrypt::verify(password, &staff_row.password_hash)
        .map_err(|err| AppError::Internal(err.into()))?;
    if !valid {
        return Err(AppError::Unauthorized(
            "Email hoặc mật khẩu không đúng".into(),
        ));
    }

    issue_tokens(state, &staff_row, &role_row).await
}

pub async fn refresh(state: &AppState, refresh_token: &str) -> Result<IssuedTokens, AppError> {
    if refresh_token.is_empty() {
        return Err(AppError::Unauthorized(
            "Refresh token không hợp lệ".into(),
        ));
    }

    let token_hash = hash_token(refresh_token);
    let stored = refresh_token::Entity::find()
        .filter(refresh_token::Column::TokenHash.eq(token_hash))
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::Unauthorized("Refresh token không hợp lệ".into()))?;

    if stored.revoked_at.is_some() || stored.expires_at < Utc::now().fixed_offset() {
        return Err(AppError::Unauthorized(
            "Refresh token không hợp lệ".into(),
        ));
    }

    let staff_row = staff::Entity::find_by_id(stored.staff_id)
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::Unauthorized("Refresh token không hợp lệ".into()))?;
    if !staff_row.is_active {
        return Err(AppError::Unauthorized(
            "Refresh token không hợp lệ".into(),
        ));
    }
    let role_row = role::Entity::find_by_id(staff_row.role_id)
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::Unauthorized("Refresh token không hợp lệ".into()))?;

    let mut stored: refresh_token::ActiveModel = stored.into();
    stored.revoked_at = Set(Some(Utc::now().fixed_offset()));
    stored.update(&state.db).await?;

    issue_tokens(state, &staff_row, &role_row).await
}

pub async fn logout(state: &AppState, refresh_token: Option<&str>) -> Result<(), AppError> {
    let Some(token) = refresh_token.filter(|t| !t.is_empty()) else {
        return Ok(());
    };
    let token_hash = hash_token(token);
    let Some(stored) = refresh_token::Entity::find()
        .filter(refresh_token::Column::TokenHash.eq(&token_hash))
        .filter(refresh_token::Column::RevokedAt.is_null())
        .one(&state.db)
        .await?
    else {
        return Ok(());
    };
    let mut stored: refresh_token::ActiveModel = stored.into();
    stored.revoked_at = Set(Some(Utc::now().fixed_offset()));
    stored.update(&state.db).await?;
    Ok(())
}

pub async fn me(state: &AppState, user_id: Uuid) -> Result<AuthUserDto, AppError> {
    let row = staff::Entity::find_by_id(user_id)
        .find_also_related(role::Entity)
        .one(&state.db)
        .await?
        .ok_or_else(|| {
            AppError::Unauthorized("Tài khoản không tồn tại hoặc đã bị khóa".into())
        })?;
    let (staff_row, role_row) = row;
    if !staff_row.is_active {
        return Err(AppError::Unauthorized(
            "Tài khoản không tồn tại hoặc đã bị khóa".into(),
        ));
    }
    let role_row = role_row.ok_or_else(|| {
        AppError::Unauthorized("Tài khoản không tồn tại hoặc đã bị khóa".into())
    })?;
    to_auth_user(state, &staff_row, &role_row).await
}

pub fn hash_password(password: &str) -> Result<String, AppError> {
    bcrypt::hash(password, BCRYPT_COST).map_err(|err| AppError::Internal(err.into()))
}

async fn issue_tokens(
    state: &AppState,
    staff_row: &staff::Model,
    role_row: &role::Model,
) -> Result<IssuedTokens, AppError> {
    let user = to_auth_user(state, staff_row, role_row).await?;
    let refresh_raw = random_hex(48);
    let refresh_secs = crate::config::parse_duration_secs(&state.config.jwt_refresh_expires) as i64;
    let expires_at = Utc::now().fixed_offset() + Duration::seconds(refresh_secs);

    let access_token = sign_access_token(
        &state.config.jwt_secret,
        &state.config.jwt_access_expires,
        &user.id,
        &user.email,
        &user.role,
        &user.full_name,
        user.permissions.clone(),
    )?;

    let txn = state.db.begin().await?;
    refresh_token::ActiveModel {
        id: Set(Uuid::new_v4()),
        token_hash: Set(hash_token(&refresh_raw)),
        staff_id: Set(staff_row.id),
        expires_at: Set(expires_at),
        revoked_at: Set(None),
        created_at: Set(Utc::now().fixed_offset()),
    }
    .insert(&txn)
    .await?;

    refresh_token::Entity::delete_many()
        .filter(refresh_token::Column::StaffId.eq(staff_row.id))
        .filter(
            Condition::any()
                .add(refresh_token::Column::ExpiresAt.lt(Utc::now().fixed_offset()))
                .add(refresh_token::Column::RevokedAt.is_not_null()),
        )
        .exec(&txn)
        .await?;
    txn.commit().await?;

    Ok(IssuedTokens {
        access_token,
        refresh_token: refresh_raw,
        user,
    })
}

async fn to_auth_user(
    state: &AppState,
    staff_row: &staff::Model,
    role_row: &role::Model,
) -> Result<AuthUserDto, AppError> {
    let all_clinics = role_row.r#type == StaffRole::Admin;
    let clinic_ids = if all_clinics {
        Vec::new()
    } else {
        staff_clinic::Entity::find()
            .filter(staff_clinic::Column::StaffId.eq(staff_row.id))
            .all(&state.db)
            .await?
            .into_iter()
            .map(|row| row.clinic_id.to_string())
            .collect()
    };

    let permissions = permissions_for_staff(state, staff_row.id, role_row.r#type).await?;

    Ok(AuthUserDto {
        id: staff_row.id.to_string(),
        email: staff_row.email.clone(),
        full_name: staff_row.full_name.clone(),
        role: role_row.r#type.as_str().to_string(),
        role_name: role_row.name.clone(),
        clinic_ids,
        all_clinics,
        permissions,
    })
}

pub async fn permissions_for_staff(
    state: &AppState,
    staff_id: Uuid,
    role: StaffRole,
) -> Result<Vec<String>, AppError> {
    if role == StaffRole::Admin {
        return Ok(super::permissions::role_default_permissions(StaffRole::Admin));
    }

    let staff_row = staff::Entity::find_by_id(staff_id)
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::Unauthorized("Tài khoản không tồn tại hoặc đã bị khóa".into()))?;

    let role_codes: Vec<String> = role_permission::Entity::find()
        .filter(role_permission::Column::RoleId.eq(staff_row.role_id))
        .all(&state.db)
        .await?
        .into_iter()
        .map(|row| row.permission_code)
        .collect();
    let extra: Vec<String> = staff_permission::Entity::find()
        .filter(staff_permission::Column::StaffId.eq(staff_id))
        .all(&state.db)
        .await?
        .into_iter()
        .map(|row| row.permission_code)
        .collect();

    Ok(resolve_effective_permissions(role, &role_codes, &extra))
}

fn hash_token(token: &str) -> String {
    hex::encode(Sha256::digest(token.as_bytes()))
}
