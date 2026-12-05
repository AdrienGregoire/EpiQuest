/*
** EPITECH PROJECT, 2026
** redirect.test.ts
** File description:
** redirect helpers tests
*/

import { describe, expect, it } from "vitest";
import { DEFAULT_REDIRECT, redirectTarget } from "@/lib/redirect";

describe("redirectTarget", () => {
  it("returns the page the visitor came from", () => {
    expect(redirectTarget({ from: "/campaigns/42?tab=members" })).toBe("/campaigns/42?tab=members");
  });

  it.each([
    ["no state", undefined],
    ["a state without from", {}],
    ["a from that is not a string", { from: 42 }],
    ["another site", { from: "https://evil.example" }],
    ["a protocol-relative URL", { from: "//evil.example" }],
    ["the sign-in page (loop)", { from: "/login" }],
    ["the sign-up page", { from: "/register" }],
  ])("falls back to the campaigns for %s", (_, state) => {
    expect(redirectTarget(state)).toBe(DEFAULT_REDIRECT);
  });
});
