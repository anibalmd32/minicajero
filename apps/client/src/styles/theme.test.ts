import { describe, expect, test } from "bun:test";

const css = await Bun.file(new URL("./global.css", import.meta.url)).text();

function themeColor(name: string): string {
  const match = css.match(new RegExp(`--color-${name}:\\s*(#[0-9a-f]{6});`, "i"));
  if (!match?.[1]) throw new Error(`Falta --color-${name}`);
  return match[1];
}

function channel(value: number): number {
  const scaled = value / 255;
  return scaled <= 0.04045 ? scaled / 12.92 : ((scaled + 0.055) / 1.055) ** 2.4;
}

function luminance(hex: string): number {
  const [red, green, blue] = [1, 3, 5].map((start) => channel(Number.parseInt(hex.slice(start, start + 2), 16)));
  return 0.2126 * (red ?? 0) + 0.7152 * (green ?? 0) + 0.0722 * (blue ?? 0);
}

function contrast(foreground: string, background: string): number {
  const [light, dark] = [luminance(foreground), luminance(background)].sort((a, b) => b - a);
  return ((light ?? 0) + 0.05) / ((dark ?? 0) + 0.05);
}

describe("tema minicajero", () => {
  test("usa la paleta del logo", () => {
    expect(themeColor("primary")).toBe("#2b78b8");
    expect(themeColor("accent")).toBe("#fbd303");
    expect(themeColor("error")).toBe("#c2412d");
    expect(themeColor("success")).toBe("#2e7d4f");
    expect(themeColor("warning")).toBe("#e8862a");
  });

  test("cada color con texto encima tiene contraste ≥ 4,5:1", () => {
    for (const name of ["primary", "secondary", "accent", "neutral", "info", "success", "warning", "error"]) {
      expect(contrast(themeColor(`${name}-content`), themeColor(name))).toBeGreaterThanOrEqual(4.5);
    }
    expect(contrast(themeColor("base-content"), themeColor("base-200"))).toBeGreaterThanOrEqual(4.5);
  });
});

function blend(foreground: string, background: string, alpha: number): string {
  const mix = [1, 3, 5].map((start) => {
    const front = Number.parseInt(foreground.slice(start, start + 2), 16);
    const back = Number.parseInt(background.slice(start, start + 2), 16);
    return Math.round(front * alpha + back * (1 - alpha))
      .toString(16)
      .padStart(2, "0");
  });
  return `#${mix.join("")}`;
}

describe("textos de los componentes", () => {
  test("los textos de color sobre papel y blanco cumplen AA", () => {
    for (const background of [themeColor("base-100"), themeColor("base-200")]) {
      for (const text of [themeColor("ink-soft"), themeColor("error"), themeColor("success"), themeColor("info")]) {
        expect(contrast(text, background)).toBeGreaterThanOrEqual(4.5);
      }
      expect(contrast(themeColor("amber-text"), background)).toBeGreaterThanOrEqual(4.5);
    }
  });

  test("los enlaces atenuados de la barra cumplen AA sobre tinta", () => {
    const dimmed = blend(themeColor("neutral-content"), themeColor("neutral"), 0.75);
    expect(contrast(dimmed, themeColor("neutral"))).toBeGreaterThanOrEqual(4.5);
    expect(contrast(themeColor("accent"), themeColor("neutral"))).toBeGreaterThanOrEqual(4.5);
  });
});
