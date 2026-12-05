/*
** EPITECH PROJECT, 2026
** text-area-field.tsx
** File description:
** textarea field UI component
*/

import { Field } from "@base-ui/react/field";
import type { ComponentProps } from "react";
import { CONTROL_CLASSES, ERROR_CLASSES, HELP_CLASSES, LABEL_CLASSES } from "@/components/ui/control-styles";
import { cn } from "@/lib/cn";

export type TextAreaFieldProps = Omit<ComponentProps<"textarea">, "className"> & {
  label: string;
  description?: string;
  error?: string;
  className?: string;
};

export function TextAreaField({ label, description, error, className, rows = 4, ...textareaProps }: TextAreaFieldProps) {
  return (
    <Field.Root invalid={Boolean(error)} className={cn("flex flex-col gap-1.5", className)}>
      <Field.Label className={LABEL_CLASSES}>{label}</Field.Label>
      <Field.Control render={<textarea rows={rows} className={cn(CONTROL_CLASSES, "py-2")} {...textareaProps} />} />
      {description && <Field.Description className={HELP_CLASSES}>{description}</Field.Description>}
      {error && (
        <Field.Error match className={ERROR_CLASSES}>
          {error}
        </Field.Error>
      )}
    </Field.Root>
  );
}
