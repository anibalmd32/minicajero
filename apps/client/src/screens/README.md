# Pantallas

Cada pantalla vive en `screens/<pantalla>/` y su página en `pages/<pantalla>.astro`. La página solo compone el
marcado y carga `screens/<pantalla>/index.ts`. La pantalla de referencia es `clientes/`: las demás copian su forma.

## Archivos de una pantalla

| Archivo                 | Qué hace                                                                                                    |
| ----------------------- | ----------------------------------------------------------------------------------------------------------- |
| `index.ts`              | Entrada. Busca los elementos, crea los módulos y los conecta. Sin lógica propia.                            |
| `elements.ts`           | Todos los elementos que usa el script, con `requiredElement` de `ui/dom.ts`. Si falta uno, falla al cargar. |
| `*.astro`               | Marcado: lista, modales y plantillas (`<template>`) de filas y tarjetas.                                    |
| `<recurso>-list.ts`     | `createList` de `ui/list.ts` con la página visible guardada para editar filas sin recargar.                 |
| `<recurso>-row.ts`      | Rellena una fila o tarjeta desde su plantilla con `textContent`. Nunca `innerHTML`.                         |
| `<recurso>-filters*.ts` | Filtros: la parte pura (leer la URL, textos del vacío) y la que conecta los controles.                      |
| `<recurso>-form.ts`     | Modal de alta y edición con `bindForm`.                                                                     |
| `<recurso>-removal.ts`  | Borrado con `confirmAction` y `withBusyButton`.                                                             |
| `<recurso>-live.ts`     | Lógica pura de tiempo real: qué hace cada evento. Con tests.                                                |
| `<recurso>-realtime.ts` | Suscripción a `onEvent` y `onResync`; aplica lo que decide `*-live.ts`.                                     |
| `*.test.ts`             | Tests de la lógica pura, junto a su módulo.                                                                 |

## Reglas

- **Filtros:** toda búsqueda y todo filtro pasan por `list.goTo(0)`. La búsqueda espera 250 ms (`ui/debounce.ts`);
  Enter la aplica ya. Los filtros se guardan en la URL con `replaceUrlParams` (`ui/url-state.ts`).
- **Estado vacío:** distingue «aún no hay» (botón para crear) de «ningún resultado» (botón «Quitar filtros»). Los
  textos van en `[data-empty-title]` y `[data-empty-text]` de `ListView.astro`.
- **Tiempo real:**
  - Toda pantalla recarga sus datos con `onResync` y con `data.imported`.
  - Una fila visible que cambia se vuelve a leer o se corrige en su sitio (`list.replace`), sin mover el
    desplazamiento ni el foco.
  - Un alta, una baja o un cambio fuera de la página visible recargan la página en silencio (`list.reload()`),
    que respeta filtros y paginación.
  - Los manejadores son idempotentes: aplicar dos veces el mismo evento deja la pantalla igual.
  - Un modal abierto sobre un registro que cambia en otro dispositivo muestra un aviso y no toca lo escrito. Si el
    registro se borró, desactiva «Guardar». Mientras se guarda, el aviso se calla: el evento es el propio cambio.
- **Formularios:** `method="post"`, un hueco `[data-form-error]`, un `[data-error-for="<campo>"]` por campo e ids
  únicos en la página. `form.reset()` al abrir el modal.
- **Enlaces entre pantallas:** `ui/links.ts`.
- **Escritorio y móvil:** tabla desde `md`; en móvil, tarjetas compactas con lo esencial.
