use crate::entity::{medicine, MedicineKind};
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MedicineResponse {
    pub id: String,
    pub name: String,
    pub unit: String,
    pub unit_price: f64,
    pub category: Option<String>,
    pub scientific_name: Option<String>,
    pub nature_flavor: Option<String>,
    pub meridians: Option<String>,
    pub min_dose: Option<f64>,
    pub max_dose: Option<f64>,
    pub incompatibilities: Option<String>,
    pub interactions: Option<String>,
    pub cautions: Option<String>,
    pub pregnancy_caution: bool,
    pub preparation: Option<String>,
    pub kind: MedicineKind,
    pub min_stock: f64,
}

#[derive(Debug, Serialize)]
pub struct ImportError {
    pub row: usize,
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct ImportMedicinesResponse {
    pub created: u64,
    pub skipped: u64,
    pub errors: Vec<ImportError>,
}

pub fn normalize_category(category: Option<&str>) -> Option<String> {
    category
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

pub fn is_dose_range_valid(min_dose: Option<f64>, max_dose: Option<f64>) -> bool {
    match (min_dose, max_dose) {
        (Some(min), Some(max)) => min <= max,
        _ => true,
    }
}

pub fn from_decimal(value: Decimal) -> f64 {
    value.to_f64().unwrap_or(0.0)
}

pub fn map_medicine(row: medicine::Model) -> MedicineResponse {
    MedicineResponse {
        id: row.id.to_string(),
        name: row.name,
        unit: row.unit,
        unit_price: from_decimal(row.unit_price),
        category: row.category,
        scientific_name: row.scientific_name,
        nature_flavor: row.nature_flavor,
        meridians: row.meridians,
        min_dose: row.min_dose.map(from_decimal),
        max_dose: row.max_dose.map(from_decimal),
        incompatibilities: row.incompatibilities,
        interactions: row.interactions,
        cautions: row.cautions,
        pregnancy_caution: row.pregnancy_caution,
        preparation: row.preparation,
        kind: row.kind,
        min_stock: from_decimal(row.min_stock),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dose_range() {
        assert!(is_dose_range_valid(Some(1.0), Some(2.0)));
        assert!(!is_dose_range_valid(Some(3.0), Some(1.0)));
        assert!(is_dose_range_valid(None, Some(1.0)));
    }
}
