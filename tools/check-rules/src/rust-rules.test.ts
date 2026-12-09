import { describe, expect, test } from "bun:test";
import { MAX_FUNCTION_LINES } from "./rule-violation";
import { scanRust } from "./rust-lexer";
import { checkRust } from "./rust-rules";

const rustFile = (text: string) => ({ path: "sample.rs", language: "rust" as const, text });

describe("scanRust", () => {
  test("ignora comentarios dentro de cadenas, cadenas crudas y caracteres", () => {
    const text = "let a = \"// no\";\nlet b = r#\"/* no */\"#;\nlet c = '/';\nfn f<'a>(x: &'a str) {}\n";
    expect(scanRust(text).comments).toEqual([]);
  });

  test("encuentra comentarios de línea y de bloque anidados", () => {
    const text = "let a = 1; // nota\n/* uno /* dos */ fin */\nlet b = 2;\n";
    const { comments, code } = scanRust(text);
    expect(comments.map((comment) => comment.start)).toEqual([11, 19]);
    expect(code.split("\n")).toHaveLength(text.split("\n").length);
  });
});

describe("checkRust", () => {
  test("admite documentación y marca los comentarios sueltos", () => {
    const text = "//! módulo\n/// doc\nfn a() {}\n// suelto\n/* bloque */\n";
    expect(checkRust(rustFile(text)).map((violation) => violation.line)).toEqual([4, 5]);
  });

  test("marca funciones demasiado largas, no las declaraciones sin cuerpo", () => {
    const body = "    x();\n".repeat(MAX_FUNCTION_LINES - 1);
    const long = `fn largo() {\n${body}}\n`;
    const short = `fn corto() {\n${"    x();\n".repeat(MAX_FUNCTION_LINES - 2)}}\n`;
    expect(checkRust(rustFile(long)).map((violation) => violation.rule)).toEqual(["max-function-lines"]);
    expect(checkRust(rustFile(short))).toEqual([]);
    expect(checkRust(rustFile("trait T {\n    fn f(&self);\n}\n"))).toEqual([]);
  });

  test("no confunde llaves dentro de cadenas", () => {
    const text = `fn a() {\n    let s = "{{{";\n}\n${"fn b() {}\n".repeat(3)}`;
    expect(checkRust(rustFile(text))).toEqual([]);
  });
});
