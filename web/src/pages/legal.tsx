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

      <section aria-labelledby="legal-fonts" className="mt-8">
        <h2 id="legal-fonts" className="text-xl font-semibold">
          Fonts
        </h2>
        <p className="mt-3 text-muted-foreground">
          The web client self-hosts the following fonts under <code>web/src/assets/fonts/</code>; none are loaded
          from a CDN. Each is licensed under the{" "}
          <a href="https://openfontlicense.org" className="font-medium text-primary underline">
            SIL Open Font License, Version 1.1
          </a>{" "}
          (full text alongside each font, as <code>OFL.txt</code>).
        </p>
        <ul className="mt-3 list-disc pl-5 text-muted-foreground">
          <li>
            <strong>Cinzel</strong> (titles) — Copyright 2020 The Cinzel Project Authors
            (https://github.com/NDISCOVER/Cinzel).
          </li>
          <li>
            <strong>UnifrakturMaguntia</strong> (alternative title font, shown on the design system page) —
            Copyright (c) 2010 j. 'mach' wust (j.mach.wust@gmail.com) with Reserved Font Name UnifrakturMaguntia;
            Copyright (c) 2009 Peter Wiegel (wiegel@peter-wiegel.de).
          </li>
          <li>
            <strong>Inter</strong> (body text) — Copyright 2016 The Inter Project Authors
            (https://github.com/rsms/inter).
          </li>
        </ul>
      </section>

      <section aria-labelledby="legal-visuals" className="mt-8">
        <h2 id="legal-visuals" className="text-xl font-semibold">
          Visual credits
        </h2>
        <p className="mt-3 text-muted-foreground">
          The application does not currently use any third-party visual assets beyond the fonts above. The brand
          logo (<code>web/src/assets/brand/</code>) is original artwork for this project.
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
