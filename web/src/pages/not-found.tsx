/*
** EPITECH PROJECT, 2026
** not-found.tsx
** File description:
** 404 not found page
*/

import { Link } from "react-router";

export function NotFoundPage() {
  return (
    <>
      <title>Page not found · EpiQuest</title>
      <h1 className="text-3xl font-bold">Page not found</h1>
      <p className="mt-2 text-muted-foreground">
        This page does not exist.{" "}
        <Link to="/" className="font-medium text-primary underline">
          Back to the home page
        </Link>
      </p>
    </>
  );
}
