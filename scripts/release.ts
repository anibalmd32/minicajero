import { $ } from "bun";

const DEMO_BASE_VERSION = "0.1.0";
const DEMO_TAG = new RegExp(`^v${DEMO_BASE_VERSION.replaceAll(".", "\\.")}-demo\\.(\\d+)$`);

function fail(message: string): never {
  console.error(`✖ ${message}`);
  process.exit(1);
}

async function currentBranch(): Promise<string> {
  const branch = (await $`git rev-parse --abbrev-ref HEAD`.text()).trim();
  if (branch === "HEAD") fail("No estás en una rama");
  if ((await $`git status --porcelain`.text()).trim()) fail("Hay cambios sin commitear");
  return branch;
}

async function assertPushed(branch: string): Promise<string> {
  const fetch = await $`git fetch origin ${branch} --tags --quiet`.nothrow().quiet();
  if (fetch.exitCode !== 0) fail(`No se pudo leer origin/${branch}: ¿hiciste push de la rama?`);
  const head = (await $`git rev-parse HEAD`.text()).trim();
  const remote = (await $`git rev-parse origin/${branch}`.text()).trim();
  if (head !== remote) fail(`${branch} no está sincronizada con origin: haz push (o pull) antes de publicar`);
  return head;
}

async function nextDemoTag(head: string): Promise<string> {
  const tags = (await $`git tag --list ${"v*"}`.text()).split("\n").map((tag) => tag.trim());
  const numbers = tags.flatMap((tag) => {
    const match = DEMO_TAG.exec(tag);
    return match ? [Number(match[1])] : [];
  });
  const last = Math.max(0, ...numbers);
  const lastTag = `v${DEMO_BASE_VERSION}-demo.${last}`;
  if (last > 0 && (await $`git rev-list -n 1 ${lastTag}`.text()).trim() === head) {
    fail(`El último commit ya está publicado como ${lastTag}`);
  }
  return `v${DEMO_BASE_VERSION}-demo.${last + 1}`;
}

if (process.argv[2] !== "demo") fail("Uso: bun run release:demo");

const branch = await currentBranch();
const head = await assertPushed(branch);
const tag = await nextDemoTag(head);
console.log(`${branch} @ ${head.slice(0, 7)} → ${tag}`);

await $`git tag -a ${tag} -m ${tag}`;
await $`git push origin ${tag}`;

console.log(`✔ Publicado ${tag}. Sigue el build con: gh run list --workflow release.yml --limit 1`);
