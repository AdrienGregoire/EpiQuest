/*
** EPITECH PROJECT, 2026
** alert.test.tsx
** File description:
** alert component tests
*/

import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { Alert } from "@/components/ui/alert";
import { a11yViolations } from "@/test/axe";

describe("Alert", () => {
  it("is announced as an alert and shows its message", () => {
    render(<Alert>Invalid email or password</Alert>);

    expect(screen.getByRole("alert")).toHaveTextContent("Invalid email or password");
  });

  it("has no a11y violation", async () => {
    const { container } = render(<Alert>Invalid email or password</Alert>);

    expect(await a11yViolations(container)).toEqual([]);
  });
});
