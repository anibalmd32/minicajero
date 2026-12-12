import { releaseApiUrlProblem } from "../src/build-config/release-api-url";
import { tauriCspOverride } from "../src/build-config/tauri-csp";

const RELEASE_CONFIG_PATH = "src-tauri/tauri.release.conf.json";
const apiUrl = process.env.PUBLIC_API_URL;
const problem = releaseApiUrlProblem(apiUrl);

if (problem) {
  console.error(problem);
  process.exit(1);
}

await Bun.write(RELEASE_CONFIG_PATH, `${JSON.stringify(tauriCspOverride(apiUrl), null, 2)}\n`);
console.log(`CSP de Windows para ${apiUrl} en ${RELEASE_CONFIG_PATH}`);
