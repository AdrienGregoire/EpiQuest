/*
** EPITECH PROJECT, 2026
** export-pdf-button.tsx
** File description:
** button to export a character sheet as a PDF
*/

import { useState } from "react";
import { downloadCharacterPdf, saveBlobAsFile } from "@/api/characters";
import { Alert } from "@/components/ui/alert";
import { Button, type ButtonStyleOptions } from "@/components/ui/button";

export type ExportPdfButtonProps = {
  campaignId: string;
  characterId: string;
  characterName?: string;
} & Pick<ButtonStyleOptions, "variant" | "size" | "className">;

export function ExportPdfButton({
  campaignId,
  characterId,
  characterName,
  variant = "secondary",
  size = "sm",
  className,
}: ExportPdfButtonProps) {
  const [isExporting, setIsExporting] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function handleExport() {
    setError(null);
    setIsExporting(true);

    try {
      const pdf = await downloadCharacterPdf(campaignId, characterId);
      saveBlobAsFile(pdf);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Unable to export the character sheet.");
    } finally {
      setIsExporting(false);
    }
  }

  const label = characterName ? `Export ${characterName} as PDF` : "Export PDF";

  return (
    <div className="flex flex-col gap-2">
      <Button
        type="button"
        variant={variant}
        size={size}
        className={className}
        disabled={isExporting}
        aria-busy={isExporting || undefined}
        aria-label={isExporting ? undefined : label}
        onClick={handleExport}
      >
        {isExporting ? "Exporting PDF…" : "Export PDF"}
      </Button>
      {error && <Alert>{error}</Alert>}
    </div>
  );
}
