/*
** EPITECH PROJECT, 2026
** campaign-card.tsx
** File description:
** campaign card component
*/

import { Link } from "react-router";
import type { Campaign } from "@/api/types";
import { Card, CardContent, CardTitle } from "@/components/ui/card";
import { formatDate } from "@/lib/format";

export function CampaignCard({ campaign }: { campaign: Campaign }) {
  return (
    <Card>
      <CardTitle as="h3">
        <Link to={`/campaigns/${campaign.id}`} className="text-primary underline underline-offset-4">
          {campaign.name}
        </Link>
      </CardTitle>
      <CardContent>
        {campaign.description && <p className="line-clamp-3">{campaign.description}</p>}
        <p className="mt-2 text-sm">
          Created <time dateTime={campaign.created_at}>{formatDate(campaign.created_at)}</time>
        </p>
      </CardContent>
    </Card>
  );
}
