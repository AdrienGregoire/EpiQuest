/*
** EPITECH PROJECT, 2026
** checkbox.tsx
** File description:
** checkbox UI component
*/

import { Checkbox as BaseCheckbox } from "@base-ui/react/checkbox";
import type { ComponentProps } from "react";
import { cn } from "@/lib/cn";

export type CheckboxProps = Omit<ComponentProps<typeof BaseCheckbox.Root>, "className" | "children"> & {
  label: string;
  className?: string;
};

export function Checkbox({ label, className, ...props }: CheckboxProps) {
  return (
    <label className={cn("flex min-h-11 items-center gap-3", className)}>
      <BaseCheckbox.Root
        className="flex size-6 shrink-0 items-center justify-center rounded-control border border-input-border bg-card text-primary-foreground data-[checked]:border-primary data-[checked]:bg-primary"
        {...props}
      >
        <BaseCheckbox.Indicator className="flex data-[unchecked]:hidden">
          <svg
            aria-hidden="true"
            viewBox="0 0 16 16"
            className="size-4"
            fill="none"
            stroke="currentColor"
            strokeWidth="2"
          >
            <path d="m2.5 8.5 4 4 7-9" />
          </svg>
        </BaseCheckbox.Indicator>
      </BaseCheckbox.Root>
      {label}
    </label>
  );
}
