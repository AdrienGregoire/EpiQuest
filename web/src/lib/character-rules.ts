/*
** EPITECH PROJECT, 2026
** character-rules.ts
** File description:
** 5e SRD helper calculations for character wizard and sheet
*/

import type { AbilityKey, CharacterSheet, SkillDefinition } from "@/api/types";

export const ABILITY_KEYS: AbilityKey[] = ["str", "dex", "con", "int", "wis", "cha"];

export const ABILITY_LABELS: Record<AbilityKey, string> = {
  str: "Strength",
  dex: "Dexterity",
  con: "Constitution",
  int: "Intelligence",
  wis: "Wisdom",
  cha: "Charisma",
};

export const STANDARD_ARRAY = [15, 14, 13, 12, 10, 8] as const;

export const SRD_SKILLS: SkillDefinition[] = [
  { id: "athletics", name: "Athletics", ability: "str" },
  { id: "acrobatics", name: "Acrobatics", ability: "dex" },
  { id: "sleight_of_hand", name: "Sleight of Hand", ability: "dex" },
  { id: "stealth", name: "Stealth", ability: "dex" },
  { id: "arcana", name: "Arcana", ability: "int" },
  { id: "history", name: "History", ability: "int" },
  { id: "investigation", name: "Investigation", ability: "int" },
  { id: "nature", name: "Nature", ability: "int" },
  { id: "religion", name: "Religion", ability: "int" },
  { id: "animal_handling", name: "Animal Handling", ability: "wis" },
  { id: "insight", name: "Insight", ability: "wis" },
  { id: "medicine", name: "Medicine", ability: "wis" },
  { id: "perception", name: "Perception", ability: "wis" },
  { id: "survival", name: "Survival", ability: "wis" },
  { id: "deception", name: "Deception", ability: "cha" },
  { id: "intimidation", name: "Intimidation", ability: "cha" },
  { id: "performance", name: "Performance", ability: "cha" },
  { id: "persuasion", name: "Persuasion", ability: "cha" },
];

export function abilityModifier(score: number): number {
  return Math.floor((score - 10) / 2);
}

export function proficiencyBonus(level: number): number {
  const safeLevel = Math.max(1, Math.min(20, level));
  return 2 + Math.floor((safeLevel - 1) / 4);
}

export function formatModifier(value: number): string {
  return value >= 0 ? `+${value}` : `${value}`;
}

export function skillBonus(character: CharacterSheet, skill: SkillDefinition): number {
  const base = abilityModifier(character.abilities[skill.ability] ?? 10);
  const prof = character.proficientSkillIds.includes(skill.id) ? proficiencyBonus(character.level) : 0;
  return base + prof;
}

export function skillRollNotation(character: CharacterSheet, skill: SkillDefinition): string {
  const bonus = skillBonus(character, skill);
  return bonus === 0 ? "1d20" : `1d20${formatModifier(bonus)}`;
}

export function rollD20Fallback(): number {
  if (typeof crypto !== "undefined" && typeof crypto.getRandomValues === "function") {
    const buffer = new Uint32Array(1);
    crypto.getRandomValues(buffer);
    return (buffer[0] % 20) + 1;
  }
  return Math.floor(Math.random() * 20) + 1;
}

export function roll4d6DropLowest(): number {
  const dice = Array.from({ length: 4 }, () => Math.floor(Math.random() * 6) + 1).sort((a, b) => a - b);
  return dice.slice(1).reduce((sum, value) => sum + value, 0);
}
