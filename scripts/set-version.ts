const VERSION_PATTERN = /^(\d+)\.(\d+)\.(\d+)(?:-demo\.(\d+))?$/;
const PACKAGE_FILES = ["package.json", "apps/client/package.json"];
const TAURI_CONFIG = "apps/client/src-tauri/tauri.conf.json";
const CARGO_MANIFEST = "apps/client/src-tauri/Cargo.toml";
const STABLE_BUILD = 999;

function fail(message: string): never {
  console.error(`✖ ${message}`);
  process.exit(1);
}

function androidVersionCode(version: string): number {
  const parts = VERSION_PATTERN.exec(version);
  if (!parts) fail(`Versión inválida: ${version}`);
  const [major, minor, patch] = parts.slice(1, 4).map(Number) as [number, number, number];
  const build = parts[4] === undefined ? STABLE_BUILD : Number(parts[4]);
  if (minor > 99 || patch > 99 || build > STABLE_BUILD) fail(`Versión fuera de rango para Android: ${version}`);
  return major * 10_000_000 + minor * 100_000 + patch * 1_000 + build;
}

async function writeJsonVersion(path: string, version: string, versionCode?: number): Promise<void> {
  const json = await Bun.file(path).json();
  json.version = version;
  if (versionCode !== undefined) json.bundle.android.versionCode = versionCode;
  await Bun.write(path, `${JSON.stringify(json, null, 2)}\n`);
}

async function writeCargoVersion(path: string, version: string): Promise<void> {
  const manifest = await Bun.file(path).text();
  await Bun.write(path, manifest.replace(/^version = "[^"]*"/m, `version = "${version}"`));
}

const version = process.argv[2] ?? "";
if (!VERSION_PATTERN.test(version)) fail("Uso: bun scripts/set-version.ts <x.y.z | x.y.z-demo.n>");

const versionCode = androidVersionCode(version);
for (const path of PACKAGE_FILES) await writeJsonVersion(path, version);
await writeJsonVersion(TAURI_CONFIG, version, versionCode);
await writeCargoVersion(CARGO_MANIFEST, version);

console.log(`Versión ${version} (Android versionCode ${versionCode})`);
