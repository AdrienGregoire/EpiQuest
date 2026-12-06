/*
** EPITECH PROJECT, 2026
** theme.test.ts
** File description:
** theme stylesheet tests
*/

import { readFileSync } from "node:fs";
import path from "node:path";
import { describe, expect, it } from "vitest";
import { contrastRatio } from "@/lib/contrast";
import { extractThemeTokens } from "@/lib/theme-tokens";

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
  ["border", "background"],
] as const;

describe.each(THEMES)("$name theme", ({ selector }) => {
  const theme = extractThemeTokens(css, selector);

  it("defines every token the Tailwind theme maps", () => {
    const mapped = [...css.matchAll(/--color-[\w-]+:\s*var\(--([\w-]+)\)/g)].map((m) => m[1]);

    expect(mapped.length).toBeGreaterThan(0);
    for (const name of mapped) {
      expect(theme, `--${name}`).toHaveProperty(name);
    }
  });

  it.each(TEXT_PAIRS)("%s on %s has a contrast of at least 4.5:1", (foreground, background) => {
    expect(contrastRatio(theme[foreground], theme[background])).toBeGreaterThanOrEqual(4.5);
  });

  it.each(UI_PAIRS)("%s on %s has a contrast of at least 3:1", (foreground, background) => {
    expect(contrastRatio(theme[foreground], theme[background])).toBeGreaterThanOrEqual(3);
  });
});
