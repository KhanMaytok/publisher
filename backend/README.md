# Publisher backend

Backend del sitio de publicación: Laravel for Rust + Inertia + Vue 3, con PostgreSQL.

## Requisitos

- Rust (edición 2024, según `rust-version` en `Cargo.toml`)
- Node.js `^22.18 || ^24.11 || >=26`
- PostgreSQL

## Desarrollo local

```sh
cp .env.example .env
cargo run -- key:generate
# Ajusta DATABASE_URL en .env a tu PostgreSQL local.
cargo run -- migrate
cargo run -- db:seed
npm install
npm run build        # o `npm run dev` para Vite en caliente
cargo run
```

La aplicación queda en `http://localhost:8000`. El panel está en `/login`, con la cuenta sembrada `ADMIN_EMAIL` / `ADMIN_PASSWORD` (por defecto `admin@example.com` / `password`; cámbiala).

## Pruebas y verificación

```sh
cargo test
cargo clippy --all-targets
npm run types:check
npm run check
```

## Docker

```sh
APP_KEY=base64:... docker compose up --build
```

El `docker-compose.yml` levanta PostgreSQL y el backend en el puerto `8000`. Al arrancar corre las migraciones y el seeder. Los archivos subidos viven en el volumen `storage` (`/app/storage`); las portadas sembradas están en `public/portadas`.

## Despliegue en un VPS / CapRover

1. Crea la app en CapRover y un servicio PostgreSQL (add-on o contenedor).
2. Configura las variables de entorno de la app: `APP_NAME=Publisher`, `APP_ENV=production`, `APP_DEBUG=false`, `APP_URL=https://tu-dominio`, `APP_KEY`, `DATABASE_URL`, `ADMIN_EMAIL`, `ADMIN_PASSWORD`, `SERVER_HOST=0.0.0.0`.
3. Configura los directorios persistentes: `/app/storage` (portadas subidas y sesiones de archivo).
4. CapRover construye el `Dockerfile`; expone el puerto `8000`.
5. Activa HTTPS en CapRover y ejecuta las migraciones (`./backend migrate --force`) si no usas el entrypoint de Docker.

Genera `APP_KEY` con `cargo run -- key:generate --show` o `openssl rand -base64 32` y el prefijo `base64:`.
