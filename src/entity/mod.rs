pub mod prelude;
pub mod article;
pub mod category;
pub mod clinic;
pub mod medicine;
pub mod navigation_menu;
pub mod product;
pub mod refresh_token;
pub mod role;
pub mod role_permission;
pub mod staff;
pub mod staff_clinic;
pub mod staff_permission;
pub mod stock_lot;

pub use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumIter, DeriveActiveEnum, Serialize, Deserialize)]
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "staff_role")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum StaffRole {
    #[sea_orm(string_value = "ADMIN")]
    Admin,
    #[sea_orm(string_value = "DOCTOR")]
    Doctor,
    #[sea_orm(string_value = "ASSISTANT")]
    Assistant,
    #[sea_orm(string_value = "STAFF")]
    Staff,
    #[sea_orm(string_value = "MANAGER")]
    Manager,
    #[sea_orm(string_value = "ADVISOR")]
    Advisor,
    #[sea_orm(string_value = "PHARMACIST")]
    Pharmacist,
    #[sea_orm(string_value = "ACCOUNTANT")]
    Accountant,
}

impl StaffRole {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "ADMIN" => Some(Self::Admin),
            "DOCTOR" => Some(Self::Doctor),
            "ASSISTANT" => Some(Self::Assistant),
            "STAFF" => Some(Self::Staff),
            "MANAGER" => Some(Self::Manager),
            "ADVISOR" => Some(Self::Advisor),
            "PHARMACIST" => Some(Self::Pharmacist),
            "ACCOUNTANT" => Some(Self::Accountant),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Admin => "ADMIN",
            Self::Doctor => "DOCTOR",
            Self::Assistant => "ASSISTANT",
            Self::Staff => "STAFF",
            Self::Manager => "MANAGER",
            Self::Advisor => "ADVISOR",
            Self::Pharmacist => "PHARMACIST",
            Self::Accountant => "ACCOUNTANT",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumIter, DeriveActiveEnum, Serialize, Deserialize)]
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "medicine_kind")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MedicineKind {
    #[sea_orm(string_value = "HERB")]
    Herb,
    #[sea_orm(string_value = "MATERIAL")]
    Material,
    #[sea_orm(string_value = "PRODUCT")]
    Product,
    #[sea_orm(string_value = "SUPPLY")]
    Supply,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumIter, DeriveActiveEnum, Serialize, Deserialize)]
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "product_availability")]
pub enum ProductAvailability {
    #[sea_orm(string_value = "InStock")]
    InStock,
    #[sea_orm(string_value = "OutOfStock")]
    OutOfStock,
    #[sea_orm(string_value = "PreOrder")]
    PreOrder,
}
