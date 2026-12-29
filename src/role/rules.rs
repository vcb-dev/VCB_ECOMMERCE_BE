use crate::entity::StaffRole;

pub fn normalize_role_name_key(name: &str) -> String {
    name.trim().to_lowercase()
}

pub fn custom_role_type_error(role_type: StaffRole) -> Option<&'static str> {
    if role_type == StaffRole::Admin {
        Some("Vai trò tự tạo không được chọn loại Quản trị viên")
    } else {
        None
    }
}

pub fn role_type_change_error(
    is_system: bool,
    current_type: StaffRole,
    next_type: StaffRole,
    staff_count: u64,
) -> Option<String> {
    if next_type == current_type {
        return None;
    }
    if is_system {
        return Some("Không thể đổi loại của vai trò hệ thống".into());
    }
    if let Some(msg) = custom_role_type_error(next_type) {
        return Some(msg.into());
    }
    if staff_count > 0 {
        return Some(format!(
            "Không thể đổi loại khi vai trò đang được gán cho {staff_count} nhân sự"
        ));
    }
    None
}

pub fn role_delete_error(is_system: bool, staff_count: u64) -> Option<String> {
    if is_system {
        return Some("Không thể xoá vai trò hệ thống".into());
    }
    if staff_count > 0 {
        return Some(format!("Vai trò đang được gán cho {staff_count} nhân sự"));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cannot_create_admin_custom() {
        assert!(custom_role_type_error(StaffRole::Admin).is_some());
        assert!(custom_role_type_error(StaffRole::Staff).is_none());
    }

    #[test]
    fn cannot_delete_system_or_assigned() {
        assert!(role_delete_error(true, 0).is_some());
        assert!(role_delete_error(false, 2).is_some());
        assert!(role_delete_error(false, 0).is_none());
    }
}
