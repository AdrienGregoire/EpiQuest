/*
** EPITECH PROJECT, 2026
** probability-panel.tsx
** File description:
** Displays min, max, mean and outcome distribution for a dice expression
*/

import type { ProbabilityResponse } from "@/api/types";

export type ProbabilityPanelProps = {
  data: ProbabilityResponse;
};

export function ProbabilityPanel({ data }: ProbabilityPanelProps) {
  const peak = data.distribution.reduce((max, point) => Math.max(max, point.probability), 0);

  return (
    <section
      aria-labelledby="probability-heading"
      className="space-y-4 rounded-control border border-input-border bg-card p-4"
    >
      <div className="flex flex-wrap items-baseline justify-between gap-2">
        <h2 id="probability-heading" className="text-xl font-semibold">
          Probabilities — {data.notation}
        </h2>
      </div>

      <dl className="grid grid-cols-3 gap-3 text-center">
        <div className="rounded-control border border-border p-2">
          <dt className="text-xs uppercase text-muted-foreground">Min</dt>
          <dd className="text-xl font-bold">{data.min}</dd>
        </div>
        <div className="rounded-control border border-border p-2">
          <dt className="text-xs uppercase text-muted-foreground">Mean</dt>
          <dd className="text-xl font-bold">{data.mean.toFixed(2)}</dd>
        </div>
        <div className="rounded-control border border-border p-2">
          <dt className="text-xs uppercase text-muted-foreground">Max</dt>
          <dd className="text-xl font-bold">{data.max}</dd>
        </div>
      </dl>

      <div className="space-y-1.5" role="list" aria-label="Outcome distribution">
        {data.distribution.map((point) => {
          const percent = point.probability * 100;
          const widthPercent = peak > 0 ? (point.probability / peak) * 100 : 0;

          return (
            <div key={point.value} role="listitem" className="grid grid-cols-[3rem_1fr_4rem] items-center gap-2 text-sm">
              <span className="font-medium tabular-nums">{point.value}</span>
              <div className="h-3 w-full overflow-hidden rounded-control bg-muted" aria-hidden="true">
                <div
                  className="h-full bg-primary transition-[width] duration-200"
                  style={{ width: `${widthPercent}%` }}
                />
              </div>
              <span className="text-right text-xs text-muted-foreground tabular-nums">{percent.toFixed(1)}%</span>
            </div>
          );
        })}
      </div>
    </section>
  );
}
