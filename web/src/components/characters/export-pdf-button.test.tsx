/*
** EPITECH PROJECT, 2026
** export-pdf-button.test.tsx
** File description:
** character sheet PDF export button tests
*/

import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import { ExportPdfButton } from "@/components/characters/export-pdf-button";
import { a11yViolations } from "@/test/axe";

afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

describe("ExportPdfButton", () => {
  it("downloads the character PDF using the Content-Disposition filename", async () => {
    const fetchMock = vi.fn().mockResolvedValue(
      new Response(new Blob(["%PDF-1.4\n"], { type: "application/pdf" }), {
        status: 200,
        headers: {
          "Content-Type": "application/pdf",
          "Content-Disposition": 'attachment; filename="lyra-etoile.pdf"',
        },
      }),
    );
    const createObjectUrl = vi.fn().mockReturnValue("blob:test-pdf");
    const revokeObjectUrl = vi.fn();
    const clickSpy = vi.spyOn(HTMLAnchorElement.prototype, "click").mockImplementation(() => {});

    vi.stubGlobal("fetch", fetchMock);
    vi.stubGlobal("URL", {
      ...URL,
      createObjectURL: createObjectUrl,
      revokeObjectURL: revokeObjectUrl,
    });

    render(<ExportPdfButton campaignId="camp-1" characterId="char-1" characterName="Lyra" />);
    await userEvent.click(screen.getByRole("button", { name: "Export Lyra as PDF" }));

    await waitFor(() => expect(clickSpy).toHaveBeenCalledTimes(1));
    expect(fetchMock).toHaveBeenCalledWith("/api/campaigns/camp-1/characters/char-1/pdf", {
      method: "GET",
      credentials: "same-origin",
    });
    expect(createObjectUrl).toHaveBeenCalledTimes(1);
    expect(revokeObjectUrl).toHaveBeenCalledWith("blob:test-pdf");
  });

  it("shows an accessible error alert when the export fails", async () => {
    vi.stubGlobal(
      "fetch",
      vi.fn().mockResolvedValue(
        new Response(JSON.stringify({ error: "Character not found" }), {
          status: 404,
          headers: { "Content-Type": "application/json" },
        }),
      ),
    );

    render(<ExportPdfButton campaignId="camp-1" characterId="missing" />);
    await userEvent.click(screen.getByRole("button", { name: "Export PDF" }));

    expect(await screen.findByRole("alert")).toHaveTextContent("Character not found");
  });

  it("has no a11y violation", async () => {
    const { container } = render(<ExportPdfButton campaignId="camp-1" characterId="char-1" characterName="Lyra" />);
    expect(await a11yViolations(container)).toEqual([]);
  });
});
