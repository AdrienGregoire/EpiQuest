/*
** EPITECH PROJECT, 2026
** theme.ts
** File description:
** theme state hook
*/

import { useCallback, useState } from "react";

export type Theme = "light" | "dark";

const STORAGE_KEY = "ironandspell-theme";

function systemTheme(): Theme {
  if (typeof window.matchMedia !== "function") return "light";
  return window.matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light";
}

function currentTheme(): Theme {
  const applied = document.documentElement.dataset.theme;
  return applied === "light" || applied === "dark" ? applied : systemTheme();
}

export function useTheme(): { theme: Theme; toggleTheme: () => void } {
  const [theme, setTheme] = useState<Theme>(currentTheme);

  const toggleTheme = useCallback(() => {
    const next: Theme = theme === "dark" ? "light" : "dark";

    document.documentElement.dataset.theme = next;
    try {
      localStorage.setItem(STORAGE_KEY, next);
    } catch {
        // Storage can be unavailable (private mode): the theme still applies.
    }
    setTheme(next);
  }, [theme]);

  return { theme, toggleTheme };
}
