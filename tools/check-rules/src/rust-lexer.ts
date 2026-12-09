export type RustComment = { start: number; text: string };

export type RustScan = {
  comments: RustComment[];
  code: string;
};

const RAW_STRING = /r(#*)"/y;
const CHAR_LITERAL = /'(?:\\(?:u\{[0-9a-fA-F]+\}|x[0-9a-fA-F]{2}|.)|[^\\'\n])'/y;

function isIdentifierChar(character: string | undefined): boolean {
  return character !== undefined && /\w/.test(character);
}

function blockCommentEnd(text: string, start: number): number {
  let depth = 0;
  let index = start;
  while (index < text.length) {
    if (text.startsWith("/*", index)) {
      depth++;
      index += 2;
    } else if (text.startsWith("*/", index)) {
      depth--;
      index += 2;
      if (depth === 0) return index;
    } else index++;
  }
  return text.length;
}

function stringEnd(text: string, start: number): number {
  let index = start + 1;
  while (index < text.length && text[index] !== '"') index += text[index] === "\\" ? 2 : 1;
  return index + 1;
}

function rawStringEnd(text: string, start: number): number | undefined {
  if (isIdentifierChar(text[start - 1]) && text[start - 1] !== "b") return undefined;
  RAW_STRING.lastIndex = start;
  const match = RAW_STRING.exec(text);
  if (!match) return undefined;
  const closing = `"${match[1]}`;
  const end = text.indexOf(closing, start + match[0].length);
  return end === -1 ? text.length : end + closing.length;
}

function charEnd(text: string, start: number): number | undefined {
  CHAR_LITERAL.lastIndex = start;
  return CHAR_LITERAL.exec(text) ? CHAR_LITERAL.lastIndex : undefined;
}

function commentEnd(text: string, start: number): number | undefined {
  if (text.startsWith("//", start)) {
    const newline = text.indexOf("\n", start);
    return newline === -1 ? text.length : newline;
  }
  return text.startsWith("/*", start) ? blockCommentEnd(text, start) : undefined;
}

function literalEnd(text: string, start: number): number | undefined {
  const character = text[start];
  if (character === '"') return stringEnd(text, start);
  if (character === "r") return rawStringEnd(text, start);
  if (character === "'") return charEnd(text, start);
  return undefined;
}

function blank(text: string): string {
  return text.replace(/[^\n]/g, " ");
}

/** Separa el código Rust de sus comentarios y cambia cadenas y comentarios por espacios, conservando posiciones y saltos de línea. */
export function scanRust(text: string): RustScan {
  const comments: RustComment[] = [];
  let code = "";
  let index = 0;
  while (index < text.length) {
    const end = commentEnd(text, index) ?? literalEnd(text, index);
    if (end === undefined) {
      code += text[index];
      index++;
      continue;
    }
    const piece = text.slice(index, end);
    if (text.startsWith("/", index)) comments.push({ start: index, text: piece });
    code += blank(piece);
    index = end;
  }
  return { comments, code };
}
