/*
** EPITECH PROJECT, 2026
** client.test.ts
** File description:
** HTTP API client tests
*/

import { afterEach, describe, expect, it, vi } from "vitest";
import { api, ApiError } from "@/api/client";

function stubFetch(response: Response | Error) {
  const fetchMock = vi.fn(async () => {
    if (response instanceof Error) throw response;
    return response;
  });

  vi.stubGlobal("fetch", fetchMock);
  return fetchMock;
}

afterEach(() => {
  vi.unstubAllGlobals();
});

describe("api", () => {
  it("calls the API under /api with the session cookie and a JSON body", async () => {
    const fetchMock = stubFetch(new Response(JSON.stringify({ ok: true }), { status: 200 }));

    expect(await api("/campaigns", { method: "POST", body: { name: "x" } })).toEqual({ ok: true });
    expect(fetchMock).toHaveBeenCalledWith("/api/campaigns", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: '{"name":"x"}',
      credentials: "same-origin",
    });
  });

  it("returns nothing for a 204", async () => {
    stubFetch(new Response(null, { status: 204 }));

    expect(await api("/auth/logout", { method: "POST" })).toBeUndefined();
  });

  it("turns the API error body into an ApiError", async () => {
    stubFetch(new Response(JSON.stringify({ error: "Invalid email or password" }), { status: 401 }));

    await expect(api("/auth/login")).rejects.toMatchObject({
      name: "ApiError",
      status: 401,
      message: "Invalid email or password",
    });
  });

  it("falls back to a generic message when the body is not the API's JSON", async () => {
    stubFetch(new Response("<html>Bad gateway</html>", { status: 502 }));

    await expect(api("/campaigns")).rejects.toMatchObject({ status: 502, message: "Something went wrong (error 502)." });
  });

  it("reports an unreachable server", async () => {
    stubFetch(new TypeError("Failed to fetch"));

    const error = await api("/campaigns").catch((e: unknown) => e);

    expect(error).toBeInstanceOf(ApiError);
    expect(error).toMatchObject({ status: 0, message: "Cannot reach the server. Check your connection and try again." });
  });
});
