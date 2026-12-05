/*
** EPITECH PROJECT, 2026
** page-title.tsx
** File description:
** page title helper component
*/

import { PRODUCT_NAME } from "@/app/brand";

export function PageTitle({ children }: { children?: string }) {
  return <title>{children ? `${children} · ${PRODUCT_NAME}` : PRODUCT_NAME}</title>;
}
