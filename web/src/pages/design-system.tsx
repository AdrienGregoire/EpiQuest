/*
** EPITECH PROJECT, 2026
** design-system.tsx
** File description:
** design system showcase page
*/

import darkMark from "@/assets/brand/mark-dark.svg";
import monoMark from "@/assets/brand/mark-mono.svg";
import mark from "@/assets/brand/mark.svg";
import wordmark from "@/assets/brand/iron-and-spell-wordmark-on-black.svg";
import { PageTitle } from "@/components/layout/page-title";
import { Alert } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { ButtonLink } from "@/components/ui/button-link";
import { Card, CardContent, CardTitle } from "@/components/ui/card";
import { Checkbox } from "@/components/ui/checkbox";
import { Dialog } from "@/components/ui/dialog";
import { TextAreaField } from "@/components/ui/text-area-field";
import { TextField } from "@/components/ui/text-field";
import { contrastRatio } from "@/lib/contrast";
import { extractThemeTokens } from "@/lib/theme-tokens";
import themeCss from "@/styles/theme.css?raw";

const LIGHT_TOKENS = extractThemeTokens(themeCss, ":root");
const DARK_TOKENS = extractThemeTokens(themeCss, '[data-theme="dark"]');

const SWATCHES = [
  { name: "background", className: "bg-background" },
  { name: "card", className: "bg-card" },
  { name: "muted", className: "bg-muted" },
  { name: "primary", className: "bg-primary" },
  { name: "accent", className: "bg-accent" },
  { name: "danger", className: "bg-danger" },
] as const;

const CONTRAST_PAIRS = [
  { label: "Foreground on background", fg: "foreground", bg: "background", min: 4.5 },
  { label: "Card foreground on card", fg: "card-foreground", bg: "card", min: 4.5 },
  { label: "Muted foreground on muted", fg: "muted-foreground", bg: "muted", min: 4.5 },
  { label: "Primary foreground on primary", fg: "primary-foreground", bg: "primary", min: 4.5 },
  { label: "Accent foreground on accent", fg: "accent-foreground", bg: "accent", min: 4.5 },
  { label: "Danger foreground on danger", fg: "danger-foreground", bg: "danger", min: 4.5 },
  { label: "Border on background", fg: "border", bg: "background", min: 3 },
  { label: "Input border on background", fg: "input-border", bg: "background", min: 3 },
] as const;

function ContrastTable({ title, tokens }: { title: string; tokens: Record<string, string> }) {
  return (
    <div>
      <h3 className="font-semibold">{title}</h3>
      <ul className="mt-2 flex flex-col gap-2">
        {CONTRAST_PAIRS.map((pair) => {
          const ratio = contrastRatio(tokens[pair.fg], tokens[pair.bg]);
          const passes = ratio >= pair.min;

          return (
            <li key={pair.label} className="flex items-center gap-3 text-sm">
              <span
                aria-hidden="true"
                className="flex size-10 shrink-0 items-center justify-center rounded-control border border-border text-xs"
                style={{ backgroundColor: tokens[pair.bg], color: tokens[pair.fg] }}
              >
                Aa
              </span>
              <span className="flex-1">{pair.label}</span>
              <span className={passes ? "font-medium" : "font-medium text-danger"}>
                {ratio.toFixed(2)}:1 ({pair.min}:1 min)
              </span>
            </li>
          );
        })}
      </ul>
    </div>
  );
}

export function DesignSystemPage() {
  return (
    <>
      <PageTitle>Design system</PageTitle>
      <h1 className="text-3xl font-bold">Design system</h1>

      <section aria-labelledby="ds-colors" className="mt-8">
        <h2 id="ds-colors" className="text-xl font-semibold">Colors</h2>
        <ul className="mt-3 grid grid-cols-2 gap-3 sm:grid-cols-3">
          {SWATCHES.map((swatch) => (
            <li key={swatch.name} className="flex items-center gap-3">
              <span aria-hidden="true" className={`size-10 rounded-control border border-border ${swatch.className}`} />
              <span>{swatch.name}</span>
            </li>
          ))}
        </ul>

        <div className="mt-6 grid gap-6 sm:grid-cols-2">
          <ContrastTable title="Light theme contrast" tokens={LIGHT_TOKENS} />
          <ContrastTable title="Dark theme contrast" tokens={DARK_TOKENS} />
        </div>
      </section>

      <section aria-labelledby="ds-type" className="mt-8">
        <h2 id="ds-type" className="text-xl font-semibold">Typography</h2>
        <div className="mt-3 flex flex-col gap-4">
          <div>
            <p className="font-display text-2xl">Iron &amp; Spell</p>
            <p className="text-sm text-muted-foreground">
              Cinzel — title font (default), self-hosted, SIL OFL.
            </p>
          </div>
          <div>
            <p className="font-display-alt text-2xl">Iron &amp; Spell</p>
            <p className="text-sm text-muted-foreground">
              UnifrakturMaguntia — alternative title font option, self-hosted, SIL OFL.
            </p>
          </div>
          <div>
            <p className="font-sans">
              The quick brown fox jumps over the lazy dog. A game master prepares a campaign for their players.
            </p>
            <p className="text-sm text-muted-foreground">Inter — body text font, self-hosted, SIL OFL.</p>
          </div>
        </div>
      </section>

      <section aria-labelledby="ds-logo" className="mt-8">
        <h2 id="ds-logo" className="text-xl font-semibold">Logo</h2>
        <ul className="mt-3 flex flex-wrap gap-6">
          <li className="flex flex-col items-center gap-2">
            <img src={wordmark} alt="" className="h-28 w-28 rounded-control bg-[#0D0C0B] object-contain p-2" />
            <span className="text-sm text-muted-foreground">Full wordmark</span>
          </li>
          <li className="flex flex-col items-center gap-2">
            <img src={mark} alt="" className="size-16 rounded-control border border-border bg-card p-2" />
            <span className="text-sm text-muted-foreground">Mark — light surfaces</span>
          </li>
          <li className="flex flex-col items-center gap-2">
            <img src={darkMark} alt="" className="size-16 rounded-control bg-[#0D0C0B] p-2" />
            <span className="text-sm text-muted-foreground">Mark — dark surfaces</span>
          </li>
          <li className="flex flex-col items-center gap-2">
            <img src={monoMark} alt="" className="size-16 rounded-control border border-border bg-card p-2 text-foreground" />
            <span className="text-sm text-muted-foreground">Monochrome</span>
          </li>
        </ul>
      </section>

      <section aria-labelledby="ds-buttons" className="mt-8">
        <h2 id="ds-buttons" className="text-xl font-semibold">Buttons</h2>
        <div className="mt-3 flex flex-wrap gap-3">
          <Button>Primary</Button>
          <Button variant="secondary">Secondary</Button>
          <Button variant="ghost">Ghost</Button>
          <Button variant="danger">Danger</Button>
          <Button disabled>Disabled</Button>
          <ButtonLink to="/campaigns" variant="secondary">
            Link styled as a button
          </ButtonLink>
        </div>
      </section>

      <section aria-labelledby="ds-fields" className="mt-8">
        <h2 id="ds-fields" className="text-xl font-semibold">Text fields</h2>
        <div className="mt-3 grid max-w-md gap-4">
          <TextField label="Character name" description="How your character is known at the table." />
          <TextField label="Email" type="email" defaultValue="not-an-email" error="Enter a valid email address." />
          <TextAreaField label="Description" description="Optional. A few words to set the scene." />
          <Checkbox label="Stay signed in" defaultChecked />
          <Alert>Invalid email or password</Alert>
        </div>
      </section>

      <section aria-labelledby="ds-cards" className="mt-8">
        <h2 id="ds-cards" className="text-xl font-semibold">Cards and dialogs</h2>
        <Card className="mt-3 max-w-md">
          <CardTitle as="h3">The Sunken Keep</CardTitle>
          <CardContent>A campaign card: title, short description, actions.</CardContent>
          <div className="mt-4">
            <Dialog
              trigger={<Button variant="secondary">Open dialog</Button>}
              title="Leave the campaign?"
              description="You can join again later if the game master invites you."
            />
          </div>
        </Card>
      </section>
    </>
  );
}
