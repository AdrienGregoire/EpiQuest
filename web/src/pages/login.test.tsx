/*
** EPITECH PROJECT, 2026
** login.test.tsx
** File description:
** login page tests
*/

import { screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import { a11yViolations } from "@/test/axe";
import { CAMPAIGN, mockApi, UNAUTHENTICATED, USER, type MockHandler } from "@/test/mock-api";
import { renderApp } from "@/test/render";

function loginApi(overrides: Record<string, MockHandler> = {}) {
  let signedIn = false;

  return mockApi({
    "GET /auth/me": () => (signedIn ? { body: USER } : UNAUTHENTICATED),
    "POST /auth/login": () => {
      signedIn = true;
      return { body: USER };
    },
    "GET /campaigns": { body: [CAMPAIGN] },
    "GET /campaigns/joined": { body: [] },
    ...overrides,
  });
}

async function fillAndSubmit(user: ReturnType<typeof userEvent.setup>) {
  await user.type(screen.getByLabelText("Email"), "alice@example.com");
  await user.type(screen.getByLabelText("Password"), "secret-password");
  await user.click(screen.getByRole("button", { name: "Sign in" }));
}

afterEach(() => {
  vi.unstubAllGlobals();
});

describe("Sign-in page", () => {
  it("sends anonymous visitors to the sign-in page", async () => {
    loginApi();
    renderApp("/campaigns");

    expect(await screen.findByRole("heading", { level: 1, name: "Sign in" })).toBeInTheDocument();
  });

  it("offers the fields, the Google placeholder and the remember option", async () => {
    loginApi();
    renderApp("/login");

    expect(await screen.findByLabelText("Email")).toBeInTheDocument();
    expect(screen.getByLabelText("Password")).toHaveAttribute("type", "password");
    expect(screen.getByRole("button", { name: "Sign in with Google" })).toBeDisabled();
    expect(screen.getByRole("checkbox", { name: "Stay signed in" })).toBeChecked();
    expect(screen.getByRole("link", { name: "Create one" })).toHaveAttribute("href", "/register");
  });

  it("explains missing fields and puts the focus on the first one", async () => {
    const api = loginApi();

    renderApp("/login");
    await userEvent.click(await screen.findByRole("button", { name: "Sign in" }));

    expect(screen.getByText("Enter your email address.")).toBeInTheDocument();
    expect(screen.getByText("Enter your password.")).toBeInTheDocument();
    expect(screen.getByLabelText("Email")).toHaveFocus();
    expect(api.called("POST /auth/login")).toHaveLength(0);
  });

  it("signs in and lands on the campaigns", async () => {
    const api = loginApi();
    const user = userEvent.setup();

    renderApp("/login");
    await screen.findByLabelText("Email");
    await fillAndSubmit(user);

    expect(await screen.findByRole("heading", { level: 1, name: "Campaigns" })).toBeInTheDocument();
    expect(api.called("POST /auth/login")[0].body).toEqual({
      email: "alice@example.com",
      password: "secret-password",
      remember: true,
    });
  });

  it("sends remember=false when the box is unchecked", async () => {
    const api = loginApi();
    const user = userEvent.setup();

    renderApp("/login");
    await screen.findByLabelText("Email");
    await user.click(screen.getByRole("checkbox", { name: "Stay signed in" }));
    await fillAndSubmit(user);

    await waitFor(() => expect(api.called("POST /auth/login")).toHaveLength(1));
    expect(api.called("POST /auth/login")[0].body).toMatchObject({ remember: false });
  });

  it("goes back to the page the visitor was trying to reach", async () => {
    loginApi({ "GET /campaigns": { body: [] } });
    const user = userEvent.setup();

    renderApp("/campaigns/new");
    await screen.findByLabelText("Email");
    await fillAndSubmit(user);

    expect(await screen.findByRole("heading", { level: 1, name: "New campaign" })).toBeInTheDocument();
  });

  it("shows the server error and stays on the page", async () => {
    loginApi({ "POST /auth/login": { status: 401, body: { error: "Invalid email or password" } } });
    const user = userEvent.setup();

    renderApp("/login");
    await screen.findByLabelText("Email");
    await fillAndSubmit(user);

    expect(await screen.findByRole("alert")).toHaveTextContent("Invalid email or password");
    expect(screen.getByRole("heading", { level: 1, name: "Sign in" })).toBeInTheDocument();
  });

  it("sends signed-in users straight to the app", async () => {
    mockApi({
      "GET /auth/me": { body: USER },
      "GET /campaigns": { body: [] },
      "GET /campaigns/joined": { body: [] },
    });
    renderApp("/login");

    expect(await screen.findByRole("heading", { level: 1, name: "Campaigns" })).toBeInTheDocument();
  });

  it("has no a11y violation", async () => {
    loginApi();
    const { container } = renderApp("/login");

    await screen.findByLabelText("Email");
    expect(await a11yViolations(container)).toEqual([]);
  });
});
