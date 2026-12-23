import { describe, expect, it } from "vitest";
import css from "../styles/index.css?raw";

/** WCAG relative luminance of a #rrggbb color. */
function luminance(hex: string): number {
  const channel = (i: number) => {
    const v = parseInt(hex.slice(1 + i * 2, 3 + i * 2), 16) / 255;
    return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
  };
  return 0.2126 * channel(0) + 0.7152 * channel(1) + 0.0722 * channel(2);
}

/** WCAG contrast ratio between two #rrggbb colors. */
function contrast(a: string, b: string): number {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (hi + 0.05) / (lo + 0.05);
}

/** Colors declared inside the daisyUI theme block with this name. */
function theme(name: string): Record<string, string> {
  const start = css.indexOf(`name: "${name}"`);
  const end = css.indexOf("}", start);
  const colors: Record<string, string> = {};
  for (const m of css.slice(start, end).matchAll(/--color-([a-z0-9-]+):\s*(#[0-9a-fA-F]{6})/g)) {
    colors[m[1]] = m[2];
  }
  return colors;
}

const PAIRS: [string, string][] = [
  ["base-content", "base-100"],
  ["base-content", "base-200"],
  ["base-content", "base-300"],
  ["primary-content", "primary"],
  ["secondary-content", "secondary"],
  ["accent-content", "accent"],
  ["neutral-content", "neutral"],
  ["info-content", "info"],
  ["success-content", "success"],
  ["warning-content", "warning"],
  ["error-content", "error"],
  ["primary", "base-100"],
  ["error", "base-100"],
];

describe("contrast helper", () => {
  it("black on white is 21:1", () => {
    expect(contrast("#000000", "#ffffff")).toBeCloseTo(21, 0);
  });
  it("same color is 1:1", () => {
    expect(contrast("#777777", "#777777")).toBeCloseTo(1, 5);
  });
});

describe.each(["remora-light", "remora-dark"])("%s theme", (name) => {
  const colors = theme(name);
  it.each(PAIRS)("%s on %s is at least 4.5:1", (fg, bg) => {
    expect(colors[fg], `${fg} missing`).toBeDefined();
    expect(colors[bg], `${bg} missing`).toBeDefined();
    expect(contrast(colors[fg], colors[bg])).toBeGreaterThanOrEqual(4.5);
  });
});
