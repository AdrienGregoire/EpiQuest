/*
** EPITECH PROJECT, 2026
** checkbox.test.tsx
** File description:
** checkbox component tests
*/

import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { Checkbox } from "@/components/ui/checkbox";
import { a11yViolations } from "@/test/axe";

describe("Checkbox", () => {
  it("is named by its label", () => {
    render(<Checkbox label="Stay signed in" />);

    expect(screen.getByRole("checkbox", { name: "Stay signed in" })).not.toBeChecked();
  });

  it("toggles with a click on the box or on the label", async () => {
    render(<Checkbox label="Stay signed in" />);
    const checkbox = screen.getByRole("checkbox", { name: "Stay signed in" });

    await userEvent.click(checkbox);
    expect(checkbox).toBeChecked();

    await userEvent.click(screen.getByText("Stay signed in"));
    expect(checkbox).not.toBeChecked();
  });

  it("toggles with the keyboard", async () => {
    const user = userEvent.setup();

    render(<Checkbox label="Stay signed in" />);
    await user.tab();
    expect(screen.getByRole("checkbox")).toHaveFocus();

    await user.keyboard(" ");
    expect(screen.getByRole("checkbox")).toBeChecked();
  });

  it("has no a11y violation", async () => {
    const { container } = render(<Checkbox label="Stay signed in" defaultChecked />);

    expect(await a11yViolations(container)).toEqual([]);
  });
});
