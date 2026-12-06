# Brand guidelines

This page is the single reference for the product's name, logo, colors, typography, iconography, and
per-platform rules. Everything here matches `web/src/app/brand.ts`, `web/src/styles/theme.css`,
`web/src/components/brand/logo.tsx`, and `web/src/assets/brand/` — if this page and the code ever disagree,
the code is right and this page needs an update.

## 1. Name and usage

| | |
|---|---|
| Product name | **Iron & Spell** |
| Slug | `iron-and-spell` |
| Tagline | "A virtual tabletop compatible with the 5th edition" |
| Footer signature | "Compatible with the 5th edition" |

**Never write**, in anything a user can see (titles, copy, alt text, metadata, app names):

- **EpiQuest** — the school assignment's subject name only; it never appears in the product.
- **D&D** / **Dungeons & Dragons** — a third-party trademark; the product is "compatible with the 5th edition," not a D&D product.
- **Epitech** — appears only in source-file headers required by the school, never in the running application.

`web/src/test/brand.test.tsx` fails the build if any of these three leak into a rendered page.

## 2. Logo

| Version | File | Use |
|---|---|---|
| Full wordmark | `web/src/assets/brand/iron-and-spell-wordmark.svg` (transparent) / `-on-black.svg` | Large-format, marketing-style placements only. |
| Mark, light surfaces | `web/src/assets/brand/mark.svg` | Default UI mark (header, favicon source) on parchment/card backgrounds. |
| Mark, dark surfaces | `web/src/assets/brand/mark-dark.svg` | Same mark, recolored for `[data-theme="dark"]`. Used automatically by `<Logo>`. |
| Monochrome | `web/src/assets/brand/mark-mono.svg` | Single-color contexts (print, stamps); uses `currentColor`. |

- **Minimum size:** 32 px (the size validated in the app header and used for `favicon.ico`). Never go below 24 px.
- **Clear space:** leave empty space on every side at least equal to a quarter of the mark's height (8 px around a 32 px mark). No text or other graphic may enter that space.
- **Never:**
  1. **Stretch or skew it.** The mark is always placed at a 1:1 aspect ratio.
  2. **Recolor it outside the defined palettes.** Use only the light, dark, or monochrome version above — never invent new fills.
  3. **Place a surface-specific mark on the wrong background.** The light-surface mark on a dark background (or vice versa) fails contrast; always switch to the matching variant instead of forcing one version everywhere.

## 3. Colors

All values live in `web/src/styles/theme.css` as CSS custom properties and are checked automatically in
`web/src/styles/theme.test.ts` (fails under 4.5:1 for text, 3:1 for borders/focus ring). Ratio below is the
pairing enforced for that token.

| Variable | Light | Dark | Usage | Contrast (light / dark) |
|---|---|---|---|---|
| `background` | <span style="display:inline-block;width:12px;height:12px;background:#e0dcd4;border:1px solid #777;"></span> `#e0dcd4` | <span style="display:inline-block;width:12px;height:12px;background:#0d0c0b;border:1px solid #777;"></span> `#0d0c0b` | Page background | — |
| `foreground` | `#0d0c0b` | `#c9c2b4` | Body text on `background` | 14.3:1 / 11.0:1 |
| `card` | `#ece9e4` | `#1e1d1c` | Raised surfaces | — |
| `card-foreground` | `#0d0c0b` | `#c9c2b4` | Text on `card` | 16.1:1 / 9.5:1 |
| `muted` | `#d2ccc0` | `#2c2c2b` | Subtle surfaces | — |
| `muted-foreground` | `#4a3f34` | `#afa594` | Secondary text on `muted` | 6.4:1 / 5.8:1 |
| `primary` | `#4a0a0a` | `#a79a85` | Blood-red (light) / light bronze (dark); links, primary buttons | 11.5:1 / 7.1:1 on `background` |
| `primary-foreground` | `#efede9` | `#1b1613` | Text on `primary` | 13.4:1 / 6.5:1 |
| `accent` | `#bd9a52` | `#caa454` | Gold highlight | — |
| `accent-foreground` | `#0d0c0b` | `#0d0c0b` | Text on `accent` | 7.4:1 / 8.3:1 |
| `danger` | `#8e1612` | `#d0726b` | Errors, destructive actions | 6.8:1 / 5.9:1 on `background` |
| `danger-foreground` | `#f0eeea` | `#0d0c0b` | Text on `danger` | 8.0:1 / 5.9:1 |
| `border` | `#7d6a4c` | `#8c7764` | Bronze dividers, card edges | 3.8:1 / 4.6:1 on `background` |
| `input-border` | `#6b5038` | `#a49782` | Form control edges | 5.4:1 / 6.8:1 on `background` |
| `ring` | `#6e0e0c` | `#b8ad9d` | Focus ring | 8.9:1 / 8.8:1 on `background` |

## 4. Typography

Self-hosted under `web/src/assets/fonts/` (no CDN), all SIL Open Font License 1.1. Full license text is in
`docs/ATTRIBUTION.md` and alongside each font as `OFL.txt`.

| Role | Font | Weights | Base size |
|---|---|---|---|
| Titles (default) | **Cinzel** | 400, 600, 700 | `h1` 1.875rem (30px) · `h2` 1.25–1.5rem |
| Titles (alternative) | **UnifrakturMaguntia** | 400 | Same scale; shown as an option on `/design-system`. |
| Body text | **Inter** | 400, 500, 600, 700 | 1rem (16px) body · 0.875rem (14px) secondary text |

## 5. Iconography

- Icons are sourced from **game-icons.net**, licensed **CC BY 3.0**; keep the attribution for every icon used.
- **Never color alone:** a status or semantic icon must always be paired with a distinct shape, label, or
  pattern — color is never the only signal (WCAG 1.4.1, consistent with the contrast rules in §3).

## 6. Applications

| Platform | Rule |
|---|---|
| **Web** | Both themes supported; theme follows the OS preference by default, user-switchable (see `useTheme`). |
| **TV / tabletop view** | Dark theme by default (less glare around the table) and a larger base text size than the desktop web view. |
| **Mobile app** | App icon is the mark on its solid-black field (`web/public/apple-touch-icon.png`, 180 px); browser tab icon is `favicon.svg` / `favicon.ico` (32 px). |
