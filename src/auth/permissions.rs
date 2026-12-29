use crate::entity::StaffRole;

pub const PATIENTS_READ: &str = "patients:read";
pub const PATIENTS_WRITE: &str = "patients:write";
pub const VISITS_WRITE: &str = "visits:write";
pub const APPOINTMENTS_READ: &str = "appointments:read";
pub const APPOINTMENTS_WRITE: &str = "appointments:write";
pub const SERVICES_READ: &str = "services:read";
pub const SERVICES_WRITE: &str = "services:write";
pub const PAYMENTS_READ: &str = "payments:read";
pub const PAYMENTS_WRITE: &str = "payments:write";
pub const TREATMENT_WRITE: &str = "treatment:write";
pub const FOLLOWUPS_WRITE: &str = "followups:write";
pub const CATALOG_READ: &str = "catalog:read";
pub const CATALOG_WRITE: &str = "catalog:write";
pub const MEDIA_WRITE: &str = "media:write";
pub const MEDICINES_READ: &str = "medicines:read";
pub const MEDICINES_WRITE: &str = "medicines:write";
pub const FORMULAS_READ: &str = "formulas:read";
pub const FORMULAS_WRITE: &str = "formulas:write";
pub const CONSUMABLES_READ: &str = "consumables:read";
pub const CONSUMABLES_WRITE: &str = "consumables:write";
pub const SHIFTS_READ: &str = "shifts:read";
pub const SHIFTS_WRITE: &str = "shifts:write";
pub const REFERRERS_WRITE: &str = "referrers:write";
pub const SETTINGS_STAFF: &str = "settings:staff";
pub const SETTINGS_CLINICS: &str = "settings:clinics";
pub const SETTINGS_BANKS: &str = "settings:banks";
pub const SETTINGS_ROLES: &str = "settings:roles";
pub const SETTINGS_ROOMS: &str = "settings:rooms";
pub const SETTINGS_PROCESSING_FEES: &str = "settings:processing-fees";
pub const PHARMACY_REPORT: &str = "pharmacy:report";
pub const PHARMACY_READ: &str = "pharmacy:read";
pub const PHARMACY_FULFILL: &str = "pharmacy:fulfill";
pub const INVENTORY_READ: &str = "inventory:read";
pub const INVENTORY_WRITE: &str = "inventory:write";
pub const REVENUE_READ: &str = "revenue:read";

pub const ALL_PERMISSION_CODES: &[&str] = &[
    PATIENTS_READ,
    PATIENTS_WRITE,
    VISITS_WRITE,
    APPOINTMENTS_READ,
    APPOINTMENTS_WRITE,
    SERVICES_READ,
    SERVICES_WRITE,
    PAYMENTS_READ,
    PAYMENTS_WRITE,
    TREATMENT_WRITE,
    FOLLOWUPS_WRITE,
    CATALOG_READ,
    CATALOG_WRITE,
    MEDIA_WRITE,
    MEDICINES_READ,
    MEDICINES_WRITE,
    FORMULAS_READ,
    FORMULAS_WRITE,
    CONSUMABLES_READ,
    CONSUMABLES_WRITE,
    SHIFTS_READ,
    SHIFTS_WRITE,
    REFERRERS_WRITE,
    SETTINGS_STAFF,
    SETTINGS_CLINICS,
    SETTINGS_BANKS,
    SETTINGS_ROLES,
    SETTINGS_ROOMS,
    SETTINGS_PROCESSING_FEES,
    PHARMACY_REPORT,
    PHARMACY_READ,
    PHARMACY_FULFILL,
    INVENTORY_READ,
    INVENTORY_WRITE,
    REVENUE_READ,
];

const OPS_READ_WRITE: &[&str] = &[
    PATIENTS_READ,
    PATIENTS_WRITE,
    VISITS_WRITE,
    APPOINTMENTS_READ,
    APPOINTMENTS_WRITE,
    SERVICES_READ,
    SERVICES_WRITE,
    PAYMENTS_READ,
    TREATMENT_WRITE,
    FOLLOWUPS_WRITE,
    CATALOG_READ,
    MEDICINES_READ,
    FORMULAS_READ,
    CONSUMABLES_READ,
    SHIFTS_READ,
    PHARMACY_REPORT,
    PHARMACY_READ,
];

pub fn is_permission_code(value: &str) -> bool {
    ALL_PERMISSION_CODES.contains(&value)
}

pub fn role_default_permissions(role: StaffRole) -> Vec<String> {
    let codes: &[&str] = match role {
        StaffRole::Admin => ALL_PERMISSION_CODES,
        StaffRole::Doctor | StaffRole::Assistant => OPS_READ_WRITE,
        StaffRole::Staff => &[
            PATIENTS_READ,
            PATIENTS_WRITE,
            APPOINTMENTS_READ,
            APPOINTMENTS_WRITE,
            SERVICES_READ,
            SERVICES_WRITE,
            PAYMENTS_READ,
            PAYMENTS_WRITE,
            FOLLOWUPS_WRITE,
            CATALOG_READ,
            MEDICINES_READ,
            FORMULAS_READ,
            CONSUMABLES_READ,
            CONSUMABLES_WRITE,
            SHIFTS_READ,
            REFERRERS_WRITE,
        ],
        StaffRole::Manager => &[
            APPOINTMENTS_READ,
            CATALOG_READ,
            MEDICINES_READ,
            FORMULAS_READ,
            CONSUMABLES_READ,
            PHARMACY_READ,
            INVENTORY_READ,
            SHIFTS_READ,
            SHIFTS_WRITE,
        ],
        StaffRole::Advisor => &[
            PATIENTS_READ,
            PATIENTS_WRITE,
            VISITS_WRITE,
            APPOINTMENTS_READ,
            APPOINTMENTS_WRITE,
            SERVICES_READ,
            SERVICES_WRITE,
            PAYMENTS_READ,
            FOLLOWUPS_WRITE,
            CATALOG_READ,
            MEDICINES_READ,
            FORMULAS_READ,
            CONSUMABLES_READ,
            SHIFTS_READ,
            PHARMACY_REPORT,
            PHARMACY_READ,
        ],
        StaffRole::Pharmacist => &[
            PHARMACY_READ,
            PHARMACY_FULFILL,
            INVENTORY_READ,
            INVENTORY_WRITE,
            MEDICINES_READ,
            FORMULAS_READ,
            SHIFTS_READ,
        ],
        StaffRole::Accountant => &[PHARMACY_READ, SHIFTS_READ],
    };
    codes.iter().map(|s| (*s).to_string()).collect()
}

pub fn normalize_permission_codes(codes: Option<&[String]>, role: StaffRole) -> Vec<String> {
    if role == StaffRole::Admin {
        return role_default_permissions(StaffRole::Admin);
    }
    let Some(codes) = codes else {
        return role_default_permissions(role);
    };
    let mut unique = Vec::new();
    for code in codes {
        if is_permission_code(code) && !unique.iter().any(|c: &String| c == code) {
            unique.push(code.clone());
        }
    }
    unique
}

pub fn resolve_effective_permissions(
    role: StaffRole,
    role_permission_codes: &[String],
    extra_permission_codes: &[String],
) -> Vec<String> {
    if role == StaffRole::Admin {
        return role_default_permissions(StaffRole::Admin);
    }
    ALL_PERMISSION_CODES
        .iter()
        .filter(|code| {
            role_permission_codes.iter().any(|c| c == *code)
                || extra_permission_codes.iter().any(|c| c == *code)
        })
        .map(|s| (*s).to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admin_always_all() {
        let codes = resolve_effective_permissions(StaffRole::Admin, &[], &[]);
        assert_eq!(codes.len(), ALL_PERMISSION_CODES.len());
    }

    #[test]
    fn extra_permissions_union() {
        let role_codes = vec![CATALOG_READ.to_string()];
        let extra = vec![CATALOG_WRITE.to_string(), "nope".to_string()];
        let codes = resolve_effective_permissions(StaffRole::Staff, &role_codes, &extra);
        assert_eq!(codes, vec![CATALOG_READ.to_string(), CATALOG_WRITE.to_string()]);
    }

    #[test]
    fn normalize_filters_unknown() {
        let input = vec!["catalog:read".into(), "nope".into(), "catalog:read".into()];
        let codes = normalize_permission_codes(Some(&input), StaffRole::Staff);
        assert_eq!(codes, vec![CATALOG_READ.to_string()]);
    }
}
