import { join, relative } from "node:path";

export type SourceFile = {
  path: string;
  language: "typescript" | "css" | "rust";
  text: string;
};

export type CheckTargets = {
  include: string[];
  exclude: string[];
};

const LANGUAGE_BY_EXTENSION: Record<string, SourceFile["language"]> = {
  ".ts": "typescript",
  ".css": "css",
  ".rs": "rust",
};

function languageOf(path: string): SourceFile["language"] | undefined {
  const extension = path.slice(path.lastIndexOf("."));
  return LANGUAGE_BY_EXTENSION[extension];
}

function pathspecs(targets: CheckTargets): string[] {
  return [...targets.include, ...targets.exclude.map((path) => `:(exclude)${path}`)];
}

async function trackedFiles(repositoryRoot: string, targets: CheckTargets): Promise<string[]> {
  const specs = pathspecs(targets);
  const output = await Bun.$`git -C ${repositoryRoot} ls-files --cached --others --exclude-standard -- ${specs}`.text();
  return output.split("\n").filter((path) => path.length > 0);
}

/** Lee los archivos versionados (o nuevos sin ignorar) de las carpetas indicadas, relativas a la raíz del repositorio. */
export async function loadSourceFiles(
  repositoryRoot: string,
  cwd: string,
  targets: CheckTargets,
): Promise<SourceFile[]> {
  const files: SourceFile[] = [];
  for (const path of await trackedFiles(repositoryRoot, targets)) {
    const language = languageOf(path);
    const absolutePath = join(repositoryRoot, path);
    const file = Bun.file(absolutePath);
    if (!language || !(await file.exists())) continue;
    files.push({ path: relative(cwd, absolutePath), language, text: await file.text() });
  }
  return files;
}
