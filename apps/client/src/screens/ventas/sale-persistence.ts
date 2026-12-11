import { parseStoredSale, type StoredSale, saleStorageKey, serializeSale } from "./sale-store";

/** Carrito guardado del negocio en `localStorage`. */
export type SalePersistence = {
  read: () => StoredSale;
  write: (sale: StoredSale) => void;
  onExternalChange: (listener: (sale: StoredSale) => void) => void;
};

function readKey(key: string): string | null {
  try {
    return localStorage.getItem(key);
  } catch {
    return null;
  }
}

function writeKey(key: string, value: string | null): void {
  try {
    if (value === null) localStorage.removeItem(key);
    else localStorage.setItem(key, value);
  } catch {
    return;
  }
}

/**
 * Guarda el carrito por negocio: sobrevive a una recarga y a quedarse sin conexión. Otra pestaña del mismo
 * navegador comparte el carrito y se entera de sus cambios.
 */
export function createSalePersistence(businessId: string): SalePersistence {
  const key = saleStorageKey(businessId);
  return {
    read: () => parseStoredSale(readKey(key)),
    write: (sale) => writeKey(key, serializeSale(sale)),
    onExternalChange: (listener) => {
      window.addEventListener("storage", (event) => {
        if (event.key === key) listener(parseStoredSale(event.newValue));
      });
    },
  };
}
