/*
** EPITECH PROJECT, 2026
** app-shell.test.tsx
** File description:
** app shell component tests
*/

import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { PRODUCT_NAME } from "@/app/brand";
import { NAV_ITEMS } from "@/app/nav";
import { a11yViolations } from "@/test/axe";
import { CAMPAIGN, mockApi, USER } from "@/test/mock-api";
import { renderApp } from "@/test/render";

function signedInApi() {
  return mockApi({
    "GET /auth/me": { body: USER },
    "GET /campaigns": { body: [CAMPAIGN] },
    "GET /campaigns/joined": { body: [] },
    "POST /auth/logout": { status: 204 },
  });
}

async function renderShell(path = "/campaigns") {
  const view = renderApp(path);

  await screen.findByRole("main");
  return view;
}

beforeEach(() => {
  signedInApi();
});

afterEach(() => {
  vi.unstubAllGlobals();
});

describe("AppShell", () => {
  it("exposes the page landmarks", async () => {
    await renderShell();

    expect(screen.getByRole("banner")).toBeInTheDocument();
    expect(screen.getByRole("navigation", { name: "Main" })).toBeInTheDocument();
    expect(screen.getByRole("main")).toBeInTheDocument();
  });

  it("starts the tab order with a skip link that targets the main content", async () => {
    await renderShell();
    await userEvent.tab();

    const skipLink = screen.getByRole("link", { name: "Skip to main content" });

    expect(skipLink).toHaveFocus();
    expect(skipLink).toHaveAttribute("href", "#main");
    expect(screen.getByRole("main")).toHaveAttribute("id", "main");
  });

  it("lists every navigation item as a link", async () => {
    await renderShell();
    const nav = screen.getByRole("navigation", { name: "Main" });

    for (const item of NAV_ITEMS) {
      expect(within(nav).getByRole("link", { name: item.label })).toHaveAttribute("href", item.to);
    }
  });

  it("marks the current page in the navigation", async () => {
    await renderShell("/campaigns");
    const nav = screen.getByRole("navigation", { name: "Main" });

    expect(within(nav).getByRole("link", { name: "Campaigns" })).toHaveAttribute("aria-current", "page");
    expect(within(nav).getByRole("link", { name: "Design system" })).not.toHaveAttribute("aria-current");
  });

  it("moves the focus to the content after a navigation", async () => {
    await renderShell();
    await userEvent.click(
      within(screen.getByRole("navigation", { name: "Main" })).getByRole("link", { name: "Design system" }),
    );

    expect(screen.getByRole("heading", { level: 1, name: "Design system" })).toBeInTheDocument();
    await waitFor(() => expect(screen.getByRole("main")).toHaveFocus());
  });

  it("sets the document title of each page", async () => {
    await renderShell("/campaigns");

    await waitFor(() => expect(document.title).toBe(`Campaigns · ${PRODUCT_NAME}`));
  });

  it("shows a not found page for unknown routes", async () => {
    await renderShell("/nope");

    expect(screen.getByRole("heading", { level: 1, name: "Page not found" })).toBeInTheDocument();
  });

  it("opens and closes the menu on small screens", async () => {
    const user = userEvent.setup();

    await renderShell();
    const menu = screen.getByRole("button", { name: "Menu" });

    expect(menu).toHaveAttribute("aria-expanded", "false");
    expect(menu).toHaveAttribute("aria-controls", "primary-nav");

    await user.click(menu);
    expect(menu).toHaveAttribute("aria-expanded", "true");

    await user.click(
      within(screen.getByRole("navigation", { name: "Main" })).getByRole("link", { name: "Design system" }),
    );
    expect(menu).toHaveAttribute("aria-expanded", "false");
  });

  it("switches and remembers the theme", async () => {
    await renderShell();
    const toggle = screen.getByRole("button", { name: "Dark theme" });

    expect(toggle).toHaveAttribute("aria-pressed", "false");
    await userEvent.click(toggle);

    expect(toggle).toHaveAttribute("aria-pressed", "true");
    expect(document.documentElement.dataset.theme).toBe("dark");
    expect(localStorage.getItem("ironandspell-theme")).toBe("dark");

    await userEvent.click(toggle);
    expect(document.documentElement.dataset.theme).toBe("light");
  });

  it("shows who is signed in and signs out", async () => {
    await renderShell();
    expect(screen.getByText(USER.username)).toBeInTheDocument();

    await userEvent.click(screen.getByRole("button", { name: "Sign out" }));

    expect(await screen.findByRole("heading", { level: 1, name: "Sign in" })).toBeInTheDocument();
  });

  it.each(NAV_ITEMS.map((item) => item.to).concat("/nope"))(
    "has one h1 and no a11y violation on %s",
    async (path) => {
      const { container } = await renderShell(path);

      await waitFor(() => expect(screen.getAllByRole("heading", { level: 1 })).toHaveLength(1));
      await waitFor(() => expect(screen.queryByText(/Loading/)).not.toBeInTheDocument());
      expect(await a11yViolations(container)).toEqual([]);
    },
  );
});
