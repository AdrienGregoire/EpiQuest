/*
** EPITECH PROJECT, 2026
** google-button.tsx
** File description:
** Google OAuth button component
*/

import { Button } from "@/components/ui/button";

/**
 * TODO(oauth): placeholder, disabled until the API supports Google sign-in.
 * Then: a real Google logo (follow Google's branding rules) and a navigation
 * to the API route that starts the OAuth flow (a page navigation, not a fetch).
 */
export function GoogleButton() {
  return (
    <Button type="button" variant="secondary" disabled aria-label="Sign in with Google" className="size-11 p-0">
      <span aria-hidden="true" className="size-5 rounded-full border border-dashed border-input-border" />
    </Button>
  );
}
