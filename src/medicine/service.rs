use super::dto::{CreateMedicineDto, ImportMedicinesDto, QueryMedicineDto, UpdateMedicineDto};
use super::mappers::{
    from_decimal, is_dose_range_valid, map_medicine, normalize_category, ImportError,
    ImportMedicinesResponse, MedicineResponse,
};
use crate::common::pagination::{build_paginated_meta, PaginatedResponse, PaginationQuery};
use crate::entity::{medicine, stock_lot, MedicineKind};
use crate::error::AppError;
use crate::state::AppState;
use chrono::Utc;
use rust_decimal::Decimal;
use sea_orm::sea_query::{extension::postgres::PgExpr, Expr};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, Condition, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder,
    Set,
};
use uuid::Uuid;

fn to_decimal(value: f64) -> Result<Decimal, AppError> {
    Decimal::from_f64_retain(value)
        .ok_or_else(|| AppError::BadRequest("Số không hợp lệ".into()))
}

fn build_where(query: &QueryMedicineDto) -> Condition {
    let mut condition = Condition::all();
    if let Some(unit) = query.unit.as_deref().filter(|u| *u != "Tất cả đơn vị") {
        condition = condition.add(medicine::Column::Unit.eq(unit));
    }
    if let Some(kind) = query.kind.clone() {
        condition = condition.add(medicine::Column::Kind.eq(kind));
    } else if query.exclude_supplies.unwrap_or(false) {
        condition = condition.add(medicine::Column::Kind.ne(MedicineKind::Supply));
    }
    if let Some(search) = query.search.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        let pattern = format!("%{search}%");
        condition = condition.add(
            Condition::any()
                .add(Expr::col(medicine::Column::Name).ilike(&pattern))
                .add(Expr::col(medicine::Column::Category).ilike(&pattern)),
        );
    }
    condition
}

pub async fn create(state: &AppState, dto: CreateMedicineDto) -> Result<MedicineResponse, AppError> {
    if !is_dose_range_valid(dto.min_dose, dto.max_dose) {
        return Err(AppError::BadRequest(
            "Liều min không được lớn hơn liều max".into(),
        ));
    }
    let name = dto.name.trim().to_string();
    let unit = dto.unit.trim().to_string();
    let existing = medicine::Entity::find()
        .filter(medicine::Column::Name.eq(&name))
        .filter(medicine::Column::Unit.eq(&unit))
        .one(&state.db)
        .await?;
    if existing.is_some() {
        return Err(AppError::BadRequest(
            "Thuốc đã tồn tại trong kho thuốc".into(),
        ));
    }

    let now = Utc::now().fixed_offset();
    let created = medicine::ActiveModel {
        id: Set(Uuid::new_v4()),
        name: Set(name),
        unit: Set(unit),
        unit_price: Set(to_decimal(dto.unit_price)?),
        category: Set(normalize_category(dto.category.as_deref())),
        scientific_name: Set(normalize_category(dto.scientific_name.as_deref())),
        nature_flavor: Set(normalize_category(dto.nature_flavor.as_deref())),
        meridians: Set(normalize_category(dto.meridians.as_deref())),
        min_dose: Set(dto.min_dose.map(to_decimal).transpose()?),
        max_dose: Set(dto.max_dose.map(to_decimal).transpose()?),
        incompatibilities: Set(normalize_category(dto.incompatibilities.as_deref())),
        interactions: Set(normalize_category(dto.interactions.as_deref())),
        cautions: Set(normalize_category(dto.cautions.as_deref())),
        pregnancy_caution: Set(dto.pregnancy_caution.unwrap_or(false)),
        preparation: Set(normalize_category(dto.preparation.as_deref())),
        kind: Set(dto.kind.unwrap_or(MedicineKind::Herb)),
        min_stock: Set(to_decimal(dto.min_stock.unwrap_or(0.0))?),
        created_at: Set(now),
        updated_at: Set(now),
    }
    .insert(&state.db)
    .await?;

    Ok(map_medicine(created))
}

pub async fn find_all(
    state: &AppState,
    query: QueryMedicineDto,
) -> Result<PaginatedResponse<MedicineResponse>, AppError> {
    let pagination = PaginationQuery {
        page: query.page,
        limit: query.limit,
    };
    let page = pagination.page();
    let limit = pagination.limit();
    let condition = build_where(&query);

    let paginator = medicine::Entity::find()
        .filter(condition)
        .order_by_asc(medicine::Column::Name)
        .order_by_asc(medicine::Column::Id)
        .paginate(&state.db, limit);
    let total = paginator.num_items().await?;
    let rows = paginator.fetch_page(page.saturating_sub(1)).await?;

    Ok(PaginatedResponse {
        data: rows.into_iter().map(map_medicine).collect(),
        meta: build_paginated_meta(page, limit, total),
    })
}

pub async fn find_one(state: &AppState, id: Uuid) -> Result<MedicineResponse, AppError> {
    let row = medicine::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound("Không tìm thấy thuốc".into()))?;
    Ok(map_medicine(row))
}

async fn assert_no_stock_lots(state: &AppState, medicine_id: Uuid, message: &str) -> Result<(), AppError> {
    let count = stock_lot::Entity::find()
        .filter(stock_lot::Column::MedicineId.eq(medicine_id))
        .count(&state.db)
        .await?;
    if count > 0 {
        return Err(AppError::BadRequest(message.into()));
    }
    Ok(())
}

pub async fn update(
    state: &AppState,
    id: Uuid,
    dto: UpdateMedicineDto,
) -> Result<MedicineResponse, AppError> {
    let current = medicine::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound("Không tìm thấy thuốc".into()))?;

    let min_dose = dto.min_dose.or_else(|| current.min_dose.map(from_decimal));
    let max_dose = dto.max_dose.or_else(|| current.max_dose.map(from_decimal));
    if !is_dose_range_valid(min_dose, max_dose) {
        return Err(AppError::BadRequest(
            "Liều min không được lớn hơn liều max".into(),
        ));
    }
    if let Some(ref unit) = dto.unit {
        if unit.trim() != current.unit {
            assert_no_stock_lots(state, id, "Mặt hàng đã nhập kho, không đổi được đơn vị").await?;
        }
    }

    let mut active: medicine::ActiveModel = current.into();
    if let Some(name) = dto.name {
        active.name = Set(name.trim().to_string());
    }
    if let Some(unit) = dto.unit {
        active.unit = Set(unit.trim().to_string());
    }
    if let Some(unit_price) = dto.unit_price {
        active.unit_price = Set(to_decimal(unit_price)?);
    }
    if dto.category.is_some() {
        active.category = Set(normalize_category(dto.category.as_deref()));
    }
    if dto.scientific_name.is_some() {
        active.scientific_name = Set(normalize_category(dto.scientific_name.as_deref()));
    }
    if dto.nature_flavor.is_some() {
        active.nature_flavor = Set(normalize_category(dto.nature_flavor.as_deref()));
    }
    if dto.meridians.is_some() {
        active.meridians = Set(normalize_category(dto.meridians.as_deref()));
    }
    if let Some(min_dose) = dto.min_dose {
        active.min_dose = Set(Some(to_decimal(min_dose)?));
    }
    if let Some(max_dose) = dto.max_dose {
        active.max_dose = Set(Some(to_decimal(max_dose)?));
    }
    if dto.incompatibilities.is_some() {
        active.incompatibilities = Set(normalize_category(dto.incompatibilities.as_deref()));
    }
    if dto.interactions.is_some() {
        active.interactions = Set(normalize_category(dto.interactions.as_deref()));
    }
    if dto.cautions.is_some() {
        active.cautions = Set(normalize_category(dto.cautions.as_deref()));
    }
    if let Some(pregnancy_caution) = dto.pregnancy_caution {
        active.pregnancy_caution = Set(pregnancy_caution);
    }
    if dto.preparation.is_some() {
        active.preparation = Set(normalize_category(dto.preparation.as_deref()));
    }
    if let Some(kind) = dto.kind {
        active.kind = Set(kind);
    }
    if let Some(min_stock) = dto.min_stock {
        active.min_stock = Set(to_decimal(min_stock)?);
    }
    active.updated_at = Set(Utc::now().fixed_offset());
    let updated = active.update(&state.db).await?;
    Ok(map_medicine(updated))
}

pub async fn remove(state: &AppState, id: Uuid) -> Result<(), AppError> {
    find_one(state, id).await?;
    assert_no_stock_lots(state, id, "Mặt hàng đã nhập kho, không xoá được").await?;
    medicine::Entity::delete_by_id(id).exec(&state.db).await?;
    Ok(())
}

pub async fn import_many(
    state: &AppState,
    dto: ImportMedicinesDto,
) -> Result<ImportMedicinesResponse, AppError> {
    let mut created = 0u64;
    let mut skipped = 0u64;
    let mut errors = Vec::new();
    let mut seen = std::collections::HashSet::new();

    for (i, item) in dto.items.into_iter().enumerate() {
        let row = i + 1;
        let name = item.name.trim().to_string();
        let unit = item.unit.trim().to_string();
        let batch_key = format!("{}|{}|{}", name.to_lowercase(), unit.to_lowercase(), item.unit_price);
        if !seen.insert(batch_key) {
            skipped += 1;
            errors.push(ImportError {
                row,
                message: format!("Trùng tên + đơn vị trong file: \"{name}\" ({unit}) ({})", item.unit_price),
            });
            continue;
        }
        if !is_dose_range_valid(item.min_dose, item.max_dose) {
            skipped += 1;
            errors.push(ImportError {
                row,
                message: format!("Liều min lớn hơn liều max: \"{name}\""),
            });
            continue;
        }
        match create(state, item).await {
            Ok(_) => created += 1,
            Err(AppError::BadRequest(message)) => {
                skipped += 1;
                errors.push(ImportError { row, message });
            }
            Err(err) => return Err(err),
        }
    }

    Ok(ImportMedicinesResponse {
        created,
        skipped,
        errors,
    })
}
