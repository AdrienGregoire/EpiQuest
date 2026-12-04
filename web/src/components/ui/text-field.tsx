import { Field } from "@base-ui/react/field";
import type { ComponentProps } from "react";

import { cn } from "@/lib/cn";

export type TextFieldProps = Omit<ComponentProps<typeof Field.Control>, "className"> & {
  label: string;
  description?: string;
  error?: string;
  className?: string;
};

export function TextField({ label, description, error, className, ...inputProps }: TextFieldProps) {
  return (
    <Field.Root invalid={Boolean(error)} className={cn("flex flex-col gap-1.5", className)}>
      <Field.Label className="text-sm font-medium">{label}</Field.Label>
      <Field.Control
        className="min-h-11 rounded-control border border-input-border bg-card px-3 text-card-foreground placeholder:text-muted-foreground data-[invalid]:border-danger"
        {...inputProps}
      />
      {description && (
        <Field.Description className="text-sm text-muted-foreground">{description}</Field.Description>
      )}
      {error && (
        <Field.Error match className="text-sm font-medium text-danger">
          {error}
        </Field.Error>
      )}
    </Field.Root>
  );
}
