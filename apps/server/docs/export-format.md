# Formato de exportación de MiniCajero (versión 1)

`GET /api/v1/export` devuelve un archivo JSON adjunto (`Content-Disposition: attachment`) llamado
`minicajero-<negocio>-<AAAA-MM-DD>.json`. El nombre del negocio va en minúsculas ASCII con guiones y la fecha es
el día local del negocio. Cada negocio puede exportar una vez por minuto (429 con `Retry-After` si no).

El archivo se lee en una sola foto coherente de la base y se envía en flujo. Si la lectura falla a mitad, el
archivo queda incompleto y no es un JSON válido: hay que repetir la descarga.

## Estructura

```json
{
  "format": "minicajero-export",
  "version": 1,
  "exported_at": "2026-12-10T15:00:00Z",
  "business": { ... },
  "customers": [ ... ],
  "products": [ ... ],
  "invoices": [ ... ],
  "payments": [ ... ],
  "stock_movements": [ ... ]
}
```

- Los identificadores son UUID en texto.
- Las fechas son instantes con zona (`2026-12-10T15:00:00.123456+00:00`).
- Los montos son enteros: `*_usd_cents` en centavos de USD y `*_bs_cents` en céntimos de Bs.
- `rate` es la tasa Bs por USD (hasta 4 decimales) y `tax_percent` el IVA en % (hasta 2 decimales).
- No se exportan usuarios, dispositivos, sesiones, claves, hashes, correos ni las claves internas de búsqueda.
  `device_id` identifica el dispositivo que hizo cada operación.

### `business`

`id`, `name`, `rif`, `address`, `phone`, `tax_percent`, `display_currency` (`USD` o `VES`), `rate_mode`
(`auto` o `manual`), `low_stock_threshold`, `timezone`, `created_at`.

### `customers` (del más antiguo al más reciente)

`id`, `first_name`, `last_name`, `doc_type` (`V`, `E`, `J`), `doc_number`, `phone`, `created_at`, `updated_at`.

### `products` (del más antiguo al más reciente)

`id`, `code`, `name`, `price_usd_cents`, `stock`, `active`, `created_at`, `updated_at`.

### `invoices` (por número)

`id`, `number`, `customer_id`, `status` (`paid`, `pending`, `void`), `payment_type` (`cash`, `credit`), `rate`,
`tax_percent`, `subtotal_usd_cents`, `tax_usd_cents`, `total_usd_cents`, `subtotal_bs_cents`, `tax_bs_cents`,
`total_bs_cents`, `notes`, `device_id`, `created_at`, `voided_at`, `void_reason` y `items`.

Cada elemento de `items` (en orden de `line_number`): `id`, `line_number`, `product_id`, `product_name`,
`quantity`, `unit_price_usd_cents`, `unit_price_bs_cents`, `line_total_usd_cents`, `line_total_bs_cents`.

Los montos de la factura son el snapshot del momento de la venta: no se recalculan.

### `payments` (del más antiguo al más reciente)

`id`, `invoice_id`, `amount_usd_cents`, `amount_bs_cents`, `currency` (`USD` o `VES`), `rate`, `notes`,
`device_id`, `created_at`.

### `stock_movements` (del más antiguo al más reciente)

`id`, `product_id`, `delta`, `stock_after`, `reason` (`sale`, `void`, `adjustment`, `initial`, `import`), `note`,
`invoice_id`, `device_id`, `created_at`.

## Cambios de versión

Un campo nuevo no cambia la versión. Quitar o cambiar el significado de un campo sube `version`.
