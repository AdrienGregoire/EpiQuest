/*
** EPITECH PROJECT, 2026
** campaigns.tsx
** File description:
** campaigns page
*/

import { useGmCampaigns, useJoinedCampaigns } from "@/api/campaigns";
import { CampaignSection } from "@/components/campaigns/campaign-section";
import { JoinCampaignForm } from "@/components/campaigns/join-campaign-form";
import { PageTitle } from "@/components/layout/page-title";
import { ButtonLink } from "@/components/ui/button-link";

export function CampaignsPage() {
  const gmCampaigns = useGmCampaigns();
  const joinedCampaigns = useJoinedCampaigns();

  return (
    <>
      <PageTitle>Campaigns</PageTitle>
      <div className="flex flex-wrap items-center justify-between gap-3">
        <h1 className="text-3xl font-bold">Campaigns</h1>
        <ButtonLink to="/campaigns/new">New campaign</ButtonLink>
      </div>

      <CampaignSection
        title="Campaigns you run"
        query={gmCampaigns}
        emptyMessage="You don't run any campaign yet. Create one to invite your players."
      />
      <CampaignSection
        title="Campaigns you play in"
        query={joinedCampaigns}
        emptyMessage="You haven't joined any campaign yet. Ask your game master for an invite code."
      />
      <JoinCampaignForm />
    </>
  );
}
