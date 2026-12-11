import {
  isStaleWrite,
  parseStoredSale,
  type StoredSale,
  saleStorageKey,
  serializeSale,
  storedSaleId,
} from "./sale-store";

/** Carrito guardado del negocio en `localStorage`. */
export type SalePersistence = {
  read: () => StoredSale;
  write: (sale: StoredSale) => StoredSale;
  onExternalChange: (listener: (sale: StoredSale) => void) => void;
};

const newId = () => crypto.randomUUID();

function readKey(key: string): string | null {
  try {
    return localStorage.getItem(key);
  } catch {
    return null;
  }
}

function writeKey(key: string, value: string): void {
  try {
    localStorage.setItem(key, value);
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
    read: () => parseStoredSale(readKey(key), newId),
    write: (sale) => {
      const raw = readKey(key);
      if (isStaleWrite(sale, storedSaleId(raw))) return parseStoredSale(raw, newId);
      writeKey(key, serializeSale(sale));
      return sale;
    },
    onExternalChange: (listener) => {
      window.addEventListener("storage", (event) => {
        if (event.key === key) listener(parseStoredSale(event.newValue, newId));
      });
    },
  };
}
