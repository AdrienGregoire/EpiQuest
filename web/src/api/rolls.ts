/*
** EPITECH PROJECT, 2026
** rolls.ts
** File description:
** Campaign dice roll and probability API helpers
*/

import { api } from "@/api/client";
import type {
  ProbabilityResponse,
  RollHistoryQuery,
  RollRequest,
  RollResponse,
  SkillDefinition,
  SkillRollEntry,
} from "@/api/types";

const PROBABILITY_PATH = "/dice/probability";

export async function rollCampaignDice(campaignId: string, payload: RollRequest): Promise<RollResponse> {
  return api<RollResponse>(`/campaigns/${encodeURIComponent(campaignId)}/rolls`, {
    method: "POST",
    body: payload,
  });
}

export async function getCampaignRolls(
  campaignId: string,
  query: RollHistoryQuery = {},
): Promise<RollResponse[]> {
  const params = new URLSearchParams();
  if (query.limit !== undefined) {
    params.set("limit", String(query.limit));
  }
  if (query.before) {
    params.set("before", query.before);
  }
  const suffix = params.toString() ? `?${params.toString()}` : "";
  return api<RollResponse[]>(`/campaigns/${encodeURIComponent(campaignId)}/rolls${suffix}`);
}

export async function getDiceProbability(notation: string): Promise<ProbabilityResponse> {
  return api<ProbabilityResponse>(PROBABILITY_PATH, {
    method: "POST",
    body: { notation },
  });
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
