# VCBECOM API

axum + SeaORM (Postgres / Supabase). Cookie JWT, CSRF double-submit. Port `3003`.

```bash
cp .env.example .env   # set DATABASE_URL
docker compose up -d postgres
cargo run -p migration -- up
cargo run
```

Public: `GET /catalog/products`, `GET /articles`. Auth: `POST /auth/login` → HttpOnly cookies, JSON `{ user }` only.

Media (staff, `media:write`): `POST /media` multipart `file` + `folder` (`products` | `articles` | `files` | `misc`) → `{ key, contentType, size, publicUrl }`. `DELETE /media` `{ key }`. Files go to R2 bucket `vcb-ecommerce`. `publicUrl` is `null` until `R2_PUBLIC_BASE_URL` is set (custom domain / r2.dev).
