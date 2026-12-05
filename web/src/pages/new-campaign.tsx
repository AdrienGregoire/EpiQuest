/*
** EPITECH PROJECT, 2026
** new-campaign.tsx
** File description:
** new campaign creation page
*/

import { useState, type FormEvent } from "react";
import { Link, useNavigate } from "react-router";
import { useCreateCampaign } from "@/api/campaigns";
import { PageTitle } from "@/components/layout/page-title";
import { Alert } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { TextAreaField } from "@/components/ui/text-area-field";
import { TextField } from "@/components/ui/text-field";
import { focusFirstInvalid, hasErrors, readField, type FieldErrors } from "@/lib/forms";
import { validateCampaignName, validateDescription } from "@/lib/validation";

const FIELDS = ["name", "description"] as const;

export function NewCampaignPage() {
  const create = useCreateCampaign();
  const navigate = useNavigate();
  const [errors, setErrors] = useState<FieldErrors<(typeof FIELDS)[number]>>({});

  function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const form = event.currentTarget;
    const data = new FormData(form);
    const name = readField(data, "name");
    const description = readField(data, "description");
    const found = { name: validateCampaignName(name), description: validateDescription(description) };

    setErrors(found);
    if (hasErrors(found)) {
      focusFirstInvalid(form, FIELDS, found);
      return;
    }
    create.mutate(
      { name: name.trim(), description: description.trim() },
      { onSuccess: (campaign) => navigate(`/campaigns/${campaign.id}`) },
    );
  }

  return (
    <>
      <PageTitle>New campaign</PageTitle>
      <Link to="/campaigns" className="text-sm font-medium text-primary underline">
        Back to campaigns
      </Link>
      <h1 className="mt-4 text-3xl font-bold">New campaign</h1>

      <form noValidate onSubmit={handleSubmit} className="mt-6 flex max-w-xl flex-col gap-4">
        <TextField label="Name" name="name" error={errors.name} />
        <TextAreaField
          label="Description"
          name="description"
          description="Optional. A few words to set the scene for your players."
          error={errors.description}
        />

        {create.error && <Alert>{create.error.message}</Alert>}

        <Button type="submit" disabled={create.isPending} className="self-start">
          {create.isPending ? "Creating…" : "Create campaign"}
        </Button>
      </form>
    </>
  );
}
