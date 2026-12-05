/*
** EPITECH PROJECT, 2026
** app-shell.test.tsx
** File description:
** app shell component tests
*/

import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { MemoryRouter } from "react-router";
import { describe, expect, it } from "vitest";
import { App } from "@/App";
import { NAV_ITEMS } from "@/app/nav";
import { a11yViolations } from "@/test/axe";

function renderApp(path = "/") {
  return render(
    <MemoryRouter initialEntries={[path]}>
      <App />
    </MemoryRouter>,
  );
}

describe("AppShell", () => {
  it("exposes the page landmarks", () => {
    renderApp();

    expect(screen.getByRole("banner")).toBeInTheDocument();
    expect(screen.getByRole("navigation", { name: "Main" })).toBeInTheDocument();
    expect(screen.getByRole("main")).toBeInTheDocument();
  });

  it("starts the tab order with a skip link that targets the main content", async () => {
    renderApp();
    await userEvent.tab();

    const skipLink = screen.getByRole("link", { name: "Skip to main content" });

    expect(skipLink).toHaveFocus();
    expect(skipLink).toHaveAttribute("href", "#main");
    expect(screen.getByRole("main")).toHaveAttribute("id", "main");
  });

  it("lists every navigation item as a link", () => {
    renderApp();
    const nav = screen.getByRole("navigation", { name: "Main" });

    for (const item of NAV_ITEMS) {
      expect(within(nav).getByRole("link", { name: item.label })).toHaveAttribute("href", item.to);
    }
  });

  it("marks the current page in the navigation", () => {
    renderApp("/campaigns");
    const nav = screen.getByRole("navigation", { name: "Main" });

    expect(within(nav).getByRole("link", { name: "Campaigns" })).toHaveAttribute("aria-current", "page");
    expect(within(nav).getByRole("link", { name: "Home" })).not.toHaveAttribute("aria-current");
  });

  it("moves the focus to the content after a navigation", async () => {
    renderApp();
    await userEvent.click(within(screen.getByRole("navigation", { name: "Main" })).getByRole("link", { name: "Campaigns" }));

    expect(screen.getByRole("heading", { level: 1, name: "Campaigns" })).toBeInTheDocument();
    await waitFor(() => expect(screen.getByRole("main")).toHaveFocus());
  });

  it("sets the document title of each page", async () => {
    renderApp("/campaigns");

    await waitFor(() => expect(document.title).toBe("Campaigns · EpiQuest"));
  });

  it("shows a not found page for unknown routes", () => {
    renderApp("/nope");

    expect(screen.getByRole("heading", { level: 1, name: "Page not found" })).toBeInTheDocument();
  });

  it("opens and closes the menu on small screens", async () => {
    const user = userEvent.setup();

    renderApp();
    const menu = screen.getByRole("button", { name: "Menu" });

    expect(menu).toHaveAttribute("aria-expanded", "false");
    expect(menu).toHaveAttribute("aria-controls", "primary-nav");

    await user.click(menu);
    expect(menu).toHaveAttribute("aria-expanded", "true");

    await user.click(within(screen.getByRole("navigation", { name: "Main" })).getByRole("link", { name: "Campaigns" }));
    expect(menu).toHaveAttribute("aria-expanded", "false");
  });

  it("switches and remembers the theme", async () => {
    renderApp();
    const toggle = screen.getByRole("button", { name: "Dark theme" });

    expect(toggle).toHaveAttribute("aria-pressed", "false");
    await userEvent.click(toggle);

    expect(toggle).toHaveAttribute("aria-pressed", "true");
    expect(document.documentElement.dataset.theme).toBe("dark");
    expect(localStorage.getItem("epiquest-theme")).toBe("dark");

    await userEvent.click(toggle);
    expect(document.documentElement.dataset.theme).toBe("light");
  });

  it.each(NAV_ITEMS.map((item) => item.to).concat("/nope"))("has one h1 and no a11y violation on %s", async (path) => {
    const { container } = renderApp(path);

    expect(screen.getAllByRole("heading", { level: 1 })).toHaveLength(1);
    expect(await a11yViolations(container)).toEqual([]);
  });
});
