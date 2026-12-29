/*
** EPITECH PROJECT, 2026
** rolls.ts
** File description:
** Campaign dice roll API helper
*/

import { API_BASE, ApiError, errorMessage } from "@/api/client";
import type { RollRequest, RollResponse, SkillDefinition, SkillRollEntry } from "@/api/types";

export async function rollCampaignDice(campaignId: string, payload: RollRequest): Promise<RollResponse> {
  let response: Response;

  try {
    response = await fetch(`${API_BASE}/campaigns/${encodeURIComponent(campaignId)}/rolls`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      credentials: "same-origin",
      body: JSON.stringify(payload),
    });
  } catch {
    throw new ApiError(0, "Cannot reach the server. Check your connection and try again.");
  }

  if (!response.ok) {
    throw new ApiError(response.status, await errorMessage(response));
  }

  return (await response.json()) as RollResponse;
}

export function extractFirstD20(result: unknown): number | null {
  if (!result || typeof result !== "object") {
    return null;
  }
  const obj = result as Record<string, unknown>;
  const rolls = obj.rolls ?? obj.dice ?? obj.kept;

  if (Array.isArray(rolls) && rolls.length > 0) {
    const first = rolls[0];
    if (typeof first === "number") {
      return first;
    }
    if (first && typeof first === "object" && typeof (first as Record<string, unknown>).value === "number") {
      return (first as Record<string, unknown>).value as number;
    }
  }
  return null;
}

function sampleD20(): number {
  if (typeof crypto !== "undefined" && typeof crypto.getRandomValues === "function") {
    const maxUnbiased = Math.floor(0x100000000 / 20) * 20;
    const buffer = new Uint32Array(1);
    let value = maxUnbiased;

    while (value >= maxUnbiased) {
      crypto.getRandomValues(buffer);
      value = buffer[0];
    }
    return (value % 20) + 1;
  }
  return Math.floor(Math.random() * 20) + 1;
}

export function createLocalSkillRollFallback(
  skill: SkillDefinition,
  notation: string,
  bonus: number,
): SkillRollEntry {
  const d20 = sampleD20();
  const id =
    typeof crypto !== "undefined" && typeof crypto.randomUUID === "function"
      ? crypto.randomUUID()
      : `${Date.now()}-${skill.id}`;

  return {
    id,
    skillId: skill.id,
    skillName: skill.name,
    ability: skill.ability,
    notation,
    total: d20 + bonus,
    d20,
    source: "local-fallback",
    visibility: "public",
    createdAt: new Date().toLocaleTimeString(),
  };
}
