/*
** EPITECH PROJECT, 2026
** logo.tsx
** File description:
** EpiQuest brand logo component
*/

import { cn } from "@/lib/cn";

/**
 * TODO(charte): placeholder for the product logo. It is decorative
 * (aria-hidden): the product name written next to it is the accessible label.
 */
export function Logo({ className }: { className?: string }) {
  return (
    <span
      aria-hidden="true"
      className={cn(
        "inline-flex size-8 shrink-0 items-center justify-center rounded-control border border-dashed border-input-border text-[0.6rem] text-muted-foreground",
        className,
      )}
    >
      logo
    </span>
  );
}
