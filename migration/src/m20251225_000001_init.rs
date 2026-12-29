use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        db.execute_unprepared(
            r#"
CREATE TYPE staff_role AS ENUM (
  'ADMIN', 'DOCTOR', 'ASSISTANT', 'STAFF', 'MANAGER', 'ADVISOR', 'PHARMACIST', 'ACCOUNTANT'
);
CREATE TYPE medicine_kind AS ENUM ('HERB', 'MATERIAL', 'PRODUCT', 'SUPPLY');
CREATE TYPE product_availability AS ENUM ('InStock', 'OutOfStock', 'PreOrder');

CREATE TABLE roles (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  name VARCHAR(100) NOT NULL UNIQUE,
  description VARCHAR(500),
  type staff_role NOT NULL,
  is_system BOOLEAN NOT NULL DEFAULT false,
  dashboard_widgets JSONB NOT NULL DEFAULT '[]'::jsonb,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX idx_roles_type ON roles (type);

CREATE TABLE role_permissions (
  role_id UUID NOT NULL REFERENCES roles(id) ON DELETE CASCADE,
  permission_code VARCHAR(64) NOT NULL,
  PRIMARY KEY (role_id, permission_code)
);
CREATE INDEX idx_role_permissions_code ON role_permissions (permission_code);

CREATE TABLE staff (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  email TEXT NOT NULL UNIQUE,
  password_hash TEXT NOT NULL,
  full_name TEXT NOT NULL,
  role_id UUID NOT NULL REFERENCES roles(id) ON DELETE RESTRICT,
  is_active BOOLEAN NOT NULL DEFAULT true,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX idx_staff_role_id ON staff (role_id);

CREATE TABLE staff_permissions (
  staff_id UUID NOT NULL REFERENCES staff(id) ON DELETE CASCADE,
  permission_code VARCHAR(64) NOT NULL,
  PRIMARY KEY (staff_id, permission_code)
);

CREATE TABLE clinics (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  code TEXT NOT NULL UNIQUE,
  name TEXT NOT NULL,
  address TEXT,
  is_active BOOLEAN NOT NULL DEFAULT true,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE staff_clinics (
  staff_id UUID NOT NULL REFERENCES staff(id) ON DELETE CASCADE,
  clinic_id UUID NOT NULL REFERENCES clinics(id) ON DELETE CASCADE,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  PRIMARY KEY (staff_id, clinic_id)
);

CREATE TABLE refresh_tokens (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  token_hash TEXT NOT NULL UNIQUE,
  staff_id UUID NOT NULL REFERENCES staff(id) ON DELETE CASCADE,
  expires_at TIMESTAMPTZ NOT NULL,
  revoked_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX idx_refresh_tokens_staff ON refresh_tokens (staff_id);

CREATE TABLE medicines (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  name TEXT NOT NULL,
  unit TEXT NOT NULL,
  unit_price NUMERIC(12, 2) NOT NULL,
  category TEXT,
  scientific_name TEXT,
  nature_flavor TEXT,
  meridians TEXT,
  min_dose NUMERIC(10, 2),
  max_dose NUMERIC(10, 2),
  incompatibilities TEXT,
  interactions TEXT,
  cautions TEXT,
  pregnancy_caution BOOLEAN NOT NULL DEFAULT false,
  preparation TEXT,
  kind medicine_kind NOT NULL DEFAULT 'HERB',
  min_stock NUMERIC(12, 3) NOT NULL DEFAULT 0,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX idx_medicines_name ON medicines (name);
CREATE INDEX idx_medicines_unit ON medicines (unit);

CREATE TABLE stock_lots (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  medicine_id UUID NOT NULL REFERENCES medicines(id) ON DELETE RESTRICT,
  remaining_quantity NUMERIC(12, 3) NOT NULL DEFAULT 0,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX idx_stock_lots_medicine ON stock_lots (medicine_id);

CREATE TABLE categories (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  slug TEXT NOT NULL UNIQUE,
  name TEXT NOT NULL,
  description TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE products (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  slug TEXT NOT NULL UNIQUE,
  name TEXT NOT NULL,
  short_description TEXT NOT NULL,
  description TEXT NOT NULL,
  price BIGINT NOT NULL,
  compare_at_price BIGINT,
  currency VARCHAR(3) NOT NULL DEFAULT 'VND',
  sku TEXT NOT NULL UNIQUE,
  brand TEXT NOT NULL,
  availability product_availability NOT NULL DEFAULT 'InStock',
  category_id UUID NOT NULL REFERENCES categories(id) ON DELETE RESTRICT,
  specs JSONB NOT NULL DEFAULT '[]'::jsonb,
  benefits JSONB NOT NULL DEFAULT '[]'::jsonb,
  usage JSONB NOT NULL DEFAULT '[]'::jsonb,
  faqs JSONB NOT NULL DEFAULT '[]'::jsonb,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX idx_products_category ON products (category_id);

CREATE TABLE articles (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  slug TEXT NOT NULL UNIQUE,
  title TEXT NOT NULL,
  description TEXT NOT NULL,
  author TEXT NOT NULL,
  date_published DATE NOT NULL,
  date_modified DATE NOT NULL,
  sections JSONB NOT NULL DEFAULT '[]'::jsonb,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
"#,
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        db.execute_unprepared(
            r#"
DROP TABLE IF EXISTS articles;
DROP TABLE IF EXISTS products;
DROP TABLE IF EXISTS categories;
DROP TABLE IF EXISTS stock_lots;
DROP TABLE IF EXISTS medicines;
DROP TABLE IF EXISTS refresh_tokens;
DROP TABLE IF EXISTS staff_clinics;
DROP TABLE IF EXISTS clinics;
DROP TABLE IF EXISTS staff_permissions;
DROP TABLE IF EXISTS staff;
DROP TABLE IF EXISTS role_permissions;
DROP TABLE IF EXISTS roles;
DROP TYPE IF EXISTS product_availability;
DROP TYPE IF EXISTS medicine_kind;
DROP TYPE IF EXISTS staff_role;
"#,
        )
        .await?;
        Ok(())
    }
}
