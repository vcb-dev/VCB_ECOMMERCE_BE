use super::dto::{CreateRoleDto, UpdateRoleDto};
use super::mappers::{map_role, map_role_option, RoleOptionResponse, RoleResponse};
use super::rules::{
    custom_role_type_error, normalize_role_name_key, role_delete_error, role_type_change_error,
};
use crate::auth::permissions::normalize_permission_codes;
use crate::entity::{role, role_permission, staff, StaffRole};
use crate::error::AppError;
use crate::state::AppState;
use chrono::Utc;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder, Set,
    TransactionTrait,
};
use uuid::Uuid;

async fn staff_count(state: &AppState, role_id: Uuid) -> Result<u64, AppError> {
    Ok(staff::Entity::find()
        .filter(staff::Column::RoleId.eq(role_id))
        .count(&state.db)
        .await?)
}

async fn load_permission_codes(state: &AppState, role_id: Uuid) -> Result<Vec<String>, AppError> {
    Ok(role_permission::Entity::find()
        .filter(role_permission::Column::RoleId.eq(role_id))
        .all(&state.db)
        .await?
        .into_iter()
        .map(|row| row.permission_code)
        .collect())
}

pub async fn find_all(state: &AppState) -> Result<Vec<RoleResponse>, AppError> {
    let rows = role::Entity::find()
        .order_by_desc(role::Column::IsSystem)
        .order_by_asc(role::Column::Name)
        .all(&state.db)
        .await?;

    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let codes = load_permission_codes(state, row.id).await?;
        let count = staff_count(state, row.id).await?;
        out.push(map_role(&row, codes, count));
    }
    Ok(out)
}

pub async fn find_options(state: &AppState) -> Result<Vec<RoleOptionResponse>, AppError> {
    let rows = find_all(state).await?;
    Ok(rows.into_iter().map(map_role_option).collect())
}

async fn ensure_name_available(
    state: &AppState,
    name: &str,
    except_id: Option<Uuid>,
) -> Result<(), AppError> {
    let key = normalize_role_name_key(name);
    let rows = role::Entity::find().all(&state.db).await?;
    let taken = rows.iter().any(|row| {
        except_id.is_none_or(|id| row.id != id) && normalize_role_name_key(&row.name) == key
    });
    if taken {
        return Err(AppError::Conflict("Tên vai trò đã tồn tại".into()));
    }
    Ok(())
}

async fn get_or_throw(state: &AppState, id: Uuid) -> Result<role::Model, AppError> {
    role::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound("Không tìm thấy vai trò".into()))
}

async fn replace_permissions(
    txn: &sea_orm::DatabaseTransaction,
    role_id: Uuid,
    codes: &[String],
) -> Result<(), AppError> {
    role_permission::Entity::delete_many()
        .filter(role_permission::Column::RoleId.eq(role_id))
        .exec(txn)
        .await?;
    for code in codes {
        role_permission::ActiveModel {
            role_id: Set(role_id),
            permission_code: Set(code.clone()),
        }
        .insert(txn)
        .await?;
    }
    Ok(())
}

pub async fn create(state: &AppState, dto: CreateRoleDto) -> Result<RoleResponse, AppError> {
    let name = dto.name.trim().to_string();
    if name.is_empty() {
        return Err(AppError::BadRequest("Vui lòng nhập tên vai trò".into()));
    }
    ensure_name_available(state, &name, None).await?;
    if let Some(msg) = custom_role_type_error(dto.r#type.clone()) {
        return Err(AppError::BadRequest(msg.into()));
    }

    let permission_codes =
        normalize_permission_codes(dto.permission_codes.as_deref(), dto.r#type.clone());
    let widgets = dto
        .dashboard_widgets
        .unwrap_or_default()
        .into_iter()
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    let now = Utc::now().fixed_offset();
    let id = Uuid::new_v4();

    let txn = state.db.begin().await?;
    role::ActiveModel {
        id: Set(id),
        name: Set(name),
        description: Set(dto.description.map(|s| s.trim().to_string()).filter(|s| !s.is_empty())),
        r#type: Set(dto.r#type.clone()),
        is_system: Set(false),
        dashboard_widgets: Set(serde_json::json!(widgets)),
        created_at: Set(now),
        updated_at: Set(now),
    }
    .insert(&txn)
    .await?;
    replace_permissions(&txn, id, &permission_codes).await?;
    txn.commit().await?;

    let row = get_or_throw(state, id).await?;
    Ok(map_role(&row, permission_codes, 0))
}

pub async fn update(
    state: &AppState,
    id: Uuid,
    dto: UpdateRoleDto,
) -> Result<RoleResponse, AppError> {
    let current = get_or_throw(state, id).await?;
    let count = staff_count(state, id).await?;

    if let Some(ref name) = dto.name {
        let name = name.trim();
        if name.is_empty() {
            return Err(AppError::BadRequest("Vui lòng nhập tên vai trò".into()));
        }
        ensure_name_available(state, name, Some(id)).await?;
    }

    if let Some(ref next_type) = dto.r#type {
        if let Some(msg) =
            role_type_change_error(current.is_system, current.r#type.clone(), next_type.clone(), count)
        {
            return Err(AppError::Conflict(msg));
        }
    }

    let next_type = dto.r#type.clone().unwrap_or(current.r#type.clone());
    let permission_codes = if dto.permission_codes.is_some() && next_type != StaffRole::Admin {
        Some(normalize_permission_codes(
            dto.permission_codes.as_deref(),
            next_type.clone(),
        ))
    } else {
        None
    };

    let dashboard_widgets = if let Some(widgets) = dto.dashboard_widgets {
        Some(
            widgets
                .into_iter()
                .collect::<std::collections::BTreeSet<_>>()
                .into_iter()
                .collect::<Vec<_>>(),
        )
    } else if dto.r#type.as_ref().is_some_and(|t| *t != current.r#type) {
        Some(Vec::new())
    } else {
        None
    };

    let txn = state.db.begin().await?;
    let mut active: role::ActiveModel = current.into();
    if let Some(name) = dto.name {
        active.name = Set(name.trim().to_string());
    }
    if let Some(description) = dto.description {
        active.description = Set(Some(description.trim().to_string()).filter(|s| !s.is_empty()));
    }
    if let Some(role_type) = dto.r#type {
        active.r#type = Set(role_type);
    }
    if let Some(widgets) = dashboard_widgets {
        active.dashboard_widgets = Set(serde_json::json!(widgets));
    }
    active.updated_at = Set(Utc::now().fixed_offset());
    let updated = active.update(&txn).await?;

    if let Some(ref codes) = permission_codes {
        replace_permissions(&txn, id, codes).await?;
    }
    txn.commit().await?;

    let codes = permission_codes.unwrap_or(load_permission_codes(state, id).await?);
    Ok(map_role(&updated, codes, count))
}

pub async fn remove(state: &AppState, id: Uuid) -> Result<serde_json::Value, AppError> {
    let current = get_or_throw(state, id).await?;
    let count = staff_count(state, id).await?;
    if let Some(msg) = role_delete_error(current.is_system, count) {
        return Err(AppError::Conflict(msg));
    }
    role::Entity::delete_by_id(id).exec(&state.db).await?;
    Ok(serde_json::json!({ "success": true }))
}
