/*
 ** EPITECH PROJECT, 2026
 ** map-geometry.ts
 ** File description:
 ** grid geometry for the map editor
*/

import type { MapEdge } from "@/api/maps";

export type EdgePosition = Pick<MapEdge, "x" | "y" | "orientation">;
export type EdgeTool = "wall" | "door" | "erase";

export function nearestEdge(px: number, py: number, width: number, height: number): EdgePosition {
  const clamp = (value: number, max: number) => Math.min(Math.max(value, 0), max);
  const dx = Math.abs(px - Math.round(px));
  const dy = Math.abs(py - Math.round(py));

  if (dy <= dx) {
    return { orientation: "horizontal", x: clamp(Math.floor(px), width - 1), y: clamp(Math.round(py), height) };
  }
  return { orientation: "vertical", x: clamp(Math.round(px), width), y: clamp(Math.floor(py), height - 1) };
}

export function applyEdgeTool(walls: MapEdge[], at: EdgePosition, tool: EdgeTool): MapEdge[] {
  const same = (e: MapEdge) => e.x === at.x && e.y === at.y && e.orientation === at.orientation;
  const current = walls.find(same);
  const others = walls.filter((e) => !same(e));

  if (tool === "erase") return others;
  if (tool === "wall") return [...others, { ...at, kind: "wall" }];
  const state = current?.kind === "door" && current.state === "closed" ? "open" : "closed";
  return [...others, { ...at, kind: "door", state }];
}

export function clampPawn(x: number, y: number, size: number, width: number, height: number) {
  return {
    x: Math.min(Math.max(x, 0), width - size),
    y: Math.min(Math.max(y, 0), height - size),
  };
}
