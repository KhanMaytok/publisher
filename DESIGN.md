---
name: Publisher
description: Identidad editorial para leer novelas por capítulos.
colors:
  ivory: "#F7F3EA"
  ink: "#24211D"
  rust: "#9B3D31"
typography:
  title:
    fontFamily: "Source Serif 4, Georgia, serif"
  body:
    fontFamily: "Source Serif 4, Georgia, serif"
  label:
    fontFamily: "Inter, system-ui, sans-serif"
---

## Overview

Publisher adopta la identidad de una editorial independiente. Las portadas dan carácter al catálogo y el diseño se vuelve más discreto al entrar en un capítulo. Esta guía parte de la dirección aprobada y se validará con las primeras pantallas.

## Colors

El marfil es el fondo y la tinta oscura sostiene el texto. El rojo óxido señala enlaces, acciones y el siguiente capítulo por leer. Los enlaces y los estados de lectura deben poder reconocerse sin depender del color.

## Typography

Source Serif 4 se usa en los títulos de novelas y en el cuerpo de los capítulos. Inter se usa en navegación, cifras de avance y etiquetas de estado.

## Layout

- **Catálogo.** Las portadas son el foco. Se recorren en una fila de desplazamiento manual, sin rotación automática. Cada portada enlaza a la ficha y tiene un foco de teclado visible.
- **Ficha.** El título, el recuento de capítulos leídos y el índice siguen ese orden. Los capítulos se presentan en orden de lectura.
- **Lector.** Una sola columna con un objetivo de unos 65 caracteres por línea en escritorio y márgenes cómodos en móvil. La navegación vuelve a cobrar presencia al terminar el capítulo.

## Components

- **Marcapáginas.** Una pequeña marca en rojo óxido, junto a una etiqueta que identifica el primer capítulo pendiente en el índice.
- **Avance.** Un recuento textual de los capítulos leídos sobre los publicados y una etiqueta «Leído» en cada fila que corresponda.
- **Fin de capítulo.** Al llegar al final se guarda el estado de lectura en el navegador. El enlace al siguiente capítulo aparece al pie del texto. En el último capítulo publicado, el enlace vuelve a la ficha.
