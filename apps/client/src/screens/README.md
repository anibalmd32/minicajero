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

- **Listas:** `createList` coordina las cargas. `list.reload()` nunca pisa la búsqueda ni el cambio de página en
  curso, junta los avisos seguidos en una sola recarga y su promesa se cumple cuando la lista ya está al día. No
  escribas recargas propias ni una petición por evento.
- **Filtros:** toda búsqueda y todo filtro pasan por `list.goTo(0)`. La búsqueda espera 250 ms (`ui/debounce.ts`);
  Enter la aplica ya. Los filtros se guardan en la URL con `replaceUrlParams` (`ui/url-state.ts`).
- **Estado vacío:** distingue «aún no hay» (botón para crear) de «ningún resultado» (botón «Quitar filtros»). Los
  textos van en `[data-empty-title]` y `[data-empty-text]` de `ListView.astro`.
- **Tiempo real:**
  - Toda pantalla recarga sus datos con `onResync` y con `data.imported`.
  - Una fila visible que cambia se vuelve a leer o se corrige en su sitio (`list.replace`), sin mover el
    desplazamiento. `replaceKeyed` conserva el foco de los botones `[data-accion]`; el resto del foco se pierde.
  - Con una carga en curso (`list.isLoading()`), la respuesta puede ser anterior al evento: además de aplicarlo,
    llama a `list.reload()`. Sin esto la fila queda con el dato viejo hasta el siguiente cambio.
  - Un alta, una baja o un cambio fuera de la página visible recargan la página en silencio (`list.reload()`),
    que respeta filtros y paginación.
  - Los manejadores son idempotentes: aplicar dos veces el mismo evento deja la pantalla igual. Usa el valor que
    trae el evento (`stock_after`, el saldo), nunca una suma sobre lo que hay en pantalla.
  - Una ráfaga no puede costar una petición ni un redibujado completo por evento: al reconectar tras horas sin
    conexión llegan cientos. Junta los eventos (`requestAnimationFrame`) e inserta solo lo nuevo. Las listas que
    crecen en vivo tienen tope.
  - Un aviso (`showToast`) reemplaza al anterior del mismo tipo: si pueden llegar varios a la vez, júntalos en uno.
  - Un modal abierto sobre un registro que cambia en otro dispositivo muestra un aviso y no toca lo escrito. Si el
    registro se borró, desactiva «Guardar». Mientras se guarda, el aviso se calla, pero el dato nuevo se anota: si
    el guardado falla, el modal ya valida contra él.
- **Modales:** mientras `bindForm` guarda, el modal no se cierra con Esc, el fondo ni «Cancelar». No guardes el
  resultado de una petición en un modal que el usuario pudo cambiar por otro.
- **Guardar solo lo cambiado:** un formulario que carga sus valores del servidor envía solo los campos que el
  usuario cambió, y no se puede guardar antes de la primera carga. Un campo vacío que no llegó a cargar borraría el
  dato.
- **Números escritos a mano:** un texto como `1.050` es ambiguo (miles o decimales): `isAmbiguousThousands` de
  `ui/number-input.ts` lo rechaza con una explicación. Una tasa o un precio muy distinto del vigente pide
  confirmación.
- **Lector de códigos:** escribe donde está el foco y termina con Enter. Tras encontrar un producto, el foco vuelve
  al campo de búsqueda con su texto seleccionado; nunca a un botón ni a un campo de cantidad.
- **Fechas y horas:** `ui/date-format.ts` y `ui/business-day.ts`. Todo se muestra en la hora de Venezuela, la del
  servidor, esté donde esté el dispositivo.
- **Página en caché del navegador:** al volver con «Atrás» la página puede salir de la caché tal como quedó. La
  conexión en vivo se cierra al salir y reconecta al volver; los datos se ponen al día con los eventos pendientes.
- **Formularios:** `method="post"`, un hueco `[data-form-error]`, un `[data-error-for="<campo>"]` por campo e ids
  únicos en la página. `form.reset()` al abrir el modal.
- **Enlaces entre pantallas:** `ui/links.ts`.
- **Escritorio y móvil:** tabla desde `md`; en móvil, tarjetas compactas con lo esencial.
