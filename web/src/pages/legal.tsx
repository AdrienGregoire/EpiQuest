/*
** EPITECH PROJECT, 2026
** legal.tsx
** File description:
** legal and attribution page
*/

import { Link } from "react-router";
import { PageTitle } from "@/components/layout/page-title";

export function LegalPage() {
  return (
    <div className="mx-auto max-w-2xl p-6">
      <PageTitle>Legal</PageTitle>
      <h1 className="text-3xl font-bold">Legal</h1>

      <section aria-labelledby="legal-srd" className="mt-8">
        <h2 id="legal-srd" className="text-xl font-semibold">
          SRD 5.2 attribution
        </h2>
        <p className="mt-3 text-muted-foreground">
          This project includes material from the System Reference Document 5.2 ("SRD 5.2") by Wizards of the Coast
          LLC: <a href="https://www.dndbeyond.com/srd" className="font-medium text-primary underline">https://www.dndbeyond.com/srd</a>.
        </p>
        <p className="mt-3 text-muted-foreground">
          The SRD 5.2 is provided under the Creative Commons Attribution 4.0 International License (CC BY 4.0):{" "}
          <a href="https://creativecommons.org/licenses/by/4.0/" className="font-medium text-primary underline">
            https://creativecommons.org/licenses/by/4.0/
          </a>
          .
        </p>
        <p className="mt-3 text-muted-foreground">
          The project's SRD reference-data snapshots are stored under <code>data/srd/</code>.
        </p>
        <p className="mt-3 text-muted-foreground">
          The SRD material is separate from this project's source code, which is licensed under the MIT License.
          This is an independent project compatible with 5th edition. It is not affiliated with, endorsed, or
          sponsored by Wizards of the Coast.
        </p>
      </section>

      <section aria-labelledby="legal-visuals" className="mt-8">
        <h2 id="legal-visuals" className="text-xl font-semibold">
          Visual credits
        </h2>
        <p className="mt-3 text-muted-foreground">
          This application does not currently use any third-party visual assets. All interface visuals are original.
        </p>
      </section>

      <p className="mt-10">
        <Link to="/campaigns" className="font-medium text-primary underline">
          Back
        </Link>
      </p>
    </div>
  );
}
