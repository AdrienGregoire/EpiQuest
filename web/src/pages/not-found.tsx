/*
** EPITECH PROJECT, 2026
** not-found.tsx
** File description:
** 404 not found page
*/

import { Link } from "react-router";
import { PageTitle } from "@/components/layout/page-title";

export function NotFoundPage() {
  return (
    <>
      <PageTitle>Page not found</PageTitle>
      <h1 className="text-3xl font-bold">Page not found</h1>
      <p className="mt-2 text-muted-foreground">
        This page does not exist.{" "}
        <Link to="/campaigns" className="font-medium text-primary underline">
          Back to your campaigns
        </Link>
      </p>
    </>
  );
}
