use super::CreateMedicineDto;
use serde::Deserialize;
use validator::Validate;

#[derive(Debug, Deserialize, Validate)]
pub struct ImportMedicinesDto {
    #[validate(nested)]
    pub items: Vec<CreateMedicineDto>,
}
