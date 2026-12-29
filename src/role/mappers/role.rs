use crate::auth::permissions::resolve_effective_permissions;
use crate::entity::{role, StaffRole};
use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RoleResponse {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub r#type: StaffRole,
    pub is_system: bool,
    pub staff_count: u64,
    pub permission_codes: Vec<String>,
    pub dashboard_widgets: Vec<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RoleOptionResponse {
    pub id: String,
    pub name: String,
    pub r#type: StaffRole,
    pub permission_codes: Vec<String>,
}

pub fn widgets_from_json(value: &serde_json::Value) -> Vec<String> {
    value
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|item| item.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

pub fn map_role(row: &role::Model, permission_codes: Vec<String>, staff_count: u64) -> RoleResponse {
    let permission_codes = resolve_effective_permissions(row.r#type, &permission_codes, &[]);
    RoleResponse {
        id: row.id.to_string(),
        name: row.name.clone(),
        description: row.description.clone(),
        r#type: row.r#type,
        is_system: row.is_system,
        staff_count,
        permission_codes,
        dashboard_widgets: widgets_from_json(&row.dashboard_widgets),
    }
}

pub fn map_role_option(row: RoleResponse) -> RoleOptionResponse {
    RoleOptionResponse {
        id: row.id,
        name: row.name,
        r#type: row.r#type,
        permission_codes: row.permission_codes,
    }
}
