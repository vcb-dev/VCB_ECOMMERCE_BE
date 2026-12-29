use crate::entity::StaffRole;
use serde::Deserialize;
use validator::Validate;

#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct UpdateRoleDto {
    #[validate(length(min = 1, message = "Vui lòng nhập tên vai trò", max = 100))]
    pub name: Option<String>,
    #[validate(length(max = 500))]
    pub description: Option<String>,
    pub r#type: Option<StaffRole>,
    pub permission_codes: Option<Vec<String>>,
    pub dashboard_widgets: Option<Vec<String>>,
}
