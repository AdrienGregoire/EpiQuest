/*
** EPITECH PROJECT, 2026
** auth-layout.tsx
** File description:
** authentication pages layout
*/

import { Link, Outlet } from "react-router";
import { PRODUCT_NAME } from "@/app/brand";
import connexionImg from "@/assets/connexion.png";
import { Logo } from "@/components/brand/logo";

export function AuthLayout() {
  return (
    <div className="grid min-h-dvh md:grid-cols-[minmax(22rem,28rem)_1fr]">
      <a
        href="#main"
        className="sr-only z-50 rounded-control bg-primary px-4 py-2 text-primary-foreground focus:not-sr-only focus:absolute focus:top-2 focus:left-2"
      >
        Skip to main content
      </a>

      <main id="main" className="flex flex-col bg-card p-8 text-card-foreground">
        <Link to="/login" className="flex items-center gap-2 self-start rounded-control text-lg font-semibold">
          <Logo />
          {PRODUCT_NAME}
        </Link>
        <div className="mt-12 flex flex-1 flex-col">
          <Outlet />
        </div>
      </main>

      <div aria-hidden="true" className="relative hidden overflow-hidden bg-muted md:block">
        <img
          src={connexionImg}
          alt=""
          className="absolute inset-0 size-full object-cover object-center"
        />
      </div>
    </div>
  );
}
