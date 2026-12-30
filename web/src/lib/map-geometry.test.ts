/*
** EPITECH PROJECT, 2026
** map-geometry.test.ts
** File description:
** map geometry tests
*/

import { describe, expect, it } from "vitest";
import { applyEdgeTool, clampPawn, nearestEdge } from "@/lib/map-geometry";

describe("map geometry", () => {
  it("picks the closest edge and stays inside the map", () => {
    expect(nearestEdge(2.5, 3.1, 10, 8)).toEqual({ orientation: "horizontal", x: 2, y: 3 });
    expect(nearestEdge(9.9, 3.5, 10, 8)).toEqual({ orientation: "vertical", x: 10, y: 3 });
    expect(nearestEdge(10, 8, 10, 8)).toEqual({ orientation: "horizontal", x: 9, y: 8 });
  });

  it("adds, toggles and erases a door", () => {
    const at = { orientation: "horizontal", x: 1, y: 1 } as const;
    const closed = applyEdgeTool([], at, "door");
    const open = applyEdgeTool(closed, at, "door");

    expect(closed).toEqual([{ ...at, kind: "door", state: "closed" }]);
    expect(open).toEqual([{ ...at, kind: "door", state: "open" }]);
    expect(applyEdgeTool(open, at, "erase")).toEqual([]);
  });

  it("keeps a large pawn in the map", () => {
    expect(clampPawn(9, -1, 2, 10, 8)).toEqual({ x: 8, y: 0 });
  });
});
