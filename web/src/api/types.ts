/*
** EPITECH PROJECT, 2026
** types.ts
** File description:
** API DTO TypeScript types
*/

// Mirrors the DTOs of the Rust `shared` crate (JSON as sent by the API).

export type User = {
  id: string;
  username: string;
  email: string;
  created_at: string;
};

export type Campaign = {
  id: string;
  gm_id: string;
  name: string;
  description: string;
  created_at: string;
  updated_at: string;
};

export type Member = {
  user_id: string;
  username: string;
  role: "gm" | "player";
  joined_at: string;
};

export type Invite = {
  id: string;
  campaign_id: string;
  code: string;
  created_at: string;
  expires_at: string;
};

export type LoginInput = { email: string; password: string; remember: boolean };
export type RegisterInput = { username: string; email: string; password: string };
export type CampaignInput = { name: string; description: string };

export type RollVisibility = "public" | "private" | "hidden";

export type RollRequest = {
  notation: string;
  visibility: RollVisibility;
};

export type RollHistoryQuery = {
  before?: string;
  limit?: number;
};

export type RollResponse = {
  id: string;
  campaign_id: string;
  user_id: string;
  username: string;
  visibility: RollVisibility;
  notation: string | null;
  result: unknown;
  total: number | null;
  created_at: string;
};

export type ProbabilityRequest = {
  notation: string;
};

export type ProbabilityPoint = {
  value: number;
  probability: number;
};

export type ProbabilityResponse = {
  notation: string;
  min: number;
  max: number;
  mean: number;
  distribution: ProbabilityPoint[];
};

export type AbilityKey = "str" | "dex" | "con" | "int" | "wis" | "cha";

export type CreationMethod = "standard_array" | "point_buy" | "roll_4d6";

export type SkillDefinition = {
  id: string;
  name: string;
  ability: AbilityKey;
};

export type CharacterDraft = {
  name: string;
  speciesName: string;
  className: string;
  backgroundName: string;
  level: number;
  creationMethod: CreationMethod;
  abilities: Record<AbilityKey, number>;
  proficientSkillIds: string[];
};

export type CharacterSheet = CharacterDraft & {
  id: string;
  campaignId: string;
  armorClass: number;
  hpCurrent: number;
  hpMax: number;
  hpTemp: number;
};

export type SkillRollEntry = {
  id: string;
  skillId: string;
  skillName: string;
  ability: AbilityKey;
  notation: string;
  total: number;
  d20: number | null;
  source: "server" | "local-fallback";
  visibility: RollVisibility;
  createdAt: string;
};
