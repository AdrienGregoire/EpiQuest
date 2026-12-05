/*
** EPITECH PROJECT, 2026
** campaigns.test.tsx
** File description:
** campaigns page tests
*/

import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import { a11yViolations } from "@/test/axe";
import { CAMPAIGN, mockApi, USER, type MockHandler } from "@/test/mock-api";
import { renderApp } from "@/test/render";

const OTHER_GM = "33333333-3333-3333-3333-333333333333";
const JOINED = { ...CAMPAIGN, id: "44444444-4444-4444-4444-444444444444", gm_id: OTHER_GM, name: "Moonlit Road" };
const MEMBERS = [
  { user_id: USER.id, username: "alice", role: "gm", joined_at: "2026-12-02T10:00:00Z" },
  { user_id: OTHER_GM, username: "bob", role: "player", joined_at: "2026-12-03T10:00:00Z" },
];
const INVITE = {
  id: "55555555-5555-5555-5555-555555555555",
  campaign_id: CAMPAIGN.id,
  code: "ABCD2345",
  created_at: "2026-12-04T10:00:00Z",
  expires_at: "2026-12-11T10:00:00Z",
};

function campaignsApi(overrides: Record<string, MockHandler> = {}) {
  return mockApi({
    "GET /auth/me": { body: USER },
    "GET /campaigns": { body: [CAMPAIGN] },
    "GET /campaigns/joined": { body: [JOINED] },
    ...overrides,
  });
}

function detailApi(campaign: typeof CAMPAIGN, overrides: Record<string, MockHandler> = {}) {
  return campaignsApi({
    [`GET /campaigns/${campaign.id}`]: { body: campaign },
    [`GET /campaigns/${campaign.id}/members`]: { body: MEMBERS },
    [`GET /campaigns/${campaign.id}/invites`]: { body: [] },
    ...overrides,
  });
}

afterEach(() => {
  vi.unstubAllGlobals();
});

describe("Campaign list", () => {
  it("lists the campaigns the user runs and the ones they play in", async () => {
    campaignsApi();
    renderApp("/campaigns");

    const run = await screen.findByRole("region", { name: "Campaigns you run" });
    const play = screen.getByRole("region", { name: "Campaigns you play in" });

    expect(await within(run).findByRole("link", { name: CAMPAIGN.name })).toHaveAttribute(
      "href",
      `/campaigns/${CAMPAIGN.id}`,
    );
    expect(await within(play).findByRole("link", { name: JOINED.name })).toBeInTheDocument();
  });

  it("explains what to do when there is no campaign yet", async () => {
    campaignsApi({ "GET /campaigns": { body: [] }, "GET /campaigns/joined": { body: [] } });
    renderApp("/campaigns");

    expect(await screen.findByText(/You don't run any campaign yet/)).toBeInTheDocument();
    expect(await screen.findByText(/You haven't joined any campaign yet/)).toBeInTheDocument();
  });

  it("shows an error with a retry button when loading fails", async () => {
    let fail = true;

    campaignsApi({
      "GET /campaigns": () => (fail ? { status: 500, body: { error: "Internal server error" } } : { body: [CAMPAIGN] }),
    });
    renderApp("/campaigns");

    const run = await screen.findByRole("region", { name: "Campaigns you run" });

    expect(await within(run).findByRole("alert")).toHaveTextContent("Internal server error");
    fail = false;
    await userEvent.click(within(run).getByRole("button", { name: "Try again" }));
    expect(await within(run).findByRole("link", { name: CAMPAIGN.name })).toBeInTheDocument();
  });

  it("has no a11y violation", async () => {
    campaignsApi();
    const { container } = renderApp("/campaigns");

    await screen.findByRole("link", { name: CAMPAIGN.name });
    await screen.findByRole("link", { name: JOINED.name });
    expect(await a11yViolations(container)).toEqual([]);
  });
});

describe("Join a campaign", () => {
  it("joins with a code and opens the campaign", async () => {
    const api = detailApi(JOINED, { "POST /campaigns/join": { status: 201, body: JOINED } });
    const user = userEvent.setup();

    renderApp("/campaigns");
    await user.type(await screen.findByLabelText("Invite code"), " abcd2345 ");
    await user.click(screen.getByRole("button", { name: "Join" }));

    expect(await screen.findByRole("heading", { level: 1, name: JOINED.name })).toBeInTheDocument();
    expect(api.called("POST /campaigns/join")[0].body).toEqual({ code: "abcd2345" });
  });

  it("asks for a code", async () => {
    const api = campaignsApi();

    renderApp("/campaigns");
    await userEvent.click(await screen.findByRole("button", { name: "Join" }));

    expect(screen.getByText("Enter an invite code.")).toBeInTheDocument();
    expect(screen.getByLabelText("Invite code")).toHaveFocus();
    expect(api.called("POST /campaigns/join")).toHaveLength(0);
  });

  it("shows the server error under the field", async () => {
    campaignsApi({ "POST /campaigns/join": { status: 404, body: { error: "Invalid or expired invite code" } } });
    const user = userEvent.setup();

    renderApp("/campaigns");
    await user.type(await screen.findByLabelText("Invite code"), "WRONG123");
    await user.click(screen.getByRole("button", { name: "Join" }));

    expect(await screen.findByText("Invalid or expired invite code")).toBeInTheDocument();
    expect(screen.getByLabelText("Invite code")).toBeInvalid();
  });
});

describe("New campaign", () => {
  it("is reachable from the list", async () => {
    campaignsApi();
    renderApp("/campaigns");
    await userEvent.click(await screen.findByRole("link", { name: "New campaign" }));

    expect(await screen.findByRole("heading", { level: 1, name: "New campaign" })).toBeInTheDocument();
  });

  it("creates the campaign and opens it", async () => {
    const created = { ...CAMPAIGN, name: "Ashes of the Crown", description: "" };
    const api = detailApi(created, { "POST /campaigns": { status: 201, body: created } });
    const user = userEvent.setup();

    renderApp("/campaigns/new");
    await user.type(await screen.findByLabelText("Name"), "  Ashes of the Crown ");
    await user.click(screen.getByRole("button", { name: "Create campaign" }));

    expect(await screen.findByRole("heading", { level: 1, name: "Ashes of the Crown" })).toBeInTheDocument();
    expect(api.called("POST /campaigns")[0].body).toEqual({ name: "Ashes of the Crown", description: "" });
  });

  it("requires a name and limits its length", async () => {
    const api = campaignsApi();
    const user = userEvent.setup();

    renderApp("/campaigns/new");
    await user.click(await screen.findByRole("button", { name: "Create campaign" }));

    expect(screen.getByText("Give your campaign a name.")).toBeInTheDocument();
    expect(screen.getByLabelText("Name")).toHaveFocus();

    await user.click(screen.getByLabelText("Name"));
    await user.paste("x".repeat(101));
    await user.click(screen.getByRole("button", { name: "Create campaign" }));

    expect(screen.getByText("Use at most 100 characters.")).toBeInTheDocument();
    expect(api.called("POST /campaigns")).toHaveLength(0);
  });

  it("shows the server error", async () => {
    campaignsApi({ "POST /campaigns": { status: 422, body: { error: "Name cannot be empty" } } });
    const user = userEvent.setup();

    renderApp("/campaigns/new");
    await user.type(await screen.findByLabelText("Name"), "Something");
    await user.click(screen.getByRole("button", { name: "Create campaign" }));

    expect(await screen.findByRole("alert")).toHaveTextContent("Name cannot be empty");
  });

  it("has no a11y violation", async () => {
    campaignsApi();
    const { container } = renderApp("/campaigns/new");

    await screen.findByLabelText("Name");
    expect(await a11yViolations(container)).toEqual([]);
  });
});

describe("Campaign page", () => {
  it("shows the members and the invite tools to the game master", async () => {
    detailApi(CAMPAIGN, { [`GET /campaigns/${CAMPAIGN.id}/invites`]: { body: [INVITE] } });
    renderApp(`/campaigns/${CAMPAIGN.id}`);

    expect(await screen.findByRole("heading", { level: 1, name: CAMPAIGN.name })).toBeInTheDocument();
    expect(screen.getByText("You are the game master.", { exact: false })).toBeInTheDocument();

    const members = await screen.findByRole("region", { name: "Members" });

    expect(await within(members).findByText("bob")).toBeInTheDocument();
    expect(within(members).getByText("Game master")).toBeInTheDocument();
    expect(within(members).getByText("Player")).toBeInTheDocument();
    expect(await screen.findByText("ABCD2345")).toBeInTheDocument();
  });

  it("generates an invite code", async () => {
    let invites: unknown[] = [];
    const api = detailApi(CAMPAIGN, {
      [`GET /campaigns/${CAMPAIGN.id}/invites`]: () => ({ body: invites }),
      [`POST /campaigns/${CAMPAIGN.id}/invites`]: () => {
        invites = [INVITE];
        return { status: 201, body: INVITE };
      },
    });

    renderApp(`/campaigns/${CAMPAIGN.id}`);
    expect(await screen.findByText("No active invite code.")).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Generate an invite code" }));

    expect(await screen.findByText("ABCD2345")).toBeInTheDocument();
    expect(api.called(`POST /campaigns/${CAMPAIGN.id}/invites`)).toHaveLength(1);
  });

  it("copies an invite code and announces it", async () => {
    detailApi(CAMPAIGN, { [`GET /campaigns/${CAMPAIGN.id}/invites`]: { body: [INVITE] } });
    const user = userEvent.setup();

    renderApp(`/campaigns/${CAMPAIGN.id}`);
    await user.click(await screen.findByRole("button", { name: "Copy invite code ABCD2345" }));

    await waitFor(() => expect(screen.getByText("Invite code ABCD2345 copied.")).toBeInTheDocument());
    expect(await navigator.clipboard.readText()).toBe("ABCD2345");
  });

  it("hides the invite tools from players and never asks for the invites", async () => {
    const api = detailApi(JOINED);

    renderApp(`/campaigns/${JOINED.id}`);

    expect(await screen.findByRole("heading", { level: 1, name: JOINED.name })).toBeInTheDocument();
    expect(screen.getByText("You are a player.", { exact: false })).toBeInTheDocument();
    expect(screen.queryByRole("heading", { name: "Invite players" })).not.toBeInTheDocument();
    expect(api.called(`GET /campaigns/${JOINED.id}/invites`)).toHaveLength(0);
  });

  it("says so when the campaign does not exist or is not accessible", async () => {
    campaignsApi({ "GET /campaigns/missing": { status: 404, body: { error: "Campaign not found" } } });
    renderApp("/campaigns/missing");

    expect(await screen.findByRole("heading", { level: 1, name: "Campaign not found" })).toBeInTheDocument();
    expect(screen.getByRole("link", { name: "Back to campaigns" })).toHaveAttribute("href", "/campaigns");
  });

  it("has no a11y violation", async () => {
    detailApi(CAMPAIGN, { [`GET /campaigns/${CAMPAIGN.id}/invites`]: { body: [INVITE] } });
    const { container } = renderApp(`/campaigns/${CAMPAIGN.id}`);

    await screen.findByText("ABCD2345");
    await screen.findByText("bob");
    expect(await a11yViolations(container)).toEqual([]);
  });
});
