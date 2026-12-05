/*
** EPITECH PROJECT, 2026
** home.tsx
** File description:
** home page
*/

import { Link } from "react-router";
import { Card, CardContent, CardTitle } from "@/components/ui/card";

export function HomePage() {
  return (
    <>
      <title>EpiQuest</title>
      <h1 className="text-3xl font-bold">Welcome to EpiQuest</h1>
      <p className="mt-2 max-w-prose text-muted-foreground">
        Your virtual tabletop for role-playing games: campaigns, characters, maps and dice, all in one place.
      </p>
      <Card className="mt-6 max-w-md">
        <CardTitle>Getting started</CardTitle>
        <CardContent>
          Browse the <Link to="/design-system" className="font-medium text-primary underline">design system</Link>{" "}
          to see the building blocks of the app.
        </CardContent>
      </Card>
    </>
  );
}
