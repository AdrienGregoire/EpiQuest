/*
** EPITECH PROJECT, 2026
** campaign-detail.tsx
** File description:
** campaign detail page
*/

import { Link, useParams } from "react-router";
import { ApiError } from "@/api/client";
import { useCurrentUser } from "@/api/auth";
import { useCampaign, useMembers } from "@/api/campaigns";
import { InvitePanel } from "@/components/campaigns/invite-panel";
import { PageTitle } from "@/components/layout/page-title";
import { Alert } from "@/components/ui/alert";
import { buttonStyles } from "@/components/ui/button";
import { formatDate } from "@/lib/format";

const ROLE_LABELS = { gm: "Game master", player: "Player" } as const;

function BackLink() {
  return (
    <Link to="/campaigns" className="text-sm font-medium text-primary underline">
      Back to campaigns
    </Link>
  );
}

export function CampaignDetailPage() {
  const { id = "" } = useParams();
  const campaign = useCampaign(id);
  const members = useMembers(id);
  const { data: user } = useCurrentUser();

  if (campaign.isPending) {
    return (
      <p role="status" className="text-muted-foreground">
        Loading the campaign…
      </p>
    );
  }
  if (campaign.isError) {
    const notFound = campaign.error instanceof ApiError && (campaign.error.status === 404 || campaign.error.status === 403);

    return (
      <>
        <PageTitle>{notFound ? "Campaign not found" : "Error"}</PageTitle>
        <BackLink />
        <h1 className="mt-4 text-3xl font-bold">{notFound ? "Campaign not found" : "Something went wrong"}</h1>
        <p className="mt-2 text-muted-foreground">
          {notFound ? "It does not exist, or you are not part of it." : campaign.error.message}
        </p>
      </>
    );
  }

  const isGm = user?.id === campaign.data.gm_id;

  return (
    <>
      <PageTitle>{campaign.data.name}</PageTitle>
      <BackLink />
      <h1 className="mt-4 text-3xl font-bold">{campaign.data.name}</h1>
      <p className="mt-1 text-sm text-muted-foreground">
        {isGm ? "You are the game master." : "You are a player."} Created{" "}
        <time dateTime={campaign.data.created_at}>{formatDate(campaign.data.created_at)}</time>.
      </p>
      {campaign.data.description && <p className="mt-4 max-w-prose whitespace-pre-line">{campaign.data.description}</p>}

      <div className="mt-6 flex flex-wrap gap-3">
        <Link
          to={`/campaigns/${campaign.data.id}/character`}
          className={buttonStyles({ variant: "secondary", size: "md" })}
        >
          Character wizard &amp; sheet
        </Link>
        <Link
          to={`/campaigns/${campaign.data.id}/dice`}
          className={buttonStyles({ variant: "secondary", size: "md" })}
        >
          Dice roller
        </Link>
        {isGm && (
          <Link to={`/campaigns/${campaign.data.id}/maps`} className={buttonStyles({ variant: "secondary", size: "md" })}>
            Map editor
          </Link>
        )}
      </div>

      <section aria-labelledby="members-heading" className="mt-8">
        <h2 id="members-heading" className="text-xl font-semibold">
          Members
        </h2>
        {members.isPending && (
          <p role="status" className="mt-3 text-muted-foreground">
            Loading members…
          </p>
        )}
        {members.isError && <Alert className="mt-3">{members.error.message}</Alert>}
        {members.isSuccess && (
          <ul className="mt-3 flex flex-col gap-2">
            {members.data.map((member) => (
              <li key={member.user_id} className="flex items-center gap-3">
                <span className="font-medium">{member.username}</span>
                <span className="rounded-control border border-border px-2 py-0.5 text-sm text-muted-foreground">
                  {ROLE_LABELS[member.role]}
                </span>
              </li>
            ))}
          </ul>
        )}
      </section>

      {isGm && <InvitePanel campaignId={campaign.data.id} />}
    </>
  );
}
