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

// --- Spec 002: surfaces, control boundaries and glass limits -------------------------------

/** Mixes `fg` into `bg` by `fgPercent`, like `color-mix(in srgb, fg P%, bg)`. */
function mix(fg: string, bg: string, fgPercent: number): string {
  const part = (hex: string, i: number) => parseInt(hex.slice(1 + i * 2, 3 + i * 2), 16);
  const channel = (i: number) =>
    Math.round((part(fg, i) * fgPercent) / 100 + (part(bg, i) * (100 - fgPercent)) / 100)
      .toString(16)
      .padStart(2, "0");
  return `#${channel(0)}${channel(1)}${channel(2)}`;
}

/** A percentage custom property declared in `:root`, such as `--glass-opacity: 72%`. */
function percentToken(name: string): number {
  const match = css.match(new RegExp(`${name}:\\s*(\\d+)%`));
  if (!match) throw new Error(`${name} is missing from index.css`);
  return Number(match[1]);
}

describe("design tokens (FR-011, FR-015)", () => {
  it("keeps glass at least 70% opaque and the blur at most 20 px", () => {
    expect(percentToken("--glass-opacity")).toBeGreaterThanOrEqual(70);
    const blur = css.match(/--glass-blur:\s*(\d+)px/);
    expect(blur).not.toBeNull();
    expect(Number(blur?.[1])).toBeLessThanOrEqual(20);
  });
});

describe.each(["remora-light", "remora-dark"])("%s surfaces and controls", (name) => {
  const colors = theme(name);

  it("control boundaries (enabled and disabled) are at least 3:1 on every surface", () => {
    const border = mix(colors["base-content"], colors["base-100"], percentToken("--control-border-mix"));
    for (const surface of ["base-100", "base-200", "base-300"]) {
      expect(contrast(border, colors[surface]), `border on ${surface}`).toBeGreaterThanOrEqual(3);
    }
  });

  it("text on glass stays at least 4.5:1 even over the worst backdrop (pure black or white)", () => {
    const opacity = percentToken("--glass-opacity");
    for (const backdrop of ["#000000", "#ffffff"]) {
      const glass = mix(colors["base-100"], backdrop, opacity);
      expect(contrast(colors["base-content"], glass), `on ${backdrop}`).toBeGreaterThanOrEqual(4.5);
    }
  });

  it("text on the overlay surface is at least 4.5:1", () => {
    const overlay = mix(colors["base-200"], "#000000", 94);
    const overlayOnWhite = mix(colors["base-200"], "#ffffff", 94);
    expect(contrast(colors["base-content"], overlay)).toBeGreaterThanOrEqual(4.5);
    expect(contrast(colors["base-content"], overlayOnWhite)).toBeGreaterThanOrEqual(4.5);
  });

  it("the information colour (state icon) is at least 3:1 on the base surface", () => {
    expect(contrast(colors["info"], colors["base-100"])).toBeGreaterThanOrEqual(3);
  });

  it("the active-section marker (primary) is at least 3:1 on the base surface", () => {
    expect(contrast(colors["primary"], colors["base-100"])).toBeGreaterThanOrEqual(3);
  });
});
