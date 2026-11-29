# Publisher

## Editar novelas y capítulos

Cada novela tiene una carpeta en `src/content/novelas/`. Dentro, `novela.md`
define el título (`title`), la sinopsis (`summary`) y la posición en el catálogo
(`order`). La portada correspondiente va en `public/portadas/<novela>.webp`.

Cada capítulo es un archivo en `capitulos/` dentro de esa carpeta. Escribe el
título y la posición del capítulo en el encabezado, y el texto en Markdown
debajo del segundo `---`.

```markdown
---
title: "La luz encendida"
order: 1
---

El autobús la dejó en la curva.
```

Usa números enteros positivos para `order`. El nombre de la carpeta de la
novela y el nombre del archivo del capítulo forman la URL y la clave del
avance guardado. Mantenlos al editar un capítulo ya publicado.

Ejecuta `npm run dev` para revisar los cambios y `npm run build` para generar
el sitio estático.

## Plantilla de Astro

```sh
npm create astro@latest -- --template minimal
```

> 🧑‍🚀 **Seasoned astronaut?** Delete this file. Have fun!

## 🚀 Project Structure

Inside of your Astro project, you'll see the following folders and files:

```text
/
├── public/
├── src/
│   └── pages/
│       └── index.astro
└── package.json
```

Astro looks for `.astro` or `.md` files in the `src/pages/` directory. Each page is exposed as a route based on its file name.

There's nothing special about `src/components/`, but that's where we like to put any Astro/React/Vue/Svelte/Preact components.

Any static assets, like images, can be placed in the `public/` directory.

## 🧞 Commands

All commands are run from the root of the project, from a terminal:

| Command                   | Action                                           |
| :------------------------ | :----------------------------------------------- |
| `npm install`             | Installs dependencies                            |
| `npm run dev`             | Starts local dev server at `localhost:4321`      |
| `npm run build`           | Build your production site to `./dist/`          |
| `npm run preview`         | Preview your build locally, before deploying     |
| `npm run astro ...`       | Run CLI commands like `astro add`, `astro check` |
| `npm run astro -- --help` | Get help using the Astro CLI                     |

## 👀 Want to learn more?

Feel free to check [our documentation](https://docs.astro.build) or jump into our [Discord server](https://astro.build/chat).
