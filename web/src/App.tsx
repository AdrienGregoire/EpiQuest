/*
** EPITECH PROJECT, 2026
** App.tsx
** File description:
** root application router
*/

import { Navigate, Route, Routes } from "react-router";
import { AppShell } from "@/components/layout/app-shell";
import { AuthLayout } from "@/components/layout/auth-layout";
import { GuestOnly, RequireAuth } from "@/components/layout/route-guards";
import { CampaignDetailPage } from "@/pages/campaign-detail";
import { CampaignsPage } from "@/pages/campaigns";
import { CharacterSheetPage } from "@/pages/character-sheet";
import { DesignSystemPage } from "@/pages/design-system";
import { DicePage } from "@/pages/dice";
import { LegalPage } from "@/pages/legal";
import { LoginPage } from "@/pages/login";
import { MapEditorPage } from "@/pages/map-editor";
import { MapsPage } from "@/pages/maps";
import { NewCampaignPage } from "@/pages/new-campaign";
import { NotFoundPage } from "@/pages/not-found";
import { RegisterPage } from "@/pages/register";

export function App() {
  return (
    <Routes>
      <Route path="legal" element={<LegalPage />} />

      <Route element={<GuestOnly />}>
        <Route element={<AuthLayout />}>
          <Route path="login" element={<LoginPage />} />
          <Route path="register" element={<RegisterPage />} />
        </Route>
      </Route>

      <Route element={<RequireAuth />}>
        <Route element={<AppShell />}>
          <Route index element={<Navigate to="/campaigns" replace />} />
          <Route path="campaigns" element={<CampaignsPage />} />
          <Route path="campaigns/new" element={<NewCampaignPage />} />
          <Route path="campaigns/:id" element={<CampaignDetailPage />} />
          <Route path="campaigns/:id/character" element={<CharacterSheetPage />} />
          <Route path="campaigns/:id/dice" element={<DicePage />} />
          <Route path="campaigns/:id/maps" element={<MapsPage />} />
          <Route path="campaigns/:id/maps/:mapId" element={<MapEditorPage />} />
          <Route path="design-system" element={<DesignSystemPage />} />
          <Route path="*" element={<NotFoundPage />} />
        </Route>
      </Route>
    </Routes>
  );
}
