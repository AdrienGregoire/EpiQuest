/*
** EPITECH PROJECT, 2026
** invite-panel.tsx
** File description:
** campaign invite panel component
*/

import { useState } from "react";
import { useCreateInvite, useInvites } from "@/api/campaigns";
import type { Invite } from "@/api/types";
import { Alert } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { formatDate } from "@/lib/format";

function InviteRow({ invite, onCopy }: { invite: Invite; onCopy: (code: string) => void }) {
  return (
    <li className="flex flex-wrap items-center gap-3">
      <code className="rounded-control bg-muted px-2 py-1 text-lg font-semibold tracking-widest text-foreground">
        {invite.code}
      </code>
      <span className="text-sm text-muted-foreground">
        Expires <time dateTime={invite.expires_at}>{formatDate(invite.expires_at)}</time>
      </span>
      <Button
        size="sm"
        variant="secondary"
        aria-label={`Copy invite code ${invite.code}`}
        onClick={() => onCopy(invite.code)}
      >
        Copy
      </Button>
    </li>
  );
}

export function InvitePanel({ campaignId }: { campaignId: string }) {
  const invites = useInvites(campaignId, true);
  const createInvite = useCreateInvite(campaignId);
  const [copyStatus, setCopyStatus] = useState("");

  async function copy(code: string) {
    try {
      await navigator.clipboard.writeText(code);
      setCopyStatus(`Invite code ${code} copied.`);
    } catch {
      setCopyStatus("Could not copy the code. Select it and copy it by hand.");
    }
  }

  return (
    <section aria-labelledby="invite-heading" className="mt-8">
      <h2 id="invite-heading" className="text-xl font-semibold">
        Invite players
      </h2>
      <p className="mt-1 max-w-prose text-muted-foreground">
        Generate a code and send it to your players: they enter it on the campaigns page to join.
      </p>

      <Button className="mt-3" disabled={createInvite.isPending} onClick={() => createInvite.mutate()}>
        {createInvite.isPending ? "Generating…" : "Generate an invite code"}
      </Button>

      {createInvite.error && <Alert className="mt-3">{createInvite.error.message}</Alert>}
      {invites.isError && <Alert className="mt-3">{invites.error.message}</Alert>}

      {invites.isSuccess && invites.data.length === 0 && (
        <p className="mt-3 text-muted-foreground">No active invite code.</p>
      )}
      {invites.isSuccess && invites.data.length > 0 && (
        <ul className="mt-3 flex flex-col gap-3">
          {invites.data.map((invite) => (
            <InviteRow key={invite.id} invite={invite} onCopy={(code) => void copy(code)} />
          ))}
        </ul>
      )}

      <p role="status" className="mt-2 min-h-6 text-sm text-muted-foreground">
        {copyStatus}
      </p>
    </section>
  );
}
