/*
** EPITECH PROJECT, 2026
** interactive-character-sheet.tsx
** File description:
** Interactive character sheet where clicking a skill rolls it server-side
*/

import { useState } from "react";
import { extractFirstD20, rollCampaignDice } from "@/api/rolls";
import type { CharacterSheet, SkillDefinition, SkillRollEntry } from "@/api/types";
import { ExportPdfButton } from "@/components/characters/export-pdf-button";
import { Alert } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import {
  ABILITY_KEYS,
  ABILITY_LABELS,
  SRD_SKILLS,
  abilityModifier,
  formatModifier,
  proficiencyBonus,
  rollD20Fallback,
  skillBonus,
  skillRollNotation,
} from "@/lib/character-rules";

export type InteractiveCharacterSheetProps = {
  character: CharacterSheet;
  onEdit: () => void;
  onHpChange: (nextHp: number) => void;
};

export function InteractiveCharacterSheet({ character, onEdit, onHpChange }: InteractiveCharacterSheetProps) {
  const [rolls, setRolls] = useState<SkillRollEntry[]>([]);
  const [rollingSkillId, setRollingSkillId] = useState<string | null>(null);
  const [announcement, setAnnouncement] = useState("");
  const [rollError, setRollError] = useState<string | null>(null);

  const prof = proficiencyBonus(character.level);
  const latest = rolls[0];

  async function handleSkillRoll(skill: SkillDefinition) {
    const notation = skillRollNotation(character, skill);
    setRollingSkillId(skill.id);
    setRollError(null);

    try {
      const response = await rollCampaignDice(character.campaignId, {
        notation,
        visibility: "public",
      });
      const total = response.total ?? 0;
      const entry: SkillRollEntry = {
        id: response.id,
        skillId: skill.id,
        skillName: skill.name,
        ability: skill.ability,
        notation,
        total,
        d20: extractFirstD20(response.result),
        source: "server",
        visibility: response.visibility,
        createdAt: new Date(response.created_at).toLocaleTimeString(),
      };
      setRolls((prev) => [entry, ...prev]);
      setAnnouncement(`${skill.name} roll: ${total} (${notation}).`);
    } catch {
      const bonus = skillBonus(character, skill);
      const d20 = rollD20Fallback();
      const total = d20 + bonus;
      const entry: SkillRollEntry = {
        id: crypto.randomUUID(),
        skillId: skill.id,
        skillName: skill.name,
        ability: skill.ability,
        notation,
        total,
        d20,
        source: "local-fallback",
        visibility: "public",
        createdAt: new Date().toLocaleTimeString(),
      };
      setRolls((prev) => [entry, ...prev]);
      setAnnouncement(`${skill.name} local roll: ${total} (${notation}).`);
      setRollError("Server roll unavailable; rolled locally for preview.");
    } finally {
      setRollingSkillId(null);
    }
  }

  return (
    <section aria-labelledby="sheet-heading" className="space-y-6">
      <div className="sr-only" aria-live="polite">
        {announcement}
      </div>

      <header className="flex flex-wrap items-center justify-between gap-4 border-b border-border pb-4">
        <div>
          <h1 id="sheet-heading" className="text-3xl font-bold">
            {character.name}
          </h1>
          <p className="mt-1 text-sm text-muted-foreground">
            {character.speciesName} · {character.className} · Level {character.level} · AC {character.armorClass} ·
            Proficiency {formatModifier(prof)}
          </p>
        </div>

        <div className="flex flex-wrap items-center gap-2">
          <Button
            type="button"
            variant="secondary"
            size="sm"
            onClick={() => onHpChange(Math.max(0, character.hpCurrent - 1))}
          >
            −1 HP
          </Button>
          <span className="px-2 font-medium">
            HP {character.hpCurrent}/{character.hpMax}
          </span>
          <Button
            type="button"
            variant="secondary"
            size="sm"
            onClick={() => onHpChange(Math.min(character.hpMax, character.hpCurrent + 1))}
          >
            +1 HP
          </Button>
          <Button type="button" variant="secondary" size="sm" onClick={onEdit}>
            Edit
          </Button>
          <ExportPdfButton
            campaignId={character.campaignId}
            characterId={character.id}
            characterName={character.name}
          />
        </div>
      </header>

      {rollError && <Alert>{rollError}</Alert>}

      <div className="grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-6">
        {ABILITY_KEYS.map((key) => {
          const score = character.abilities[key];
          const mod = abilityModifier(score);
          return (
            <div key={key} className="rounded-control border border-input-border bg-card p-3 text-center">
              <div className="text-xs uppercase text-muted-foreground">{ABILITY_LABELS[key]}</div>
              <div className="text-2xl font-bold">{formatModifier(mod)}</div>
              <div className="text-xs text-muted-foreground">Score {score}</div>
            </div>
          );
        })}
      </div>

      <div className="grid gap-6 lg:grid-cols-3">
        <div className="lg:col-span-2">
          <h2 className="mb-3 text-xl font-semibold">Skills (click to roll)</h2>
          <div className="grid gap-2 sm:grid-cols-2">
            {SRD_SKILLS.map((skill) => {
              const isProficient = character.proficientSkillIds.includes(skill.id);
              const bonus = skillBonus(character, skill);
              const isRolling = rollingSkillId === skill.id;
              return (
                <Button
                  key={skill.id}
                  type="button"
                  variant="secondary"
                  size="md"
                  disabled={isRolling}
                  aria-busy={isRolling || undefined}
                  aria-label={`Roll ${skill.name}, modifier ${formatModifier(bonus)}${
                    isProficient ? ", proficient" : ""
                  }`}
                  onClick={() => handleSkillRoll(skill)}
                  className="justify-between"
                >
                  <span>
                    <span aria-hidden="true">{isProficient ? "● " : "○ "}</span>
                    {skill.name}{" "}
                    <span className="text-xs text-muted-foreground">({skill.ability.toUpperCase()})</span>
                  </span>
                  <span className="font-semibold">{formatModifier(bonus)}</span>
                </Button>
              );
            })}
          </div>
        </div>

        <aside aria-label="Roll history" className="space-y-3 rounded-control border border-input-border bg-card p-4">
          <h2 className="text-xl font-semibold">Roll history</h2>
          {latest ? (
            <div className="rounded-control border border-border p-3">
              <div className="text-xs text-muted-foreground">{latest.skillName}</div>
              <div className="text-3xl font-bold">{latest.total}</div>
              <div className="text-xs text-muted-foreground">
                {latest.notation}
                {latest.d20 !== null ? ` · d20: ${latest.d20}` : ""} · {latest.source}
              </div>
            </div>
          ) : (
            <p className="text-sm text-muted-foreground">Click any skill button to roll it.</p>
          )}

          <ul className="space-y-1 text-sm">
            {rolls.slice(0, 12).map((entry) => (
              <li key={entry.id} className="flex items-center justify-between border-b border-border py-1">
                <span>
                  <strong>{entry.total}</strong> — {entry.skillName}
                </span>
                <span className="text-xs text-muted-foreground">{entry.createdAt}</span>
              </li>
            ))}
          </ul>
        </aside>
      </div>
    </section>
  );
}
