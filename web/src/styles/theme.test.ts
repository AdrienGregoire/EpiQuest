/*
** EPITECH PROJECT, 2026
** theme.test.ts
** File description:
** theme stylesheet tests
*/

import { readFileSync } from "node:fs";
import path from "node:path";
import { describe, expect, it } from "vitest";

const css = readFileSync(path.resolve(import.meta.dirname, "theme.css"), "utf8");

const THEMES = [
  { name: "light", selector: ":root" },
  { name: "dark", selector: '[data-theme="dark"]' },
] as const;

// WCAG 2.2 AA: 4.5:1 for text, 3:1 for the borders of controls and the focus ring.
const TEXT_PAIRS = [
  ["foreground", "background"],
  ["foreground", "muted"],
  ["card-foreground", "card"],
  ["muted-foreground", "background"],
  ["muted-foreground", "muted"],
  ["muted-foreground", "card"],
  ["primary-foreground", "primary"],
  ["accent-foreground", "accent"],
  ["danger-foreground", "danger"],
  ["primary", "background"],
  ["primary", "muted"],
  ["danger", "background"],
  ["danger", "card"],
] as const;

const UI_PAIRS = [
  ["input-border", "background"],
  ["input-border", "card"],
  ["ring", "background"],
  ["ring", "card"],
] as const;

function tokens(selector: string): Record<string, string> {
  const start = css.indexOf(`${selector} {`);
  const block = css.slice(start, css.indexOf("}", start));

  return Object.fromEntries([...block.matchAll(/--([\w-]+):\s*(#[0-9a-f]{6});/gi)].map((m) => [m[1], m[2]]));
}

function luminance(hex: string): number {
  const [r, g, b] = [1, 3, 5]
    .map((i) => parseInt(hex.slice(i, i + 2), 16) / 255)
    .map((c) => (c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4));

  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

function contrast(a: string, b: string): number {
  const [light, dark] = [luminance(a), luminance(b)].sort((x, y) => y - x);

  return (light + 0.05) / (dark + 0.05);
}

describe.each(THEMES)("$name theme", ({ selector }) => {
  const theme = tokens(selector);

  it("defines every token the Tailwind theme maps", () => {
    const mapped = [...css.matchAll(/--color-[\w-]+:\s*var\(--([\w-]+)\)/g)].map((m) => m[1]);

    expect(mapped.length).toBeGreaterThan(0);
    for (const name of mapped) {
      expect(theme, `--${name}`).toHaveProperty(name);
    }
  });

  it.each(TEXT_PAIRS)("%s on %s has a contrast of at least 4.5:1", (foreground, background) => {
    expect(contrast(theme[foreground], theme[background])).toBeGreaterThanOrEqual(4.5);
  });

  it.each(UI_PAIRS)("%s on %s has a contrast of at least 3:1", (foreground, background) => {
    expect(contrast(theme[foreground], theme[background])).toBeGreaterThanOrEqual(3);
  });
});
