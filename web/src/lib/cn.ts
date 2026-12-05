/*
** EPITECH PROJECT, 2026
** cn.ts
** File description:
** className merge utility
*/

import { clsx, type ClassValue } from "clsx";
import { twMerge } from "tailwind-merge";

export function cn(...inputs: ClassValue[]): string {
  return twMerge(clsx(inputs));
}
