use crate::entity::MedicineKind;
use serde::Deserialize;
use validator::Validate;

#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct UpdateMedicineDto {
    #[validate(length(min = 1, max = 200))]
    pub name: Option<String>,
    #[validate(length(min = 1, max = 50))]
    pub unit: Option<String>,
    #[validate(range(min = 0.0))]
    pub unit_price: Option<f64>,
    #[validate(length(max = 100))]
    pub category: Option<String>,
    #[validate(length(max = 200))]
    pub scientific_name: Option<String>,
    #[validate(length(max = 500))]
    pub nature_flavor: Option<String>,
    #[validate(length(max = 500))]
    pub meridians: Option<String>,
    #[validate(range(min = 0.0))]
    pub min_dose: Option<f64>,
    #[validate(range(min = 0.0))]
    pub max_dose: Option<f64>,
    #[validate(length(max = 1000))]
    pub incompatibilities: Option<String>,
    #[validate(length(max = 2000))]
    pub interactions: Option<String>,
    #[validate(length(max = 2000))]
    pub cautions: Option<String>,
    pub pregnancy_caution: Option<bool>,
    #[validate(length(max = 2000))]
    pub preparation: Option<String>,
    pub kind: Option<MedicineKind>,
    #[validate(range(min = 0.0))]
    pub min_stock: Option<f64>,
}
