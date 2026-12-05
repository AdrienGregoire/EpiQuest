/*
** EPITECH PROJECT, 2026
** text-area-field.test.tsx
** File description:
** textarea field component tests
*/

import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { TextAreaField } from "@/components/ui/text-area-field";
import { a11yViolations } from "@/test/axe";

describe("TextAreaField", () => {
  it("is a multi-line textbox named by its label", async () => {
    render(<TextAreaField label="Description" name="description" />);
    const textarea = screen.getByRole("textbox", { name: "Description" });

    expect(textarea.tagName).toBe("TEXTAREA");
    await userEvent.type(textarea, "line one{enter}line two");
    expect(textarea).toHaveValue("line one\nline two");
  });

  it("links the description and the error to the textarea", () => {
    render(<TextAreaField label="Description" description="Optional." error="Use at most 2000 characters." />);
    const textarea = screen.getByRole("textbox", { name: "Description" });

    expect(textarea).toBeInvalid();
    expect(textarea).toHaveAccessibleDescription("Optional. Use at most 2000 characters.");
  });

  it("has no a11y violation", async () => {
    const { container } = render(<TextAreaField label="Description" description="Optional." />);

    expect(await a11yViolations(container)).toEqual([]);
  });
});
