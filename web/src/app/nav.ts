/*
** EPITECH PROJECT, 2026
** nav.ts
** File description:
** navigation items configuration
*/

export type NavItem = {
  to: string;
  label: string;
  end?: boolean;
};

export const NAV_ITEMS: NavItem[] = [
  { to: "/", label: "Home", end: true },
  { to: "/campaigns", label: "Campaigns" },
  { to: "/design-system", label: "Design system" },
];
