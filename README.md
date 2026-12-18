# Publisher

Sitio de autopublicación de novelas. La aplicación vive en `backend/`: un backend
Laravel for Rust (PostgreSQL) con frontend Inertia + Vue 3 que sirve el sitio público
y el panel de administración.

- `backend/` — aplicación completa. Instrucciones en `backend/README.md`.
- `src/content/` — novelas originales en Markdown (fuente editorial; el contenido ya
  está cargado en el seeder del backend).
- `DESIGN.md`, `PRODUCT.md` — decisiones de diseño y producto del sitio editorial.
- `IMPROVEMENTS.md` — mejoras pendientes propuestas.

## Desarrollo

```sh
cd backend
npm install
npm run build      # o `npm run dev` para Vite en caliente
cargo run
```

La app queda en `http://localhost:8000` y el panel en `/login`.
