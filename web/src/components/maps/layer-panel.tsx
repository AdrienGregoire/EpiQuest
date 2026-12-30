/*
 ** EPITECH PROJECT, 2026
 ** layer-panel.tsx
 ** File description:
 ** layer list of the map editor
*/

import { useState } from "react";
import type { Layer } from "@/api/maps";
import { Button } from "@/components/ui/button";
import { TextField } from "@/components/ui/text-field";

type LayerPanelProps = {
  layers: Layer[];
  activeId: string | null;
  onSelect: (id: string) => void;
  onAdd: (name: string) => void;
  onUpdate: (id: string, body: Partial<Omit<Layer, "id">>) => void;
  onDelete: (id: string) => void;
};

export function LayerPanel({ layers, activeId, onSelect, onAdd, onUpdate, onDelete }: LayerPanelProps) {
  const [name, setName] = useState("");
  const ordered = [...layers].reverse();

  function swap(a: Layer, b: Layer) {
    onUpdate(a.id, { z_index: b.z_index });
    onUpdate(b.id, { z_index: a.z_index });
  }

  return (
    <section aria-labelledby="layers-heading" className="space-y-2">
      <h2 id="layers-heading" className="text-lg font-semibold">
        Layers
      </h2>
      <ul className="space-y-2">
        {ordered.map((layer, i) => (
          <li key={layer.id} className="flex flex-wrap items-center gap-2">
            <input
              type="radio"
              name="active-layer"
              aria-label={`Place pawns on ${layer.name}`}
              checked={layer.id === activeId}
              onChange={() => onSelect(layer.id)}
            />
            <input
              key={layer.name}
              aria-label={`Name of ${layer.name}`}
              defaultValue={layer.name}
              maxLength={100}
              onBlur={(e) => {
                const next = e.target.value.trim();
                if (next && next !== layer.name) onUpdate(layer.id, { name: next });
              }}
              className="w-32 rounded-control border border-input-border bg-background px-2 py-1 text-sm"
            />
            <Button
              size="sm"
              variant="secondary"
              aria-pressed={!layer.visible}
              onClick={() => onUpdate(layer.id, { visible: !layer.visible })}
            >
              {layer.visible ? "Hide" : "Show"}
            </Button>
            <Button size="sm" variant="secondary" aria-label={`Move ${layer.name} up`} disabled={i === 0} onClick={() => swap(layer, ordered[i - 1]!)}>
              ↑
            </Button>
            <Button size="sm" variant="secondary" aria-label={`Move ${layer.name} down`} disabled={i === ordered.length - 1} onClick={() => swap(layer, ordered[i + 1]!)}>
              ↓
            </Button>
            <Button size="sm" variant="secondary" aria-label={`Delete ${layer.name}`} onClick={() => onDelete(layer.id)}>
              ✕
            </Button>
          </li>
        ))}
      </ul>
      <TextField label="New layer" value={name} onChange={(e) => setName(e.target.value)} maxLength={100} />
      <Button
        size="sm"
        disabled={!name.trim()}
        onClick={() => {
          onAdd(name.trim());
          setName("");
        }}
      >
        Add layer
      </Button>
    </section>
  );
}
