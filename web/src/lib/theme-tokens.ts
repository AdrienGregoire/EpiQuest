/*
** EPITECH PROJECT, 2026
** theme-tokens.ts
** File description:
** extracts the color custom properties of a theme selector from the theme stylesheet source
*/

export function extractThemeTokens(css: string, selector: string): Record<string, string> {
  const start = css.indexOf(`${selector} {`);
  const block = css.slice(start, css.indexOf("}", start));

  return Object.fromEntries([...block.matchAll(/--([\w-]+):\s*(#[0-9a-f]{6});/gi)].map((m) => [m[1], m[2]]));
}
