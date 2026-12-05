/*
** EPITECH PROJECT, 2026
** mock-api.ts
** File description:
** API mock test helpers
*/

import { vi } from "vitest";

export type MockResponse = { status?: number; body?: unknown };
export type MockHandler = MockResponse | ((request: { body: unknown }) => MockResponse);
export type MockCall = { method: string; path: string; body: unknown };

export function mockApi(handlers: Record<string, MockHandler>) {
  const calls: MockCall[] = [];

  vi.stubGlobal(
    "fetch",
    vi.fn(async (input: RequestInfo | URL, init?: RequestInit) => {
      const method = init?.method ?? "GET";
      const path = String(input).replace(/^\/api/, "");
      const body = typeof init?.body === "string" ? (JSON.parse(init.body) as unknown) : undefined;
      const handler = handlers[`${method} ${path}`];

      calls.push({ method, path, body });
      if (handler === undefined) {
        throw new Error(`Unexpected request: ${method} ${path}`);
      }
      const { status = 200, body: responseBody } = typeof handler === "function" ? handler({ body }) : handler;

      return new Response(status === 204 ? null : JSON.stringify(responseBody ?? null), {
        status,
        headers: { "Content-Type": "application/json" },
      });
    }),
  );

  return { calls, called: (key: string) => calls.filter((call) => `${call.method} ${call.path}` === key) };
}

export const USER = {
  id: "11111111-1111-1111-1111-111111111111",
  username: "alice",
  email: "alice@example.com",
  created_at: "2026-12-01T10:00:00Z",
};

export const CAMPAIGN = {
  id: "22222222-2222-2222-2222-222222222222",
  gm_id: USER.id,
  name: "The Sunken Keep",
  description: "A dungeon under the lake.",
  created_at: "2026-12-02T10:00:00Z",
  updated_at: "2026-12-02T10:00:00Z",
};

export const UNAUTHENTICATED: MockResponse = { status: 401, body: { error: "Unauthorized: missing session" } };
