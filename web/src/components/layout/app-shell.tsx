/*
** EPITECH PROJECT, 2026
** app-shell.tsx
** File description:
** application shell layout
*/

import { useEffect, useRef, useState } from "react";
import { Link, NavLink, Outlet, useLocation, useNavigate } from "react-router";
import { useCurrentUser, useLogout } from "@/api/auth";
import { PRODUCT_NAME } from "@/app/brand";
import { NAV_ITEMS } from "@/app/nav";
import { Logo } from "@/components/brand/logo";
import { ThemeToggle } from "@/components/layout/theme-toggle";
import { Button } from "@/components/ui/button";
import { cn } from "@/lib/cn";

export function AppShell() {
  const [menuOpen, setMenuOpen] = useState(false);
  const { pathname } = useLocation();
  const navigate = useNavigate();
  const { data: user } = useCurrentUser();
  const logout = useLogout();
  const mainRef = useRef<HTMLElement>(null);
  const lastPath = useRef(pathname);

  useEffect(() => {
    if (lastPath.current !== pathname) {
      lastPath.current = pathname;
      mainRef.current?.focus();
    }
  }, [pathname]);

  return (
    <div className="flex min-h-dvh flex-col">
      <a
        href="#main"
        className="sr-only z-50 rounded-control bg-primary px-4 py-2 text-primary-foreground focus:not-sr-only focus:absolute focus:top-2 focus:left-2"
      >
        Skip to main content
      </a>

      <header className="border-b border-border bg-card text-card-foreground">
        <div className="mx-auto flex max-w-6xl items-center justify-between gap-3 px-4 py-2">
          <Link to="/" className="flex items-center gap-2 rounded-control text-lg font-semibold">
            <Logo />
            {PRODUCT_NAME}
          </Link>
          <div className="flex items-center gap-1">
            {user && <span className="hidden px-2 text-sm sm:inline">{user.username}</span>}
            <ThemeToggle />
            <Button
              variant="ghost"
              disabled={logout.isPending}
              onClick={() => logout.mutate(undefined, { onSuccess: () => navigate("/login", { replace: true }) })}
            >
              Sign out
            </Button>
            <Button
              variant="secondary"
              className="md:hidden"
              aria-expanded={menuOpen}
              aria-controls="primary-nav"
              onClick={() => setMenuOpen((open) => !open)}
            >
              Menu
            </Button>
          </div>
        </div>
      </header>

      <div className="mx-auto flex w-full max-w-6xl flex-1 flex-col md:flex-row">
        <nav
          id="primary-nav"
          aria-label="Main"
          className={cn("border-b border-border p-4 md:block md:w-56 md:border-r md:border-b-0", !menuOpen && "hidden")}
        >
          <ul className="flex flex-col gap-1">
            {NAV_ITEMS.map((item) => (
              <li key={item.to}>
                <NavLink
                  to={item.to}
                  end={item.end}
                  onClick={() => setMenuOpen(false)}
                  className={({ isActive }) =>
                    cn(
                      "flex min-h-11 items-center rounded-control px-3 font-medium hover:bg-muted",
                      isActive && "bg-muted text-primary underline underline-offset-4",
                    )
                  }
                >
                  {item.label}
                </NavLink>
              </li>
            ))}
          </ul>
        </nav>

        <main id="main" ref={mainRef} tabIndex={-1} className="flex-1 p-6 outline-none">
          <Outlet />
        </main>
      </div>

      <footer className="border-t border-border p-4 text-center text-sm text-muted-foreground">
        <p>
          Compatible with the 5th edition ·{" "}
          <Link to="/legal" className="font-medium text-primary underline">
            SRD 5.2 attribution
          </Link>
        </p>
      </footer>
    </div>
  );
}
