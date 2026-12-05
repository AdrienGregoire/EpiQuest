/*
** EPITECH PROJECT, 2026
** campaign-section.tsx
** File description:
** campaign section component
*/

import type { UseQueryResult } from "@tanstack/react-query";
import { useId } from "react";
import type { Campaign } from "@/api/types";
import { CampaignCard } from "@/components/campaigns/campaign-card";
import { Alert } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";

type CampaignSectionProps = {
  title: string;
  emptyMessage: string;
  query: UseQueryResult<Campaign[]>;
};

export function CampaignSection({ title, emptyMessage, query }: CampaignSectionProps) {
  const headingId = useId();

  return (
    <section aria-labelledby={headingId} className="mt-8">
      <h2 id={headingId} className="text-xl font-semibold">
        {title}
      </h2>

      {query.isPending && (
        <p role="status" className="mt-3 text-muted-foreground">
          Loading campaigns…
        </p>
      )}
      {query.isError && (
        <div className="mt-3 flex flex-col items-start gap-3">
          <Alert>{query.error.message}</Alert>
          <Button variant="secondary" onClick={() => void query.refetch()}>
            Try again
          </Button>
        </div>
      )}
      {query.isSuccess && query.data.length === 0 && <p className="mt-3 text-muted-foreground">{emptyMessage}</p>}
      {query.isSuccess && query.data.length > 0 && (
        <ul className="mt-3 grid gap-4 sm:grid-cols-2">
          {query.data.map((campaign) => (
            <li key={campaign.id}>
              <CampaignCard campaign={campaign} />
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
