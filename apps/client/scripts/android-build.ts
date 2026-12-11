import { androidBuildConfig } from "../src/build-config/android-config";
import { releaseApiUrlProblem } from "../src/build-config/release-api-url";

const args = process.argv.slice(2);
const apiUrl = process.env.PUBLIC_API_URL;
const problem = args.includes("--debug") ? null : releaseApiUrlProblem(apiUrl);

if (problem) {
  console.error(problem);
  process.exit(1);
}

const config = JSON.stringify(androidBuildConfig(process.env));
const build = Bun.spawn(["bun", "run", "tauri", "android", "build", "--config", config, ...args], {
  stdio: ["inherit", "inherit", "inherit"],
  env: { ...process.env, CARGO_INCREMENTAL: "0" },
});
process.exit(await build.exited);
