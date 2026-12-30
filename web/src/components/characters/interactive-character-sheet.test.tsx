/*
** EPITECH PROJECT, 2026
** interactive-character-sheet.test.tsx
** File description:
** Tests for interactive character sheet skill roll and accessibility
*/

import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { InteractiveCharacterSheet } from "@/components/characters/interactive-character-sheet";
import type { CharacterSheet } from "@/api/types";
import { a11yViolations } from "@/test/axe";

const sampleCharacter: CharacterSheet = {
  id: "char-1",
  campaignId: "camp-1",
  name: "Lyra",
  speciesName: "Human",
  className: "Wizard",
  backgroundName: "Sage",
  level: 3,
  creationMethod: "standard_array",
  abilities: { str: 8, dex: 14, con: 12, int: 16, wis: 10, cha: 13 },
  proficientSkillIds: ["arcana", "perception"],
  armorClass: 12,
  hpCurrent: 18,
  hpMax: 18,
  hpTemp: 0,
};

describe("InteractiveCharacterSheet", () => {
  it("rolls a skill when clicked and has no axe violations", async () => {
    vi.stubGlobal(
      "fetch",
      vi.fn().mockResolvedValue({
        ok: true,
        json: async () => ({
          id: "roll-1",
          campaign_id: "camp-1",
          user_id: "user-1",
          username: "player",
          visibility: "public",
          notation: "1d20+5",
          result: { rolls: [12] },
          total: 17,
          created_at: new Date().toISOString(),
        }),
      }),
    );

    const { container } = render(
      <InteractiveCharacterSheet character={sampleCharacter} onEdit={vi.fn()} onHpChange={vi.fn()} />,
    );

    fireEvent.click(screen.getByRole("button", { name: /Roll Arcana/i }));

    await waitFor(() => {
      expect(screen.getByText("Arcana roll: 17 (1d20+5).")).toBeInTheDocument();
    });

    expect(await a11yViolations(container)).toEqual([]);
    vi.unstubAllGlobals();
  });
});
