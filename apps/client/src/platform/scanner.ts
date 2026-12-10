/** Lee un código QR con la cámara. El escáner de Android llega con T-061; hasta entonces no está disponible. */
export async function scanQrCode(): Promise<string> {
  throw new Error("El escáner aún no está disponible");
}
