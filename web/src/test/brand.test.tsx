/*
** EPITECH PROJECT, 2026
** brand.test.tsx
** File description:
** guards against leftover product-name mentions on the main pages
*/

import { screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { CAMPAIGN, mockApi, UNAUTHENTICATED, USER } from "@/test/mock-api";
import { renderApp } from "@/test/render";

const FORBIDDEN = [/EpiQuest/i, /Dungeons/i, /D&D/i, /Epitech/i];

function expectNoForbiddenText() {
  const text = document.body.textContent ?? "";
  for (const pattern of FORBIDDEN) {
    expect(text).not.toMatch(pattern);
  }
  for (const pattern of FORBIDDEN) {
    expect(document.title).not.toMatch(pattern);
  }
}

afterEach(() => {
  vi.unstubAllGlobals();
});

describe("product naming", () => {
  it("does not leak the subject or franchise name on the sign-in page", async () => {
    mockApi({ "GET /auth/me": UNAUTHENTICATED });
    renderApp("/login");

    await screen.findByRole("heading", { level: 1, name: "Sign in" });
    expectNoForbiddenText();
  });

  it("does not leak the subject or franchise name on the registration page", async () => {
    mockApi({ "GET /auth/me": UNAUTHENTICATED });
    renderApp("/register");

    await screen.findByRole("heading", { level: 1, name: "Create an account" });
    expectNoForbiddenText();
  });

  it("does not leak the subject or franchise name on the campaigns page", async () => {
    mockApi({
      "GET /auth/me": { body: USER },
      "GET /campaigns": { body: [CAMPAIGN] },
      "GET /campaigns/joined": { body: [] },
    });
    renderApp("/campaigns");

    await waitFor(() => screen.getByRole("heading", { level: 1, name: "Campaigns" }));
    expectNoForbiddenText();
  });

  it("does not leak the subject or franchise name on the design system page", async () => {
    mockApi({
      "GET /auth/me": { body: USER },
      "GET /campaigns": { body: [] },
      "GET /campaigns/joined": { body: [] },
    });
    renderApp("/design-system");

    await waitFor(() => screen.getByRole("heading", { level: 1, name: "Design system" }));
    expectNoForbiddenText();
  });

  it("does not leak the subject or franchise name on the not found page", async () => {
    mockApi({
      "GET /auth/me": { body: USER },
      "GET /campaigns": { body: [] },
      "GET /campaigns/joined": { body: [] },
    });
    renderApp("/nope");

    await screen.findByRole("heading", { level: 1, name: "Page not found" });
    expectNoForbiddenText();
  });

  it("does not leak the subject or franchise name on the legal page", async () => {
    mockApi({ "GET /auth/me": UNAUTHENTICATED });
    renderApp("/legal");

    await screen.findByRole("heading", { level: 1, name: "Legal" });
    expectNoForbiddenText();
  });
});
