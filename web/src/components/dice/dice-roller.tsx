/*
** EPITECH PROJECT, 2026
** dice-roller.tsx
** File description:
** Interactive dice roller with notation input, probabilities, history and reduced-motion support
*/

import { useEffect, useState, type FormEvent } from "react";
import { getCampaignRolls, getDiceProbability, rollCampaignDice } from "@/api/rolls";
import type { ProbabilityResponse, RollResponse, RollVisibility } from "@/api/types";
import { ProbabilityPanel } from "@/components/dice/probability-panel";
import { Alert } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { TextField } from "@/components/ui/text-field";
import { useReducedMotion } from "@/lib/use-reduced-motion";

export type DiceRollerProps = {
  campaignId: string;
};

const QUICK_NOTATIONS = ["1d20", "2d6+3", "4d6kh3", "1d8+2", "8d6"] as const;

const VISIBILITY_LABELS: Record<RollVisibility, string> = {
  public: "Public",
  private: "Private (me & GM)",
  hidden: "Hidden (GM only)",
};

type HistoryState = {
  campaignId: string | null;
  items: RollResponse[];
  error: string | null;
};

export function DiceRoller({ campaignId }: DiceRollerProps) {
  const osReducedMotion = useReducedMotion();
  const [disableAnimations, setDisableAnimations] = useState(false);
  const animationsDisabled = osReducedMotion || disableAnimations;

  const [notation, setNotation] = useState("1d20");
  const [visibility, setVisibility] = useState<RollVisibility>("public");
  const [historyState, setHistoryState] = useState<HistoryState>({
    campaignId: null,
    items: [],
    error: null,
  });
  const [probability, setProbability] = useState<ProbabilityResponse | null>(null);
  const [latestRoll, setLatestRoll] = useState<RollResponse | null>(null);

  const [isRolling, setIsRolling] = useState(false);
  const [isAnalyzing, setIsAnalyzing] = useState(false);
  const [isPulsing, setIsPulsing] = useState(false);

  const [rollError, setRollError] = useState<string | null>(null);
  const [probError, setProbError] = useState<string | null>(null);
  const [announcement, setAnnouncement] = useState("");

  const isLoadingHistory = historyState.campaignId !== campaignId;
  const history = historyState.items;
  const historyError = historyState.error;

  useEffect(() => {
    let active = true;

    getCampaignRolls(campaignId, { limit: 50 })
      .then((items) => {
        if (active) {
          setHistoryState({ campaignId, items, error: null });
        }
      })
      .catch((err) => {
        if (active) {
          setHistoryState((prev) => ({
            campaignId,
            items: prev.campaignId === campaignId ? prev.items : [],
            error: err instanceof Error ? err.message : "Unable to load roll history.",
          }));
        }
      });

    return () => {
      active = false;
    };
  }, [campaignId]);

  async function handleRoll(event: FormEvent) {
    event.preventDefault();
    const trimmed = notation.trim();

    if (!trimmed) {
      setRollError("Enter a dice notation (for example 2d6+3).");
      return;
    }

    setRollError(null);
    setIsRolling(true);

    try {
      const response = await rollCampaignDice(campaignId, { notation: trimmed, visibility });
      setLatestRoll(response);
      setHistoryState((prev) => ({
        campaignId,
        items: [response, ...(prev.campaignId === campaignId ? prev.items : [])],
        error: null,
      }));

      if (response.total !== null) {
        setAnnouncement(`Rolled ${response.notation ?? trimmed}: total ${response.total}.`);
      } else {
        setAnnouncement("Hidden roll recorded.");
      }

      if (!animationsDisabled) {
        setIsPulsing(true);
        window.setTimeout(() => setIsPulsing(false), 350);
      }
    } catch (err) {
      setRollError(err instanceof Error ? err.message : "Invalid dice notation.");
    } finally {
      setIsRolling(false);
    }
  }

  async function handleAnalyze() {
    const trimmed = notation.trim();

    if (!trimmed) {
      setProbError("Enter a dice notation to calculate probabilities.");
      return;
    }

    setProbError(null);
    setIsAnalyzing(true);

    try {
      const data = await getDiceProbability(trimmed);
      setProbability(data);
      setAnnouncement(
        `Probabilities for ${data.notation}: min ${data.min}, max ${data.max}, mean ${data.mean.toFixed(2)}.`,
      );
    } catch (err) {
      setProbError(err instanceof Error ? err.message : "Unable to analyze this notation.");
    } finally {
      setIsAnalyzing(false);
    }
  }

  return (
    <div className="space-y-6">
      <div className="sr-only" aria-live="polite">
        {announcement}
      </div>

      <form
        onSubmit={handleRoll}
        className="space-y-4 rounded-control border border-input-border bg-card p-4"
        noValidate
      >
        <div className="grid gap-4 sm:grid-cols-[1fr_14rem]">
          <TextField
            label="Dice notation"
            name="notation"
            value={notation}
            onChange={(e) => setNotation(e.target.value)}
            placeholder="e.g. 2d6+3, 4d6kh3"
            description="Supports modifiers, keep-highest (kh), advantage/disadvantage, exploding dice."
            error={rollError ?? undefined}
            maxLength={100}
          />

          <label className="flex flex-col gap-1.5">
            <span className="text-sm font-medium text-foreground">Visibility</span>
            <select
              value={visibility}
              onChange={(e) => setVisibility(e.target.value as RollVisibility)}
              className="min-h-11 rounded-control border border-input-border bg-card px-3 text-card-foreground"
            >
              {(Object.keys(VISIBILITY_LABELS) as RollVisibility[]).map((key) => (
                <option key={key} value={key}>
                  {VISIBILITY_LABELS[key]}
                </option>
              ))}
            </select>
          </label>
        </div>

        <div className="flex flex-wrap gap-2" role="group" aria-label="Quick dice notations">
          {QUICK_NOTATIONS.map((expr) => (
            <Button
              key={expr}
              type="button"
              variant="secondary"
              size="sm"
              onClick={() => setNotation(expr)}
            >
              {expr}
            </Button>
          ))}
        </div>

        <div className="flex flex-wrap items-center justify-between gap-3 pt-1">
          <div className="flex flex-wrap gap-2">
            <Button type="submit" disabled={isRolling} aria-busy={isRolling || undefined}>
              {isRolling ? "Rolling…" : "Roll dice"}
            </Button>
            <Button
              type="button"
              variant="secondary"
              disabled={isAnalyzing}
              aria-busy={isAnalyzing || undefined}
              onClick={handleAnalyze}
            >
              {isAnalyzing ? "Calculating…" : "Show probabilities"}
            </Button>
          </div>

          <label className="flex cursor-pointer items-center gap-2 text-sm text-muted-foreground">
            <input
              type="checkbox"
              checked={animationsDisabled}
              disabled={osReducedMotion}
              onChange={(e) => setDisableAnimations(e.target.checked)}
            />
            <span>
              Disable animations
              {osReducedMotion ? " (system preference)" : ""}
            </span>
          </label>
        </div>
      </form>

      {probError && <Alert>{probError}</Alert>}

      {latestRoll && (
        <section
          aria-label="Latest roll result"
          className={`rounded-control border border-input-border bg-card p-5 text-center transition-transform ${
            isPulsing && !animationsDisabled ? "scale-[1.02]" : ""
          }`}
        >
          <p className="text-xs uppercase text-muted-foreground">
            {latestRoll.notation ?? "Hidden roll"} · {VISIBILITY_LABELS[latestRoll.visibility]}
          </p>
          <p className="mt-1 text-5xl font-bold tabular-nums">
            {latestRoll.total !== null ? latestRoll.total : "•••"}
          </p>
          <p className="mt-1 text-xs text-muted-foreground">
            Rolled by {latestRoll.username} at {new Date(latestRoll.created_at).toLocaleTimeString()}
          </p>
        </section>
      )}

      {probability && <ProbabilityPanel data={probability} />}

      <section
        aria-labelledby="history-heading"
        className="space-y-3 rounded-control border border-input-border bg-card p-4"
      >
        <h2 id="history-heading" className="text-xl font-semibold">
          Session roll history
        </h2>

        {isLoadingHistory && (
          <p role="status" className="text-sm text-muted-foreground">
            Loading history…
          </p>
        )}
        {historyError && <Alert>{historyError}</Alert>}
        {!isLoadingHistory && !historyError && history.length === 0 && (
          <p className="text-sm text-muted-foreground">No rolls yet in this campaign.</p>
        )}

        {history.length > 0 && (
          <ul className="divide-y divide-border text-sm">
            {history.map((item) => (
              <li key={item.id} className="flex flex-wrap items-center justify-between gap-2 py-2">
                <div>
                  <span className="font-semibold tabular-nums">
                    {item.total !== null ? item.total : "Hidden"}
                  </span>{" "}
                  <span className="text-muted-foreground">
                    {item.notation ? `(${item.notation})` : ""} — {item.username}
                  </span>
                </div>
                <div className="flex items-center gap-2 text-xs text-muted-foreground">
                  <span className="rounded-control border border-border px-2 py-0.5">
                    {VISIBILITY_LABELS[item.visibility]}
                  </span>
                  <time dateTime={item.created_at}>{new Date(item.created_at).toLocaleTimeString()}</time>
                </div>
              </li>
            ))}
          </ul>
        )}
      </section>
    </div>
  );
}
