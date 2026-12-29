use super::MedicineKind;
use rust_decimal::Decimal;
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "medicines")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub name: String,
    pub unit: String,
    pub unit_price: Decimal,
    pub category: Option<String>,
    pub scientific_name: Option<String>,
    pub nature_flavor: Option<String>,
    pub meridians: Option<String>,
    pub min_dose: Option<Decimal>,
    pub max_dose: Option<Decimal>,
    pub incompatibilities: Option<String>,
    pub interactions: Option<String>,
    pub cautions: Option<String>,
    pub pregnancy_caution: bool,
    pub preparation: Option<String>,
    pub kind: MedicineKind,
    pub min_stock: Decimal,
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_many = "super::stock_lot::Entity")]
    StockLots,
}

impl Related<super::stock_lot::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::StockLots.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
