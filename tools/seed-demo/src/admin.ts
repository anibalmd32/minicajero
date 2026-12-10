/** URL de la base de desarrollo, la misma de `apps/server/.env.example`. */
const DEV_DATABASE_URL = "postgres://minicajero:minicajero@127.0.0.1:5433/minicajero";
const KEY_PATTERN = /MC-[0-9A-Z]{5}-[0-9A-Z]{5}-[0-9A-Z]{5}-[0-9A-Z]{5}/;

/** Falla si el entorno es de producción: los datos de demo y las pruebas nunca corren contra producción. */
export function refuseProduction(): void {
  if (process.env.MC_ENV?.trim().toLowerCase() === "production") {
    throw new Error("MC_ENV=production: este script solo corre en desarrollo o pruebas");
  }
}

/** Crea una clave de activación con `mc-admin` (la única vía: la API no crea claves). */
export async function createActivationKey(): Promise<string> {
  const env = { ...process.env, MC_DATABASE_URL: process.env.MC_DATABASE_URL ?? DEV_DATABASE_URL };
  const command = ["cargo", "run", "-q", "-p", "minicajero-server", "--bin", "mc-admin", "--", "keys", "create"];
  const child = Bun.spawn(command, { env, stdout: "pipe", stderr: "pipe" });
  const [output, errors, code] = await Promise.all([
    new Response(child.stdout).text(),
    new Response(child.stderr).text(),
    child.exited,
  ]);
  const key = KEY_PATTERN.exec(output)?.[0];
  if (code !== 0 || !key) throw new Error(`mc-admin no creó la clave (código ${code}): ${errors.trim()}`);
  return key;
}

const LOCAL_HOSTS = new Set(["127.0.0.1", "localhost", "::1", "[::1]"]);
const SAFE_ENVIRONMENTS = new Set(["development", "test"]);

/**
 * Falla si el servidor no está en este equipo o no declara un entorno de desarrollo o pruebas en `GET /health`.
 * La variable local `MC_ENV` no basta: en la máquina de producción la consola puede no tenerla definida.
 */
export async function refuseUnsafeServer(origin: string): Promise<void> {
  const { hostname } = new URL(origin);
  if (!LOCAL_HOSTS.has(hostname)) {
    throw new Error(`${hostname} no es este equipo: este script solo corre contra un servidor local`);
  }
  const response = await fetch(`${origin}/api/v1/health`);
  const health = (await response.json()) as { env?: unknown };
  if (typeof health.env !== "string" || !SAFE_ENVIRONMENTS.has(health.env)) {
    throw new Error(`El servidor declara el entorno «${String(health.env)}»: solo corre en desarrollo o pruebas`);
  }
}
