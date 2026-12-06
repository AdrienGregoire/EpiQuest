/*
** EPITECH PROJECT, 2026
** logo.tsx
** File description:
** Iron & Spell brand mark component
*/

import { cn } from "@/lib/cn";

type Palette = {
  ring: string;
  branch: string;
  branchAccent: string;
  blade: string;
  guard: string;
  grip: string;
  pommel: string;
};

const LIGHT_PALETTE: Palette = {
  ring: "#7D6A4C",
  branch: "#C9C2B4",
  branchAccent: "#8A7A5C",
  blade: "#D9D3C6",
  guard: "#6E0E0C",
  grip: "#2A2522",
  pommel: "#7D6A4C",
};

const DARK_PALETTE: Palette = {
  ring: "#A79A85",
  branch: "#C9C2B4",
  branchAccent: "#AFA594",
  blade: "#ECE9E4",
  guard: "#9C1F12",
  grip: "#3B332C",
  pommel: "#A79A85",
};

/** The crossed branch and blade mark, simplified from the full logo for legibility at small sizes. */
function Mark({ palette, className }: { palette: Palette; className?: string }) {
  return (
    <svg viewBox="0 0 64 64" className={className}>
      <circle cx="32" cy="32" r="27" fill="none" stroke={palette.ring} strokeWidth="3" />
      <g transform="translate(32 32) rotate(-45)">
        <path
          d="M-3.5 -24 C-3.5 -10 -2.6 6 -2.6 20 L2.6 20 C2.6 6 3.5 -10 3.5 -24 C2 -27 -2 -27 -3.5 -24 Z"
          fill={palette.branch}
        />
        <circle cx="0" cy="-6" r="2.6" fill={palette.branchAccent} />
        <circle cx="0" cy="9" r="2.6" fill={palette.branchAccent} />
      </g>
      <g transform="translate(32 32) rotate(45)">
        <rect x="-3" y="-26" width="6" height="34" rx="1.5" fill={palette.blade} />
        <rect x="-10" y="-3" width="20" height="5" rx="1.5" fill={palette.guard} />
        <rect x="-4" y="2" width="8" height="17" rx="1.5" fill={palette.grip} />
        <circle cx="0" cy="23" r="4.5" fill={palette.pommel} />
      </g>
    </svg>
  );
}

/**
 * The product mark. It is decorative (aria-hidden): the product name written
 * next to it is the accessible label.
 */
export function Logo({ className }: { className?: string }) {
  return (
    <span aria-hidden="true" className={cn("inline-flex size-8 shrink-0", className)}>
      <Mark palette={LIGHT_PALETTE} className="size-full dark:hidden" />
      <Mark palette={DARK_PALETTE} className="hidden size-full dark:block" />
    </span>
  );
}
