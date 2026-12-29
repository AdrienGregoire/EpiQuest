/*
** EPITECH PROJECT, 2026
** rolls.ts
** File description:
** Campaign dice roll API helper
*/

import { API_BASE, ApiError, errorMessage } from "@/api/client";
import type { RollRequest, RollResponse } from "@/api/types";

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
