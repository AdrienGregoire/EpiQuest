/*
** EPITECH PROJECT, 2026
** dice-roller.test.tsx
** File description:
** Tests for DiceRoller component and accessibility
*/

import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { DiceRoller } from "@/components/dice/dice-roller";
import { a11yViolations } from "@/test/axe";

afterEach(() => {
  vi.unstubAllGlobals();
});

describe("DiceRoller", () => {
  it("rolls dice, loads probabilities and has no axe violations", async () => {
    const mockFetch = vi.fn(async (input: RequestInfo | URL, init?: RequestInit) => {
      const url = String(input);
      if (url.endsWith("/rolls") && (!init || init.method === "GET")) {
        return { ok: true, status: 200, json: async () => [] };
      }
      if (url.endsWith("/rolls") && init?.method === "POST") {
        return {
          ok: true,
          status: 201,
          json: async () => ({
            id: "roll-1",
            campaign_id: "camp-1",
            user_id: "user-1",
            username: "Lyra",
            visibility: "public",
            notation: "1d20",
            result: { rolls: [15] },
            total: 15,
            created_at: new Date().toISOString(),
          }),
        };
      }
      if (url.includes("probability")) {
        return {
          ok: true,
          status: 200,
          json: async () => ({
            notation: "1d20",
            min: 1,
            max: 20,
            mean: 10.5,
            distribution: [
              { value: 1, probability: 0.05 },
              { value: 20, probability: 0.05 },
            ],
          }),
        };
      }
      return { ok: false, status: 404, json: async () => ({ error: "Not found" }) };
    });

    vi.stubGlobal("fetch", mockFetch);

    const { container } = render(<DiceRoller campaignId="camp-1" />);

    fireEvent.click(screen.getByRole("button", { name: "Roll dice" }));
    await waitFor(() => {
      expect(screen.getAllByText("15").length).toBeGreaterThan(0);
    });

    fireEvent.click(screen.getByRole("button", { name: "Show probabilities" }));
    await waitFor(() => {
      expect(screen.getByText(/Probabilities — 1d20/i)).toBeInTheDocument();
    });

    expect(await a11yViolations(container)).toEqual([]);
  });
});
