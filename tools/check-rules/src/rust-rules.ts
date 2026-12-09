import { createLineIndex } from "./line-index";
import { MAX_FUNCTION_LINES, type RuleViolation } from "./rule-violation";
import { type RustComment, scanRust } from "./rust-lexer";
import type { SourceFile } from "./source-files";

const DOC_COMMENT = /^(\/\/\/|\/\/!|\/\*\*|\/\*!)/;
const FUNCTION_START = /\bfn\s+[A-Za-z_]\w*/g;

type FunctionSpan = { start: number; end: number };

function isAllowedComment(comment: RustComment): boolean {
  return DOC_COMMENT.test(comment.text);
}

function bodyEnd(code: string, open: number): number {
  let depth = 0;
  for (let index = open; index < code.length; index++) {
    if (code[index] === "{") depth++;
    if (code[index] === "}") depth--;
    if (depth === 0) return index;
  }
  return code.length - 1;
}

function functionSpans(code: string): FunctionSpan[] {
  const spans: FunctionSpan[] = [];
  for (const match of code.matchAll(FUNCTION_START)) {
    const afterSignature = code.slice(match.index).search(/[{;]/);
    if (afterSignature === -1) continue;
    const open = match.index + afterSignature;
    if (code[open] === "{") spans.push({ start: match.index, end: bodyEnd(code, open) });
  }
  return spans;
}

/** Revisa comentarios (solo se admite documentación) y longitud de funciones de un archivo Rust. */
export function checkRust(file: SourceFile): RuleViolation[] {
  const { comments, code } = scanRust(file.text);
  const lineOf = createLineIndex(file.text);
  const commentViolations: RuleViolation[] = comments
    .filter((comment) => !isAllowedComment(comment))
    .map((comment) => ({
      file: file.path,
      line: lineOf(comment.start),
      rule: "no-comments",
      detail: comment.text.trim().slice(0, 60),
    }));
  const functionViolations: RuleViolation[] = functionSpans(code)
    .map((span) => ({ span, lines: lineOf(span.end) - lineOf(span.start) + 1 }))
    .filter(({ lines }) => lines > MAX_FUNCTION_LINES)
    .map(({ span, lines }) => ({
      file: file.path,
      line: lineOf(span.start),
      rule: "max-function-lines",
      detail: `${lines} líneas (máximo ${MAX_FUNCTION_LINES})`,
    }));
  return [...commentViolations, ...functionViolations];
}
