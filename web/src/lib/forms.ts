/*
** EPITECH PROJECT, 2026
** forms.ts
** File description:
** form state and field helpers
*/

export type FieldErrors<Name extends string> = Partial<Record<Name, string>>;

export function readField(data: FormData, name: string): string {
  const value = data.get(name);

  return typeof value === "string" ? value : "";
}

export function focusFirstInvalid<Name extends string>(
  form: HTMLFormElement,
  order: readonly Name[],
  errors: FieldErrors<Name>,
): void {
  for (const name of order) {
    if (errors[name]) {
      const element = form.elements.namedItem(name);

      if (element instanceof HTMLElement) element.focus();
      return;
    }
  }
}

export function hasErrors(errors: object): boolean {
  return Object.values(errors).some(Boolean);
}
