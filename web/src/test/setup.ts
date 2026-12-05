/*
** EPITECH PROJECT, 2026
** setup.ts
** File description:
** Vitest setup file
*/

import "@testing-library/jest-dom/vitest";
import { cleanup } from "@testing-library/react";
import { afterEach } from "vitest";

afterEach(() => {
  cleanup();
  delete document.documentElement.dataset.theme;
  localStorage.clear();
});
