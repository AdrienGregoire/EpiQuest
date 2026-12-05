/*
** EPITECH PROJECT, 2026
** join-campaign-form.tsx
** File description:
** join campaign form component
*/

import { useState, type FormEvent } from "react";
import { useNavigate } from "react-router";
import { useJoinCampaign } from "@/api/campaigns";
import { Button } from "@/components/ui/button";
import { Card, CardTitle } from "@/components/ui/card";
import { TextField } from "@/components/ui/text-field";
import { readField } from "@/lib/forms";
import { validateInviteCode } from "@/lib/validation";

export function JoinCampaignForm() {
  const join = useJoinCampaign();
  const navigate = useNavigate();
  const [clientError, setClientError] = useState<string>();
  const error = clientError ?? join.error?.message;

  function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const form = event.currentTarget;
    const code = readField(new FormData(form), "code");
    const found = validateInviteCode(code);

    setClientError(found);
    if (found) {
      form.querySelector("input")?.focus();
      return;
    }
    join.mutate(code.trim(), {
      onSuccess: (campaign) => navigate(`/campaigns/${campaign.id}`),
    });
  }

  return (
    <Card className="mt-10 max-w-md">
      <CardTitle>Join a campaign</CardTitle>
      <form noValidate onSubmit={handleSubmit} className="mt-3 flex flex-col gap-4">
        <TextField
          label="Invite code"
          name="code"
          autoComplete="off"
          autoCapitalize="characters"
          spellCheck={false}
          description="The 8-character code your game master sent you."
          error={error}
        />
        <Button type="submit" variant="secondary" disabled={join.isPending} className="self-start">
          {join.isPending ? "Joining…" : "Join"}
        </Button>
      </form>
    </Card>
  );
}
