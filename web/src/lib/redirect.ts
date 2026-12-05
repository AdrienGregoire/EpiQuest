export const DEFAULT_REDIRECT = "/campaigns";

/**
 * Where to go after signing in: the page the user was trying to reach, kept in
 * the router state by RequireAuth. Only same-origin paths are accepted.
 */
export function redirectTarget(state: unknown): string {
  if (typeof state === "object" && state !== null && "from" in state && typeof state.from === "string") {
    const from = state.from;

    if (from.startsWith("/") && !from.startsWith("//") && !from.startsWith("/login") && !from.startsWith("/register")) {
      return from;
    }
  }
  return DEFAULT_REDIRECT;
}
