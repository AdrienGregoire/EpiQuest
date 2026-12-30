/*
 ** EPITECH PROJECT, 2026
 ** maps.tsx
 ** File description:
 ** campaign maps list and creation
*/

import { useState } from "react";
import { Link, useNavigate, useParams } from "react-router";
import { useCreateMap, useMaps } from "@/api/maps";
import { PageTitle } from "@/components/layout/page-title";
import { Alert } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { TextField } from "@/components/ui/text-field";

export function MapsPage() {
  const { id: campaignId = "" } = useParams();
  const maps = useMaps(campaignId);
  const create = useCreateMap(campaignId);
  const navigate = useNavigate();
  const [name, setName] = useState("");
  const [width, setWidth] = useState("20");
  const [height, setHeight] = useState("15");
  const [background, setBackground] = useState("");

  function submit() {
    create.mutate(
      { name, width: Number(width), height: Number(height), background_url: background || undefined },
      { onSuccess: (map) => navigate(`/campaigns/${campaignId}/maps/${map.id}`) },
    );
  }

  return (
    <div className="space-y-6">
      <PageTitle>Maps</PageTitle>
      <Link to={`/campaigns/${campaignId}`} className="text-sm font-medium text-primary underline">
        Back to campaign
      </Link>
      <h1 className="text-3xl font-bold">Maps</h1>
      {maps.isError && <Alert>{maps.error.message}</Alert>}
      {maps.isPending && (
        <p role="status" className="text-muted-foreground">
          Loading maps…
        </p>
      )}
      {maps.data?.length === 0 && <p className="text-muted-foreground">No map yet.</p>}
      <ul className="space-y-2">
        {maps.data?.map((map) => (
          <li key={map.id}>
            <Link to={`/campaigns/${campaignId}/maps/${map.id}`} className="font-medium text-primary underline">
              {map.name}
            </Link>{" "}
            <span className="text-sm text-muted-foreground">
              {map.width} × {map.height}
            </span>
          </li>
        ))}
      </ul>
      <section aria-labelledby="new-map-heading" className="max-w-sm space-y-3">
        <h2 id="new-map-heading" className="text-xl font-semibold">
          New map
        </h2>
        {create.isError && <Alert>{create.error.message}</Alert>}
        <TextField label="Name" value={name} onChange={(e) => setName(e.target.value)} maxLength={100} />
        <TextField label="Width (cells)" type="number" min={1} value={width} onChange={(e) => setWidth(e.target.value)} />
        <TextField label="Height (cells)" type="number" min={1} value={height} onChange={(e) => setHeight(e.target.value)} />
        <TextField label="Background image URL (optional)" type="url" value={background} onChange={(e) => setBackground(e.target.value)} />
        <Button onClick={submit} disabled={!name.trim() || create.isPending}>
          Create map
        </Button>
      </section>
    </div>
  );
}
