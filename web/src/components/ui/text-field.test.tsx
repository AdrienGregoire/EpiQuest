/*
** EPITECH PROJECT, 2026
** text-field.test.tsx
** File description:
** text field component tests
*/

import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { TextField } from "@/components/ui/text-field";
import { a11yViolations } from "@/test/axe";

describe("TextField", () => {
  it("labels its input", () => {
    render(<TextField label="Character name" />);

    expect(screen.getByRole("textbox", { name: "Character name" })).toBeInTheDocument();
  });

  it("links the description to the input", () => {
    render(<TextField label="Character name" description="How your character is known." />);

    expect(screen.getByRole("textbox", { name: "Character name" })).toHaveAccessibleDescription(
      "How your character is known.",
    );
  });

  it("flags the input as invalid and links the error to it", () => {
    render(<TextField label="Email" error="Enter a valid email address." />);
    const input = screen.getByRole("textbox", { name: "Email" });

    expect(input).toBeInvalid();
    expect(input).toHaveAccessibleDescription("Enter a valid email address.");
  });

  it("is valid without an error", () => {
    render(<TextField label="Email" />);

    expect(screen.getByRole("textbox", { name: "Email" })).toBeValid();
  });

  it("has no a11y violation", async () => {
    const { container } = render(
      <>
        <TextField label="Character name" description="How your character is known." />
        <TextField label="Email" error="Enter a valid email address." />
      </>,
    );

    expect(await a11yViolations(container)).toEqual([]);
  });
});
