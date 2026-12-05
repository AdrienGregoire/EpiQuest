/*
** EPITECH PROJECT, 2026
** dialog.test.tsx
** File description:
** dialog component tests
*/

import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { Button } from "@/components/ui/button";
import { Dialog } from "@/components/ui/dialog";
import { a11yViolations } from "@/test/axe";

function renderDialog() {
  render(
    <Dialog
      trigger={<Button>Open</Button>}
      title="Leave the campaign?"
      description="You can join again later."
    />,
  );
}

describe("Dialog", () => {
  it("is closed until the trigger is activated", () => {
    renderDialog();

    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  });

  it("opens as a named dialog and moves focus inside it", async () => {
    renderDialog();
    await userEvent.click(screen.getByRole("button", { name: "Open" }));

    const dialog = await screen.findByRole("dialog", { name: "Leave the campaign?" });

    expect(dialog).toHaveAccessibleDescription("You can join again later.");
    await waitFor(() => expect(dialog).toContainElement(document.activeElement as HTMLElement));
  });

  it("closes with Escape and gives the focus back to the trigger", async () => {
    const user = userEvent.setup();

    renderDialog();
    const trigger = screen.getByRole("button", { name: "Open" });

    await user.click(trigger);
    await screen.findByRole("dialog");
    await user.keyboard("{Escape}");

    await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
    await waitFor(() => expect(trigger).toHaveFocus());
  });

  it("closes with its Close button", async () => {
    const user = userEvent.setup();

    renderDialog();
    await user.click(screen.getByRole("button", { name: "Open" }));
    await user.click(await screen.findByRole("button", { name: "Close" }));

    await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
  });

  it("has no a11y violation while open", async () => {
    renderDialog();
    await userEvent.click(screen.getByRole("button", { name: "Open" }));
    await screen.findByRole("dialog");

    expect(await a11yViolations(document.body)).toEqual([]);
  });
});
