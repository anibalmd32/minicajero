import { networkInterfaces } from "node:os";
import { pickLanAddress } from "../src/build-config/dev-api-url";
import { tauriCspOverride } from "../src/build-config/tauri-csp";

const args = process.argv.slice(2);
const hostIndex = args.indexOf("--host");
const host = hostIndex >= 0 ? args[hostIndex + 1] : pickLanAddress(networkInterfaces());

if (!host) {
  console.error("No encontramos la IP de la red local. Indícala con: bun run android:dev -- --host 192.168.x.x");
  process.exit(1);
}

const rest = hostIndex >= 0 ? args.filter((_, index) => index !== hostIndex && index !== hostIndex + 1) : args;
const config = JSON.stringify(tauriCspOverride(`http://${host}:4321`));
console.log(`La app usará la API a través de http://${host}:4321`);
const dev = Bun.spawn(["bun", "run", "tauri", "android", "dev", "--host", host, "--config", config, ...rest], {
  stdio: ["inherit", "inherit", "inherit"],
  env: { ...process.env, CARGO_INCREMENTAL: "0" },
});
process.exit(await dev.exited);
