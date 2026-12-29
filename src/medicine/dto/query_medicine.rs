use crate::entity::MedicineKind;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueryMedicineDto {
    pub page: Option<u64>,
    pub limit: Option<u64>,
    pub unit: Option<String>,
    pub kind: Option<MedicineKind>,
    pub search: Option<String>,
    pub exclude_supplies: Option<bool>,
}
