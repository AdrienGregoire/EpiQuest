/*
** EPITECH PROJECT, 2026
** redirect.ts
** File description:
** post-auth redirect helpers
*/

export const DEFAULT_REDIRECT = "/campaigns";

export function redirectTarget(state: unknown): string {
  if (typeof state === "object" && state !== null && "from" in state && typeof state.from === "string") {
    const from = state.from;

    if (from.startsWith("/") && !from.startsWith("//") && !from.startsWith("/login") && !from.startsWith("/register")) {
      return from;
    }
  }
  return DEFAULT_REDIRECT;
}
