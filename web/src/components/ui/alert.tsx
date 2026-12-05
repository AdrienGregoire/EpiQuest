/*
** EPITECH PROJECT, 2026
** alert.tsx
** File description:
** alert UI component
*/

import type { ComponentProps } from "react";
import { cn } from "@/lib/cn";

export function Alert({ className, children, ...props }: ComponentProps<"div">) {
  return (
    <div
      role="alert"
      className={cn("flex items-start gap-2 rounded-control border border-danger bg-card p-3 text-sm text-card-foreground", className)}
      {...props}
    >
      <svg
        aria-hidden="true"
        viewBox="0 0 24 24"
        className="mt-0.5 size-5 shrink-0 text-danger"
        fill="none"
        stroke="currentColor"
        strokeWidth="2"
      >
        <circle cx="12" cy="12" r="9" />
        <path d="M12 7v6M12 16.5v.5" />
      </svg>
      <div>{children}</div>
    </div>
  );
}
