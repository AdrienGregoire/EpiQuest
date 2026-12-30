/*
 ** EPITECH PROJECT, 2026
 ** map-editor.tsx
 ** File description:
 ** map editor page
*/

import { type KeyboardEvent, useState } from "react";
import { Link, useParams } from "react-router";
import { useMapEditor } from "@/api/maps";
import { PageTitle } from "@/components/layout/page-title";
import { LayerPanel } from "@/components/maps/layer-panel";
import { MapCanvas } from "@/components/maps/map-canvas";
import { Alert } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { TextField } from "@/components/ui/text-field";
import { applyEdgeTool, clampPawn, nearestEdge } from "@/lib/map-geometry";

const TOOLS = { select: "Select / move", wall: "Wall", door: "Door", erase: "Erase wall", pawn: "Add pawn" } as const;
type Tool = keyof typeof TOOLS;

const ARROWS: Record<string, [number, number]> = {
  ArrowLeft: [-1, 0],
  ArrowRight: [1, 0],
  ArrowUp: [0, -1],
  ArrowDown: [0, 1],
};

export function MapEditorPage() {
  const { id: campaignId = "", mapId = "" } = useParams();
  const editor = useMapEditor(campaignId, mapId);
  const [tool, setTool] = useState<Tool>("select");
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [layerId, setLayerId] = useState<string | null>(null);
  const [pawnName, setPawnName] = useState("Token");
  const [pawnSize, setPawnSize] = useState(1);

  const loadError = editor.map.error ?? editor.layers.error ?? editor.pawns.error;
  if (loadError) return <Alert>{loadError.message}</Alert>;
  const map = editor.map.data;
  const layers = editor.layers.data;
  const pawns = editor.pawns.data;
  if (!map || !layers || !pawns) {
    return (
      <p role="status" className="text-muted-foreground">
        Loading the map…
      </p>
    );
  }

  const activeLayer = layers.find((l) => l.id === layerId)?.id ?? layers.at(-1)?.id ?? null;
  const order = (id: string | null) => layers.findIndex((l) => l.id === id);
  const shown = pawns
    .filter((p) => layers.find((l) => l.id === p.layer_id)?.visible ?? true)
    .sort((a, b) => order(a.layer_id) - order(b.layer_id));
  const selected = shown.find((p) => p.id === selectedId);

  function move(x: number, y: number) {
    if (selected) editor.updatePawn(selected.id, clampPawn(x, y, selected.size, map!.width, map!.height));
  }

  function handlePoint(px: number, py: number) {
    const x = Math.floor(px);
    const y = Math.floor(py);

    if (tool === "select") {
      const hit = shown.findLast((p) => x >= p.x && y >= p.y && x < p.x + p.size && y < p.y + p.size);
      if (hit) setSelectedId(hit.id);
      else move(x, y);
    } else if (tool === "pawn") {
      editor.addPawn({
        name: pawnName.trim() || "Token",
        size: pawnSize,
        layer_id: activeLayer,
        ...clampPawn(x, y, pawnSize, map!.width, map!.height),
      });
    } else {
      const edge = nearestEdge(px, py, map!.width, map!.height);
      editor.setWalls((walls) => applyEdgeTool(walls, edge, tool));
    }
  }

  function handleKeyDown(event: KeyboardEvent) {
    const step = ARROWS[event.key];
    if (step && selected) {
      event.preventDefault();
      move(selected.x + step[0], selected.y + step[1]);
    }
  }

  return (
    <div className="space-y-4">
      <PageTitle>{map.name}</PageTitle>
      <Link to={`/campaigns/${campaignId}/maps`} className="text-sm font-medium text-primary underline">
        Back to maps
      </Link>
      <h1 className="text-3xl font-bold">{map.name}</h1>
      {editor.error && <Alert>{editor.error.message}</Alert>}
      <div role="toolbar" aria-label="Editor tools" className="flex flex-wrap gap-2">
        {(Object.keys(TOOLS) as Tool[]).map((key) => (
          <Button key={key} size="sm" variant={tool === key ? "primary" : "secondary"} aria-pressed={tool === key} onClick={() => setTool(key)}>
            {TOOLS[key]}
          </Button>
        ))}
      </div>
      <div className="grid gap-6 lg:grid-cols-[minmax(0,1fr)_20rem]">
        <MapCanvas map={map} pawns={shown} selectedId={selectedId} onPoint={handlePoint} onKeyDown={handleKeyDown} />
        <aside className="space-y-6">
          {tool === "pawn" && (
            <div className="space-y-2">
              <TextField label="Pawn name" value={pawnName} onChange={(e) => setPawnName(e.target.value)} maxLength={100} />
              <TextField label="Size (cells)" type="number" min={1} max={4} value={pawnSize} onChange={(e) => setPawnSize(Math.min(Math.max(Math.trunc(Number(e.target.value)) || 1, 1), 4))} />
            </div>
          )}
          {selected && (
            <section aria-labelledby="pawn-heading" className="space-y-2">
              <h2 id="pawn-heading" className="text-lg font-semibold">
                {selected.name}
              </h2>
              <p className="text-sm text-muted-foreground">
                Cell {selected.x}, {selected.y}. Click a cell or use the arrow keys to move it.
              </p>
              <label className="flex items-center gap-2 text-sm">
                <input
                  type="checkbox"
                  checked={selected.visible_to_players}
                  onChange={(e) => editor.updatePawn(selected.id, { visible_to_players: e.target.checked })}
                />
                Visible to players
              </label>
              {layers.length > 0 && (
                <label className="flex items-center gap-2 text-sm">
                  Layer
                  <select
                    value={selected.layer_id ?? ""}
                    onChange={(e) => editor.updatePawn(selected.id, { layer_id: e.target.value })}
                    className="rounded-control border border-input-border bg-background px-2 py-1"
                  >
                    <option value="" disabled>
                      None
                    </option>
                    {layers.map((l) => (
                      <option key={l.id} value={l.id}>
                        {l.name}
                      </option>
                    ))}
                  </select>
                </label>
              )}
              <Button size="sm" variant="secondary" onClick={() => editor.deletePawn(selected.id)}>
                Delete pawn
              </Button>
            </section>
          )}
          <LayerPanel
            layers={layers}
            activeId={activeLayer}
            onSelect={setLayerId}
            onAdd={editor.addLayer}
            onUpdate={editor.updateLayer}
            onDelete={editor.deleteLayer}
          />
        </aside>
      </div>
    </div>
  );
}
