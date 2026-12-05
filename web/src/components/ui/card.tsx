/*
** EPITECH PROJECT, 2026
** card.tsx
** File description:
** card UI component
*/

import type { ComponentProps } from "react";
import { cn } from "@/lib/cn";

export function Card({ className, ...props }: ComponentProps<"div">) {
  return (
    <div
      className={cn("rounded-control border border-border bg-card p-5 text-card-foreground", className)}
      {...props}
    />
  );
}

export function CardTitle({
  as: Heading = "h2",
  className,
  ...props
}: ComponentProps<"h2"> & { as?: "h2" | "h3" | "h4" }) {
  return <Heading className={cn("text-lg font-semibold", className)} {...props} />;
}

export function CardContent({ className, ...props }: ComponentProps<"div">) {
  return <div className={cn("mt-2 text-muted-foreground", className)} {...props} />;
}
