/*
** EPITECH PROJECT, 2026
** characters.ts
** File description:
** character PDF export API helper
*/

import { API_BASE, ApiError, errorMessage } from "@/api/client";

export type PdfDownload = {
  blob: Blob;
  filename: string;
};

function filenameFromDisposition(header: string | null): string {
  if (!header) {
    return "character-sheet.pdf";
  }
  const match = header.match(/filename="([^"]+)"/i);
  const candidate = match?.[1]?.trim();

  if (!candidate || candidate.includes("/") || candidate.includes("\\")) {
    return "character-sheet.pdf";
  }
  return candidate;
}

export async function downloadCharacterPdf(campaignId: string, characterId: string): Promise<PdfDownload> {
  let response: Response;

  try {
    response = await fetch(
      `${API_BASE}/campaigns/${encodeURIComponent(campaignId)}/characters/${encodeURIComponent(characterId)}/pdf`,
      {
        method: "GET",
        credentials: "same-origin",
      },
    );
  } catch {
    throw new ApiError(0, "Cannot reach the server. Check your connection and try again.");
  }
  if (!response.ok) {
    throw new ApiError(response.status, await errorMessage(response));
  }

  const blob = await response.blob();
  const filename = filenameFromDisposition(response.headers.get("Content-Disposition"));

  return { blob, filename };
}

export function saveBlobAsFile({ blob, filename }: PdfDownload): void {
  const url = URL.createObjectURL(blob);
  const link = document.createElement("a");

  link.href = url;
  link.download = filename;
  link.rel = "noopener";
  document.body.append(link);
  link.click();
  link.remove();
  URL.revokeObjectURL(url);
}
