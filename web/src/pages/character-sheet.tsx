/*
** EPITECH PROJECT, 2026
** character-sheet.tsx
** File description:
** Character wizard and interactive sheet page scoped to a campaign
*/

import { useState } from "react";
import { Link, useParams } from "react-router";
import type { CharacterSheet } from "@/api/types";
import { CharacterWizard } from "@/components/characters/character-wizard";
import { InteractiveCharacterSheet } from "@/components/characters/interactive-character-sheet";
import { PageTitle } from "@/components/layout/page-title";

function storageKey(campaignId: string): string {
  return `epiquest.character.${campaignId}`;
}

function loadCharacter(campaignId: string): CharacterSheet | null {
  try {
    const raw = window.localStorage.getItem(storageKey(campaignId));
    return raw ? (JSON.parse(raw) as CharacterSheet) : null;
  } catch {
    return null;
  }
}

export function CharacterSheetPage() {
  const { id: campaignId = "" } = useParams();
  const [character, setCharacter] = useState<CharacterSheet | null>(() => loadCharacter(campaignId));
  const [isEditing, setIsEditing] = useState(false);

  function saveCharacter(next: CharacterSheet) {
    setCharacter(next);
    setIsEditing(false);
    try {
      window.localStorage.setItem(storageKey(campaignId), JSON.stringify(next));
    } catch {
      // ignore storage errors
    }
  }

  function handleHpChange(nextHp: number) {
    setCharacter((prev) => {
      if (!prev) {
        return prev;
      }
      const updated = { ...prev, hpCurrent: nextHp };
      try {
        window.localStorage.setItem(storageKey(campaignId), JSON.stringify(updated));
      } catch {
        // ignore storage errors
      }
      return updated;
    });
  }

  return (
    <div className="space-y-6">
      <PageTitle>{character ? character.name : "Character sheet"}</PageTitle>
      <Link to={`/campaigns/${campaignId}`} className="text-sm font-medium text-primary underline">
        Back to campaign
      </Link>

      {!character || isEditing ? (
        <CharacterWizard
          campaignId={campaignId}
          initialCharacter={character ?? undefined}
          onSave={saveCharacter}
          onCancel={character ? () => setIsEditing(false) : undefined}
        />
      ) : (
        <InteractiveCharacterSheet
          character={character}
          onEdit={() => setIsEditing(true)}
          onHpChange={handleHpChange}
        />
      )}
    </div>
  );
}
