/*
** EPITECH PROJECT, 2026
** route-guards.tsx
** File description:
** authentication route guards
*/

import { Navigate, Outlet, useLocation } from "react-router";
import { useCurrentUser } from "@/api/auth";
import { redirectTarget } from "@/lib/redirect";

function Loading() {
  return (
    <p role="status" className="p-8 text-muted-foreground">
      Loading…
    </p>
  );
}

export function RequireAuth() {
  const { data: user, isPending } = useCurrentUser();
  const location = useLocation();

  if (isPending) return <Loading />;
  if (!user) {
    return <Navigate to="/login" replace state={{ from: `${location.pathname}${location.search}` }} />;
  }
  return <Outlet />;
}

export function GuestOnly() {
  const { data: user, isPending } = useCurrentUser();
  const location = useLocation();

  if (isPending) return <Loading />;
  if (user) return <Navigate to={redirectTarget(location.state)} replace />;
  return <Outlet />;
}
