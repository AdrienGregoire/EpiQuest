/*
 ** EPITECH PROJECT, 2026
 ** map-canvas.tsx
 ** File description:
 ** SVG rendering of a map
*/

import type { KeyboardEvent, MouseEvent } from "react";
import type { GameMap, Pawn } from "@/api/maps";

const CELL = 40;

type MapCanvasProps = {
  map: GameMap;
  pawns: Pawn[];
  selectedId: string | null;
  onPoint: (x: number, y: number) => void;
  onKeyDown: (event: KeyboardEvent<SVGSVGElement>) => void;
};

export function MapCanvas({ map, pawns, selectedId, onPoint, onKeyDown }: MapCanvasProps) {
  const width = map.width * CELL;
  const height = map.height * CELL;

  function handleClick(event: MouseEvent<SVGSVGElement>) {
    const box = event.currentTarget.getBoundingClientRect();
    onPoint(
      ((event.clientX - box.left) / box.width) * map.width,
      ((event.clientY - box.top) / box.height) * map.height,
    );
  }

  return (
    <div className="max-h-[70vh] overflow-auto rounded-control border border-border bg-card">
      <svg
        role="application"
        aria-label={`Map ${map.name}, ${map.width} by ${map.height} cells`}
        tabIndex={0}
        width={width}
        height={height}
        viewBox={`0 0 ${width} ${height}`}
        onClick={handleClick}
        onKeyDown={onKeyDown}
        className="block cursor-crosshair text-foreground"
      >
        {map.background_url && (
          <image href={map.background_url} width={width} height={height} preserveAspectRatio="none" />
        )}
        <defs>
          <pattern id="map-grid" width={CELL} height={CELL} patternUnits="userSpaceOnUse">
            <path d={`M ${CELL} 0 L 0 0 0 ${CELL}`} fill="none" stroke="currentColor" strokeOpacity={0.25} />
          </pattern>
        </defs>
        <rect width={width} height={height} fill="url(#map-grid)" />
        {map.walls.map((edge) => {
          const horizontal = edge.orientation === "horizontal";
          const door = edge.kind === "door";
          return (
            <line
              key={`${edge.orientation}-${edge.x}-${edge.y}`}
              data-testid={door ? `door-${edge.state}` : "wall"}
              x1={edge.x * CELL}
              y1={edge.y * CELL}
              x2={(edge.x + (horizontal ? 1 : 0)) * CELL}
              y2={(edge.y + (horizontal ? 0 : 1)) * CELL}
              className={door ? "stroke-primary" : "stroke-foreground"}
              strokeWidth={6}
              strokeDasharray={door && edge.state === "open" ? "4 8" : undefined}
            />
          );
        })}
        {pawns.map((pawn) => {
          const radius = (pawn.size * CELL) / 2;
          return (
            <g
              key={pawn.id}
              transform={`translate(${pawn.x * CELL + radius} ${pawn.y * CELL + radius})`}
              opacity={pawn.visible_to_players ? 1 : 0.5}
            >
              <title>{pawn.name}</title>
              <circle
                r={radius - 4}
                className={pawn.id === selectedId ? "fill-primary stroke-ring" : "fill-muted stroke-foreground"}
                strokeWidth={pawn.id === selectedId ? 4 : 2}
              />
              <text
                textAnchor="middle"
                dominantBaseline="central"
                className={pawn.id === selectedId ? "fill-primary-foreground" : "fill-foreground"}
              >
                {pawn.name.slice(0, 2).toUpperCase()}
              </text>
            </g>
          );
        })}
      </svg>
    </div>
  );
}
