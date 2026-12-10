import { expectStatus, type ProbeApi, textAt } from "./api";

/** Crea un producto de prueba con stock 5 y le resta 1: los dos dispositivos deben recibir `stock.moved`. */
export async function moveStock(owner: ProbeApi): Promise<void> {
  const product = await owner.request("POST", "/products", { name: `Sonda ${Date.now()}`, price_usd: 1, stock: 5 });
  expectStatus("Producto de prueba", product, 201);
  const path = `/products/${textAt(product.body, "id")}/stock`;
  expectStatus("Ajuste de stock", await owner.request("PATCH", path, { delta: -1, reason: "Sonda" }), 200);
}
