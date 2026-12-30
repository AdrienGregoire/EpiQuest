/*
** EPITECH PROJECT, 2026
** map-editor.test.tsx
** File description:
** map editor page tests
*/

import { fireEvent, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { CAMPAIGN, mockApi, USER } from "@/test/mock-api";
import { renderApp } from "@/test/render";

const PATH = `/campaigns/${CAMPAIGN.id}/maps/m1`;
const MAP = { id: "m1", name: "Crypt", width: 10, height: 8, grid_size: 70, background_url: null, walls: [] };

describe("map editor", () => {
  it("saves a wall on the clicked edge", async () => {
    const api = mockApi({
      "GET /auth/me": { body: USER },
      [`GET ${PATH}`]: { body: MAP },
      [`GET ${PATH}/layers`]: { body: [] },
      [`GET ${PATH}/pawns`]: { body: [] },
      [`PATCH ${PATH}`]: { body: MAP },
    });

    renderApp(PATH);
    fireEvent.click(await screen.findByRole("button", { name: "Wall" }));
    const canvas = screen.getByRole("application");
    vi.spyOn(canvas, "getBoundingClientRect").mockReturnValue({ left: 0, top: 0, width: 400, height: 320 } as DOMRect);
    fireEvent.click(canvas, { clientX: 100, clientY: 121 });

    await waitFor(() => expect(api.called(`PATCH ${PATH}`)).toHaveLength(1));
    expect(api.called(`PATCH ${PATH}`)[0]!.body).toEqual({
      walls: [{ orientation: "horizontal", x: 2, y: 3, kind: "wall" }],
    });
    expect(screen.getByTestId("wall")).toBeInTheDocument();
  });
});
