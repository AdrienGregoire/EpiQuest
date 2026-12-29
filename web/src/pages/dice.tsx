/*
** EPITECH PROJECT, 2026
** dice.tsx
** File description:
** Campaign dice roller page
*/

import { Link, useParams } from "react-router";
import { DiceRoller } from "@/components/dice/dice-roller";
import { PageTitle } from "@/components/layout/page-title";

export function DicePage() {
  const { id: campaignId = "" } = useParams();

  return (
    <div className="space-y-6">
      <PageTitle>Dice roller</PageTitle>
      <Link to={`/campaigns/${campaignId}`} className="text-sm font-medium text-primary underline">
        Back to campaign
      </Link>
      <header>
        <h1 className="text-3xl font-bold">Dice roller</h1>
        <p className="mt-1 text-sm text-muted-foreground">
          Server-verified rolls with full session history and probability breakdown.
        </p>
      </header>
      <DiceRoller campaignId={campaignId} />
    </div>
  );
}
