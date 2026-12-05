/*
** EPITECH PROJECT, 2026
** App.tsx
** File description:
** root application router
*/

import { Route, Routes } from "react-router";
import { AppShell } from "@/components/layout/app-shell";
import { CampaignsPage } from "@/pages/campaigns";
import { DesignSystemPage } from "@/pages/design-system";
import { HomePage } from "@/pages/home";
import { NotFoundPage } from "@/pages/not-found";

export function App() {
  return (
    <Routes>
      <Route element={<AppShell />}>
        <Route index element={<HomePage />} />
        <Route path="campaigns" element={<CampaignsPage />} />
        <Route path="design-system" element={<DesignSystemPage />} />
        <Route path="*" element={<NotFoundPage />} />
      </Route>
    </Routes>
  );
}
