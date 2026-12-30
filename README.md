# VCBECOM API

axum + SeaORM (Postgres / Supabase). Cookie JWT, CSRF double-submit. Port `3004`.

```bash
cp .env.example .env   # set DATABASE_URL
docker compose up -d postgres
cargo run -p migration -- up
cargo run
```

Same Supabase project, one schema per app: set `DATABASE_SCHEMA=vcb-ecommerce` and/or Prisma-style `?schema=vcb-ecommerce` on `DATABASE_URL`. The API sets Postgres `search_path` (sqlx ignores `?schema=`). `DATABASE_SCHEMA` wins if both are set.

Public: `GET /catalog/products`, `GET /articles`. Auth: `POST /auth/login` → HttpOnly cookies, JSON `{ user }` only.

Media (staff, `media:write`): `POST /media` multipart `file` + `folder` (`products` | `articles` | `files` | `misc`) → `{ key, contentType, size, publicUrl }`. `DELETE /media` `{ key }`. Files go to R2 bucket `vcb-ecommerce`. `publicUrl` is `null` until `R2_PUBLIC_BASE_URL` is set (custom domain / r2.dev).
