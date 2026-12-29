/*
** EPITECH PROJECT, 2026
** character-wizard.tsx
** File description:
** Step-by-step character creation and edit wizard
*/

import { useState } from "react";
import type { AbilityKey, CharacterDraft, CharacterSheet, CreationMethod } from "@/api/types";
import { Alert } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import {
  ABILITY_KEYS,
  ABILITY_LABELS,
  SRD_SKILLS,
  STANDARD_ARRAY,
  abilityModifier,
  formatModifier,
  roll4d6DropLowest,
} from "@/lib/character-rules";

export type CharacterWizardProps = {
  campaignId: string;
  initialCharacter?: CharacterSheet;
  onSave: (character: CharacterSheet) => void;
  onCancel?: () => void;
};

const DEFAULT_DRAFT: CharacterDraft = {
  name: "",
  speciesName: "Human",
  className: "Fighter",
  backgroundName: "Soldier",
  level: 1,
  creationMethod: "standard_array",
  abilities: { str: 15, dex: 13, con: 14, int: 10, wis: 12, cha: 8 },
  proficientSkillIds: ["athletics", "perception"],
};

export function CharacterWizard({ campaignId, initialCharacter, onSave, onCancel }: CharacterWizardProps) {
  const [step, setStep] = useState<1 | 2 | 3 | 4>(1);
  const [error, setError] = useState<string | null>(null);
  const [draft, setDraft] = useState<CharacterDraft>(() =>
    initialCharacter
      ? {
          name: initialCharacter.name,
          speciesName: initialCharacter.speciesName,
          className: initialCharacter.className,
          backgroundName: initialCharacter.backgroundName,
          level: initialCharacter.level,
          creationMethod: initialCharacter.creationMethod,
          abilities: { ...initialCharacter.abilities },
          proficientSkillIds: [...initialCharacter.proficientSkillIds],
        }
      : DEFAULT_DRAFT,
  );

  function applyMethod(method: CreationMethod) {
    if (method === "standard_array") {
      const next = { ...draft.abilities };
      ABILITY_KEYS.forEach((key, index) => {
        next[key] = STANDARD_ARRAY[index] ?? 10;
      });
      setDraft((prev) => ({ ...prev, creationMethod: method, abilities: next }));
      return;
    }
    if (method === "roll_4d6") {
      const next = { ...draft.abilities };
      ABILITY_KEYS.forEach((key) => {
        next[key] = roll4d6DropLowest();
      });
      setDraft((prev) => ({ ...prev, creationMethod: method, abilities: next }));
      return;
    }
    setDraft((prev) => ({ ...prev, creationMethod: method }));
  }

  function updateAbility(key: AbilityKey, nextValue: number) {
    const clamped = Math.max(3, Math.min(20, nextValue));
    setDraft((prev) => ({ ...prev, abilities: { ...prev.abilities, [key]: clamped } }));
  }

  function toggleSkill(skillId: string) {
    setDraft((prev) => {
      const exists = prev.proficientSkillIds.includes(skillId);
      return {
        ...prev,
        proficientSkillIds: exists
          ? prev.proficientSkillIds.filter((id) => id !== skillId)
          : [...prev.proficientSkillIds, skillId],
      };
    });
  }

  function handleNext() {
    if (step === 1 && !draft.name.trim()) {
      setError("Please enter a character name before continuing.");
      return;
    }
    setError(null);
    setStep((prev) => (prev < 4 ? ((prev + 1) as 1 | 2 | 3 | 4) : prev));
  }

  function handleFinish() {
    const conMod = abilityModifier(draft.abilities.con);
    const dexMod = abilityModifier(draft.abilities.dex);
    const hpMax = Math.max(6, 10 + conMod + (draft.level - 1) * 6);

    const sheet: CharacterSheet = {
      ...draft,
      id: initialCharacter?.id ?? crypto.randomUUID(),
      campaignId,
      name: draft.name.trim(),
      armorClass: Math.max(10, 10 + dexMod),
      hpMax,
      hpCurrent: initialCharacter ? Math.min(initialCharacter.hpCurrent, hpMax) : hpMax,
      hpTemp: initialCharacter?.hpTemp ?? 0,
    };
    onSave(sheet);
  }

  return (
    <section aria-labelledby="wizard-heading" className="space-y-6">
      <header className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h1 id="wizard-heading" className="text-3xl font-bold">
            Character wizard — Step {step} of 4
          </h1>
          <p className="mt-1 text-sm text-muted-foreground">
            {step === 1 && "Identity, species, class, background and level."}
            {step === 2 && "Ability scores (standard array, 4d6 drop lowest, or manual)."}
            {step === 3 && "Skill proficiencies."}
            {step === 4 && "Review and save."}
          </p>
        </div>
        {onCancel && (
          <Button type="button" variant="secondary" size="sm" onClick={onCancel}>
            Back to sheet
          </Button>
        )}
      </header>

      {error && <Alert>{error}</Alert>}

      {step === 1 && (
        <div className="grid gap-4 sm:grid-cols-2">
          <label className="grid gap-1">
            <span className="text-sm font-medium">Character name</span>
            <input
              type="text"
              required
              value={draft.name}
              onChange={(e) => setDraft((prev) => ({ ...prev, name: e.target.value }))}
              className="min-h-11 rounded-control border border-input-border bg-card px-3 text-card-foreground"
            />
          </label>
          <label className="grid gap-1">
            <span className="text-sm font-medium">Species (SRD)</span>
            <input
              type="text"
              value={draft.speciesName}
              onChange={(e) => setDraft((prev) => ({ ...prev, speciesName: e.target.value }))}
              className="min-h-11 rounded-control border border-input-border bg-card px-3 text-card-foreground"
            />
          </label>
          <label className="grid gap-1">
            <span className="text-sm font-medium">Class</span>
            <input
              type="text"
              value={draft.className}
              onChange={(e) => setDraft((prev) => ({ ...prev, className: e.target.value }))}
              className="min-h-11 rounded-control border border-input-border bg-card px-3 text-card-foreground"
            />
          </label>
          <label className="grid gap-1">
            <span className="text-sm font-medium">Background</span>
            <input
              type="text"
              value={draft.backgroundName}
              onChange={(e) => setDraft((prev) => ({ ...prev, backgroundName: e.target.value }))}
              className="min-h-11 rounded-control border border-input-border bg-card px-3 text-card-foreground"
            />
          </label>
          <label className="grid gap-1">
            <span className="text-sm font-medium">Level (1–5)</span>
            <input
              type="number"
              min={1}
              max={5}
              value={draft.level}
              onChange={(e) =>
                setDraft((prev) => ({
                  ...prev,
                  level: Math.max(1, Math.min(5, Number(e.target.value) || 1)),
                }))
              }
              className="min-h-11 w-28 rounded-control border border-input-border bg-card px-3 text-card-foreground"
            />
          </label>
        </div>
      )}

      {step === 2 && (
        <div className="space-y-4">
          <div className="flex flex-wrap gap-2" role="group" aria-label="Ability score method">
            <Button type="button" variant="secondary" size="sm" onClick={() => applyMethod("standard_array")}>
              Standard array
            </Button>
            <Button type="button" variant="secondary" size="sm" onClick={() => applyMethod("roll_4d6")}>
              Roll 4d6 (keep 3)
            </Button>
            <Button type="button" variant="secondary" size="sm" onClick={() => applyMethod("point_buy")}>
              Manual adjust
            </Button>
          </div>
          <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
            {ABILITY_KEYS.map((key) => {
              const score = draft.abilities[key];
              const mod = abilityModifier(score);
              return (
                <div key={key} className="rounded-control border border-input-border bg-card p-3">
                  <div className="flex items-center justify-between">
                    <span className="font-medium">{ABILITY_LABELS[key]}</span>
                    <span className="text-sm text-muted-foreground">Mod {formatModifier(mod)}</span>
                  </div>
                  <div className="mt-2 flex items-center gap-2">
                    <Button
                      type="button"
                      variant="secondary"
                      size="sm"
                      aria-label={`Decrease ${ABILITY_LABELS[key]}`}
                      onClick={() => updateAbility(key, score - 1)}
                    >
                      −
                    </Button>
                    <span className="w-10 text-center font-semibold">{score}</span>
                    <Button
                      type="button"
                      variant="secondary"
                      size="sm"
                      aria-label={`Increase ${ABILITY_LABELS[key]}`}
                      onClick={() => updateAbility(key, score + 1)}
                    >
                      +
                    </Button>
                  </div>
                </div>
              );
            })}
          </div>
        </div>
      )}

      {step === 3 && (
        <fieldset className="grid gap-2 sm:grid-cols-2 lg:grid-cols-3">
          <legend className="mb-2 text-sm font-medium">Proficient skills</legend>
          {SRD_SKILLS.map((skill) => {
            const checked = draft.proficientSkillIds.includes(skill.id);
            return (
              <label
                key={skill.id}
                className="flex min-h-11 cursor-pointer items-center gap-2 rounded-control border border-input-border bg-card px-3"
              >
                <input type="checkbox" checked={checked} onChange={() => toggleSkill(skill.id)} />
                <span>
                  {skill.name}{" "}
                  <span className="text-xs text-muted-foreground">({skill.ability.toUpperCase()})</span>
                </span>
              </label>
            );
          })}
        </fieldset>
      )}

      {step === 4 && (
        <div className="space-y-2 rounded-control border border-input-border bg-card p-4">
          <p className="font-medium">
            {draft.name} — {draft.speciesName} {draft.className} (Level {draft.level}, {draft.backgroundName})
          </p>
          <p className="text-sm text-muted-foreground">
            Abilities:{" "}
            {ABILITY_KEYS.map((key) => `${key.toUpperCase()} ${draft.abilities[key]}`).join(" · ")}
          </p>
          <p className="text-sm text-muted-foreground">
            Proficient skills: {draft.proficientSkillIds.length}
          </p>
        </div>
      )}

      <footer className="flex items-center justify-between pt-2">
        <Button
          type="button"
          variant="secondary"
          disabled={step === 1}
          onClick={() => setStep((prev) => (prev > 1 ? ((prev - 1) as 1 | 2 | 3 | 4) : prev))}
        >
          Previous
        </Button>
        {step < 4 ? (
          <Button type="button" onClick={handleNext}>
            Next
          </Button>
        ) : (
          <Button type="button" onClick={handleFinish}>
            Save character sheet
          </Button>
        )}
      </footer>
    </section>
  );
}
