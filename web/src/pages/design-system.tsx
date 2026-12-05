/*
** EPITECH PROJECT, 2026
** design-system.tsx
** File description:
** design system showcase page
*/

import { PageTitle } from "@/components/layout/page-title";
import { Alert } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { ButtonLink } from "@/components/ui/button-link";
import { Card, CardContent, CardTitle } from "@/components/ui/card";
import { Checkbox } from "@/components/ui/checkbox";
import { Dialog } from "@/components/ui/dialog";
import { TextAreaField } from "@/components/ui/text-area-field";
import { TextField } from "@/components/ui/text-field";

const SWATCHES = [
  { name: "background", className: "bg-background" },
  { name: "card", className: "bg-card" },
  { name: "muted", className: "bg-muted" },
  { name: "primary", className: "bg-primary" },
  { name: "accent", className: "bg-accent" },
  { name: "danger", className: "bg-danger" },
] as const;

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
