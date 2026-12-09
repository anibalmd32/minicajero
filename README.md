# MiniCajero

Aplicación de facturación para negocios pequeños en Venezuela: ventas en dólares y bolívares, fiado con abonos, inventario y facturas imprimibles. Sin validez fiscal.

La versión 2 está en construcción: un servidor central y un cliente único para web, Windows y Android. La versión 1.x (app local de un solo usuario) sigue en `legacy/` hasta el corte.

## Estructura

```
apps/
  server/          servidor Rocket + PostgreSQL (versión 2)
  client/          cliente Astro + daisyUI, empaquetado con Tauri 2 (versión 2)
crates/            reglas de negocio puras en Rust
tools/
  check-rules/     reglas de tamaño de archivos y funciones, y sin comentarios
infra/             Docker y despliegue
legacy/
  app/             MiniCajero 1.x (Bun + SQLite + Bootstrap)
  installer/       instalador de Windows de la 1.x (Rust)
Cargo.toml         workspace de Rust
package.json       workspace de Bun y scripts de verificación
```

## Requisitos

- [Bun](https://bun.sh) 1.3 o superior.
- Rust estable con `cargo`, `clippy` y `rustfmt`.

## Verificar

```sh
bun install
cd legacy/app && bun install && cd ../..
bun run verify
```

| Script | Qué revisa |
|---|---|
| `bun run verify` | Todo lo siguiente, en orden |
| `bun run verify:tools` | Tipos, Biome y tests de `tools/check-rules` |
| `bun run verify:legacy` | Tipos, Biome, reglas y tests de la app 1.x |
| `bun run verify:server` | Servidor de la versión 2 |
| `bun run verify:client` | Cliente de la versión 2 |

El instalador de la 1.x se comprueba aparte, desde `legacy/installer`: `cargo clippy --all-targets` y `cargo test`.

## MiniCajero 1.x

- Desarrollo: `cd legacy/app && bun run dev` (puerto 4000).
- Binario de Windows: `cd legacy/app && bun run build`.
- Instalador: `powershell -ExecutionPolicy Bypass -File legacy/installer/build.ps1`.

## Vídeos

- [Recorrido narrado](minicajero-demo.mp4) (3:24): vender de contado y fiado, escanear con el teléfono, cobrar un abono, controlar el inventario, facturas y configuración.
- [Promocional vertical](minicajero-promo-vertical.mp4) (34 s).
