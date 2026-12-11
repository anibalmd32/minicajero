const PACKAGE_NAME = "com.minicajero.app";
const FINGERPRINT = /^([0-9A-F]{2}:){31}[0-9A-F]{2}$/;

/** Huellas SHA-256 de los certificados de firma (`ANDROID_CERT_SHA256`, separadas por comas). Lanza si alguna no lo es. */
export function certFingerprints(value: string | undefined): string[] {
  const fingerprints = (value ?? "")
    .split(",")
    .map((item) => item.trim().toUpperCase())
    .filter(Boolean);
  const invalid = fingerprints.find((item) => !FINGERPRINT.test(item));
  if (invalid) throw new Error(`ANDROID_CERT_SHA256 no es una huella SHA-256 válida: ${invalid}`);
  return fingerprints;
}

/** Contenido de `/.well-known/assetlinks.json`: autoriza a la app a abrir los enlaces del dominio. */
export function assetLinks(fingerprints: readonly string[], packageName = PACKAGE_NAME) {
  return [
    {
      relation: ["delegate_permission/common.handle_all_urls"],
      target: { namespace: "android_app", package_name: packageName, sha256_cert_fingerprints: [...fingerprints] },
    },
  ];
}
