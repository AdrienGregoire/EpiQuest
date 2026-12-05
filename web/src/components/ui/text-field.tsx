/*
** EPITECH PROJECT, 2026
** text-field.tsx
** File description:
** text field UI component
*/

import { Field } from "@base-ui/react/field";
import type { ComponentProps } from "react";
import { CONTROL_CLASSES, ERROR_CLASSES, HELP_CLASSES, LABEL_CLASSES } from "@/components/ui/control-styles";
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
      <Field.Label className={LABEL_CLASSES}>{label}</Field.Label>
      <Field.Control className={CONTROL_CLASSES} {...inputProps} />
      {description && <Field.Description className={HELP_CLASSES}>{description}</Field.Description>}
      {error && (
        <Field.Error match className={ERROR_CLASSES}>
          {error}
        </Field.Error>
      )}
    </Field.Root>
  );
}
