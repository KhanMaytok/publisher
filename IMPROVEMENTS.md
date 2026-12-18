# Mejoras pendientes

Estado: el sitio ya corre en producción (CapRover, app `publisher`) con Laravel for Rust,
Inertia + Vue 3 y PostgreSQL. El proyecto Astro original fue retirado; el contenido
editorial se conserva en `src/content/`.

Nada de esta lista está implementado salvo lo marcado como hecho. Está ordenado por
impacto y riesgo.

## 1. Continuidad de datos (prioridad alta)

- **Backups de la base de datos y del volumen de portadas.** Hoy no hay ninguno
  configurado: un error humano o un fallo del servidor se llevaría todo. Propuesta:
  `pg_dump` programado (cron o job de CapRover) + backup del volumen `publisher-storage`,
  con una prueba de restauración periódica.
- **Resguardar `APP_KEY`** en un lugar seguro. Si se pierde, se rompen las sesiones y los
  datos cifrados.
- **Rotar la contraseña del admin** (la generada quedó en el chat) y, si se quiere,
  añadir un formulario para cambiarla desde el panel.

## 2. Seguridad y producción

- **Cookies de sesión con `secure`/`SameSite` explícitos**, ahora que todo va por HTTPS.
- **Acotar `trust_proxies(["*"])`** a la red interna de Docker en lugar de confiar en
  cualquier proxy (ver nota: el login tras el proxy ya está resuelto, commit `afdf8d0`).
- **HSTS** en el proxy de CapRover (el force SSL ya está activo).
- **Healthcheck** usando la ruta `/up` que ya expone la app, para que CapRover reinicie
  un contenedor colgado.
- **Un entorno de staging** en CapRover (otra app contra otra base) para probar antes de
  tocar producción.
- **Rate limiting general** en rutas públicas, además del ya existente en el login.

## 3. CI y calidad

- **GitHub Actions**: `cargo test`, `cargo clippy`, `npm run check`,
  `npm run types:check` y `npm run build` en cada push.
- **Más pruebas**: throttling del login, unicidad de slug al editar, límites de la
  portada (dimensiones enormes, tamaño), y un e2e de navegador para login + subida de
  portada.
- **Actualizar dependencias**: `npm audit` reporta 1 vulnerabilidad moderada en el
  frontend.

## 4. Build y despliegue

- ~~**Build más rápido**: cada despliegue recompila todas las dependencias Rust (~3 min).
  Con `cargo-chef` o una capa de dependencias se reduciría bastante.~~ (hecho: cargo-chef)
- ~~**Recortar la imagen**: `image` entra con todos los formatos (AVIF, EXR, TIFF...);
  activando solo jpeg/png/gif/webp/bmp baja el tamaño del binario y el tiempo de build.~~
  (hecho: solo jpeg/png/gif/webp/bmp)
- **Separar migración y seed del arranque**: hoy el entrypoint migra y siembra en cada
  boot. Es idempotente, pero el seed podría ser opt-in (`SEED_ON_BOOT`) y la contraseña
  del admin no se actualiza si el usuario ya existe.
- **Perfil de release más agresivo** (LTO, strip) si importa el tamaño de la imagen.

## 5. SEO y sitio público

- ~~**Metadatos**: falta `meta description`, Open Graph/Twitter (`og:image` con la
  portada) y canonical.~~ (hecho: defaults en `app.rs` + por página en los handlers)
- ~~**`sitemap.xml` y feed RSS/Atom** de novelas y capítulos.~~ (hecho: `/sitemap.xml` y
  `/feed.xml`)
- ~~**Enlace "capítulo anterior"** además del siguiente, y un "continuar leyendo" en el
  catálogo usando el progreso de localStorage.~~ (hecho)
- ~~**Página 404 con enlace al catálogo** (hoy muestra solo el número y el mensaje).~~
  (hecho)

## 6. Admin (usabilidad)

- ~~**Slug automático** a partir del título (editable), con vista previa.~~ (hecho)
- ~~**Reordenar capítulos** (subir/bajar o drag & drop) y acciones masivas
  publicar/despublicar.~~ (hecho: subir/bajar + publicar/despublicar masivo)
- **Vista previa de borradores**: hoy una novela o capítulo sin publicar da 404
  también para el admin.
- **Paginación y búsqueda** en las listas.
- **Editor Markdown con vista previa** en lugar de solo textarea.

## 7. Rendimiento

- ~~El catálogo hace **una consulta de conteo por novela** (N+1). Con 7 novelas es
  irrelevante; con cientos conviene una consulta agrupada.~~ (hecho: una consulta de
  capítulos agrupada en memoria)
- Cache fuerte de assets estáticos (los activos con hash ya se pueden cachear).

## 8. Limpieza

- ~~Retirar el proyecto Astro~~ (hecho).
- Revisar `.impeccable/` y los artefactos de diseño que ya no aportan.

## Recomendación

Si hay que elegir tres: **backups**, **CI** y **rotar la contraseña del admin +
cookies seguras**. Son las que protegen lo que ya está en producción.
