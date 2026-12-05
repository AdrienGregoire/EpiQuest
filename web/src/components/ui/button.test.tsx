/*
** EPITECH PROJECT, 2026
** button.test.tsx
** File description:
** button component tests
*/

import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { Button } from "@/components/ui/button";
import { a11yViolations } from "@/test/axe";

describe("Button", () => {
  it("is a button with an accessible name that reacts to clicks", async () => {
    const onClick = vi.fn();

    render(<Button onClick={onClick}>Roll</Button>);
    await userEvent.click(screen.getByRole("button", { name: "Roll" }));

    expect(onClick).toHaveBeenCalledOnce();
  });

  it("can be used with the keyboard", async () => {
    const onClick = vi.fn();
    const user = userEvent.setup();

    render(<Button onClick={onClick}>Roll</Button>);
    await user.tab();
    expect(screen.getByRole("button", { name: "Roll" })).toHaveFocus();

    await user.keyboard("{Enter}");
    await user.keyboard(" ");
    expect(onClick).toHaveBeenCalledTimes(2);
  });

  it("does nothing when disabled", async () => {
    const onClick = vi.fn();

    render(
      <Button disabled onClick={onClick}>
        Roll
      </Button>,
    );
    const button = screen.getByRole("button", { name: "Roll" });

    expect(button).toBeDisabled();
    await userEvent.click(button);
    expect(onClick).not.toHaveBeenCalled();
  });

  it.each(["primary", "secondary", "ghost", "danger"] as const)("has no a11y violation (%s)", async (variant) => {
    const { container } = render(<Button variant={variant}>Roll</Button>);

    expect(await a11yViolations(container)).toEqual([]);
  });
});
