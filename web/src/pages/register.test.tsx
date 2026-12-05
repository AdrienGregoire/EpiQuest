/*
** EPITECH PROJECT, 2026
** register.test.tsx
** File description:
** registration page tests
*/

import { screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import { a11yViolations } from "@/test/axe";
import { mockApi, UNAUTHENTICATED, USER, type MockHandler } from "@/test/mock-api";
import { renderApp } from "@/test/render";

function registerApi(overrides: Record<string, MockHandler> = {}) {
  let signedIn = false;

  return mockApi({
    "GET /auth/me": () => (signedIn ? { body: USER } : UNAUTHENTICATED),
    "POST /auth/register": { status: 201, body: USER },
    "POST /auth/login": () => {
      signedIn = true;
      return { body: USER };
    },
    "GET /campaigns": { body: [] },
    "GET /campaigns/joined": { body: [] },
    ...overrides,
  });
}

async function fill(user: ReturnType<typeof userEvent.setup>, password = "long-enough-password") {
  await user.type(screen.getByLabelText("Username"), "alice");
  await user.type(screen.getByLabelText("Email"), "alice@example.com");
  await user.type(screen.getByLabelText("Password"), password);
}

afterEach(() => {
  vi.unstubAllGlobals();
});

describe("Sign-up page", () => {
  it("explains every invalid field and focuses the first one", async () => {
    const api = registerApi();
    const user = userEvent.setup();

    renderApp("/register");
    await screen.findByLabelText("Username");
    await user.type(screen.getByLabelText("Email"), "not-an-email");
    await user.type(screen.getByLabelText("Password"), "short");
    await user.click(screen.getByRole("button", { name: "Create account" }));

    expect(screen.getByText("Choose a username.")).toBeInTheDocument();
    expect(screen.getByText("Enter a valid email address.")).toBeInTheDocument();
    expect(screen.getByText("Use at least 8 characters.")).toBeInTheDocument();
    expect(screen.getByLabelText("Username")).toHaveFocus();
    expect(api.called("POST /auth/register")).toHaveLength(0);
  });

  it("creates the account, signs in and lands on the campaigns", async () => {
    const api = registerApi();
    const user = userEvent.setup();

    renderApp("/register");
    await screen.findByLabelText("Username");
    await fill(user);
    await user.click(screen.getByRole("button", { name: "Create account" }));

    expect(await screen.findByRole("heading", { level: 1, name: "Campaigns" })).toBeInTheDocument();
    expect(api.called("POST /auth/register")[0].body).toEqual({
      username: "alice",
      email: "alice@example.com",
      password: "long-enough-password",
    });
    expect(api.called("POST /auth/login")[0].body).toMatchObject({ email: "alice@example.com", remember: false });
  });

  it("shows the server error when the account already exists", async () => {
    registerApi({ "POST /auth/register": { status: 409, body: { error: "Username or email already exists" } } });
    const user = userEvent.setup();

    renderApp("/register");
    await screen.findByLabelText("Username");
    await fill(user);
    await user.click(screen.getByRole("button", { name: "Create account" }));

    await waitFor(() => expect(screen.getByRole("alert")).toHaveTextContent("Username or email already exists"));
    expect(screen.getByRole("heading", { level: 1, name: "Create an account" })).toBeInTheDocument();
  });

  it("links back to the sign-in page", async () => {
    registerApi();
    renderApp("/register");

    expect(await screen.findByRole("link", { name: "Sign in" })).toHaveAttribute("href", "/login");
  });

  it("has no a11y violation", async () => {
    registerApi();
    const { container } = renderApp("/register");

    await screen.findByLabelText("Username");
    expect(await a11yViolations(container)).toEqual([]);
  });
});
