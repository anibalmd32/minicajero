import { resolve } from "node:path";
import { checkCss } from "./css-rules";
import { checkFileLength } from "./file-length";
import type { RuleViolation } from "./rule-violation";
import { checkRust } from "./rust-rules";
import { loadSourceFiles, type SourceFile } from "./source-files";
import { type CheckOptions, parseTargets } from "./targets";
import { checkTypeScript } from "./typescript-rules";

function checkFile(file: SourceFile, options: CheckOptions): RuleViolation[] {
  const lengthViolations = checkFileLength(file);
  if (file.language === "rust" && options.rustLengthOnly) return lengthViolations;
  if (file.language === "typescript") return [...lengthViolations, ...checkTypeScript(file)];
  if (file.language === "css") return [...lengthViolations, ...checkCss(file)];
  if (file.language === "rust") return [...lengthViolations, ...checkRust(file)];
  return lengthViolations;
}

function report(violations: RuleViolation[], fileCount: number): void {
  for (const violation of violations) {
    console.error(`${violation.file}:${violation.line}  ${violation.rule}  ${violation.detail}`);
  }
  const summary = `${fileCount} archivos revisados, ${violations.length} infracciones`;
  if (violations.length > 0) console.error(`\n${summary}`);
  else console.log(summary);
}

const repositoryRoot = resolve(import.meta.dir, "../../..");
const options = parseTargets(process.argv.slice(2));
const files = await loadSourceFiles(repositoryRoot, process.cwd(), options);
const violations = files.flatMap((file) => checkFile(file, options));
report(violations, files.length);
process.exit(violations.length > 0 ? 1 : 0);
